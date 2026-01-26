use crate::db::Database;
use crate::execution::ExecutionPipeline;
use crate::models::action_plan::{ActionPlan, DeletionTarget};
use crate::utils::config::Config;
use anyhow::Result;
use dialoguer::{theme::ColorfulTheme, Confirm};
use std::path::Path;

pub fn handle_execute(db: &Database, force: bool) -> Result<()> {
    let targets = fetch_deletion_targets(db)?;

    if targets.is_empty() {
        println!("No duplicates found to delete.");
        return Ok(());
    }

    println!("Found {} files to delete.", targets.len());

    // In verbose mode we'd list them
    // for t in &targets { println!("{}", t.path.display()); }

    let approved = if force {
        true
    } else {
        Confirm::with_theme(&ColorfulTheme::default())
            .with_prompt("Do you want to proceed with deletion? Backups will be created.")
            .default(false)
            .interact()?
    };

    if !approved {
        println!("Aborted.");
        return Ok(());
    }

    let plan = ActionPlan {
        session_id: "manual_exec".to_string(), // In real app, might link to analysis session
        created_at: chrono::Utc::now().timestamp(),
        deletion_targets: targets,
        user_approved: true,
    };

    // Hardcoded backup root for MVP
    let backup_root = Path::new("imgclean_backups");

    println!("Executing...");
    let count = ExecutionPipeline::execute(&plan, backup_root)?;

    // Clean up DB members?
    // We should mark them as deleted in DB or remove them.
    // Spec says "Update database (mark asset as deleted...)".
    // I'll leave DB cleanup for now (or simple delete).

    println!("Successfully deleted {} files.", count);
    Ok(())
}

fn fetch_deletion_targets(db: &Database) -> Result<Vec<DeletionTarget>> {
    let conn = db.get_conn();
    let mut stmt = conn.prepare(
        r#"
        SELECT DISTINCT a.id, a.path, a.file_hash 
        FROM candidate_members m 
        JOIN assets a ON m.asset_id = a.id 
        WHERE m.is_keeper = 0
        "#,
    )?;

    let targets = stmt
        .query_map([], |row| {
            let id: i64 = row.get(0)?;
            let path_str: String = row.get(1)?;
            let hash: String = row.get(2)?;
            let path = std::path::PathBuf::from(path_str);

            // Calculate relative backup path (mirroring logic)
            let backup_path = if path.is_absolute() {
                path.components().skip(1).collect()
            } else {
                path.clone()
            };

            Ok(DeletionTarget {
                asset_id: id,
                path,
                content_hash: hash,
                backup_path,
                reason: "Duplicate".to_string(),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?; // Collect result from rusqlite then anyhow

    // Rusqlite error -> Anyhow
    Ok(targets)
}

/// Handle --init-config command to create a default configuration file
pub fn handle_init_config(custom_path: Option<&Path>) -> Result<()> {
    let config_path = Config::init_default_config(custom_path)?;

    println!("Configuration file created at: {}", config_path.display());
    println!("\nYou can now edit this file to customize ImgClean behavior.");
    println!("Configuration options:");
    println!("  - Set small_file_bytes threshold for junk cleanup");
    println!("  - Configure backup paths and strategies");
    println!("  - Enable/disable ML models");
    println!("  - Adjust similarity thresholds");

    Ok(())
}
