pub mod args;
pub mod handlers;
pub mod progress;

use crate::analysis::AnalysisPipeline;
use crate::db::Database;
use crate::enrichment::embedding::MLEmbeddingScorer;
use crate::enrichment::mobilenet::MobileNetProcessor;
use crate::enrichment::phash::{PerceptualHashProcessor, PerceptualHashScorer};
use crate::enrichment::pipeline::EnrichmentPipeline;
use crate::ingestion::IngestionPipeline;
use crate::utils::config::Config;
use crate::utils::logger;
use anyhow::Result;
use args::Cli;
use clap::Parser;

pub fn run() -> Result<()> {
    let cli = Cli::parse();

    // Handle --init-config command
    if cli.init_config {
        return handlers::handle_init_config(cli.config.as_deref());
    }

    // Load configuration
    let config = Config::load(cli.config.as_deref())?;

    // Initialize logging
    logger::init_logger(cli.verbose);

    // Validate required path argument
    let scan_path = cli
        .path
        .ok_or_else(|| anyhow::anyhow!("PATH argument is required for scanning operations"))?;

    // DB Setup
    let db_path = "imgclean.db";
    let db = Database::connect(db_path)?;
    db.migrate()?;

    // 1. Ingest
    println!("Phase 1: Ingestion...");
    let ingest = IngestionPipeline::new(db.clone());
    let stats = ingest.run(&scan_path, config.ingestion.use_sampling_hash)?;
    println!(
        "  -> Scanned: {} new, {} modified, {} unchanged",
        stats.new, stats.modified, stats.unchanged
    );

    // 2. Enrich
    println!("Phase 2: Enrichment...");
    let mut enrich = EnrichmentPipeline::new(db.clone());

    // Use algorithms from config
    for algo in &config.algorithms.perceptual {
        match algo.as_str() {
            "phash" => enrich.register(PerceptualHashProcessor),
            _ => eprintln!("Warning: Unknown perceptual algorithm '{}'", algo),
        }
    }

    // Use ML models from config or CLI override
    let ml_models = if let Some(ref model) = cli.ml_model {
        vec![model.clone()]
    } else {
        config.algorithms.ml_models.clone()
    };

    for model_name in &ml_models {
        println!("  -> Loading ML model: {}", model_name);
        match model_name.as_str() {
            "mobilenet" => {
                let ml_processor = MobileNetProcessor::new()?;
                enrich.register(ml_processor);
            }
            _ => {
                eprintln!(
                    "Warning: Unknown ML model '{}'. Supported: mobilenet",
                    model_name
                );
                eprintln!("Continuing without this model...");
            }
        }
    }

    enrich.run()?;
    println!("  -> Signatures computed.");

    // 3. Analyze
    println!("Phase 3: Analysis...");
    let mut analyze = AnalysisPipeline::new(db.clone());

    // Register scorers based on what was processed
    for algo in &config.algorithms.perceptual {
        match algo.as_str() {
            "phash" => analyze.register(PerceptualHashScorer, 1.0),
            _ => {}
        }
    }

    // Add ML scorer if ML models were used
    if !ml_models.is_empty() {
        analyze.register(MLEmbeddingScorer, 1.0);
    }

    analyze.run()?;
    println!("  -> Candidates identified.");

    if cli.execute {
        handlers::handle_execute(&db, cli.force)?;
    } else if cli.dry_run {
        println!("\nDry Run Complete. Use --execute to proceed.");
        print_candidates(&db)?;
    }

    Ok(())
}

fn print_candidates(db: &Database) -> Result<()> {
    let conn = db.get_conn();
    let mut stmt = conn.prepare(
        r#"
        SELECT g.id, count(m.asset_id) 
        FROM candidate_groups g 
        JOIN candidate_members m ON g.id = m.group_id 
        GROUP BY g.id
        "#,
    )?;

    let rows = stmt.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))?;

    let mut count = 0;
    for row in rows {
        let (_, _members) = row?;
        count += 1;
    }

    println!("Found {} duplicate groups.", count);
    Ok(())
}
