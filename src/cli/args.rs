use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "imgclean", version, about = "Intelligent Image Cleanup Tool")]
pub struct Cli {
    /// Initialize a default configuration file
    #[arg(long)]
    pub init_config: bool,

    /// Path to configuration file
    #[arg(long, value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Run in dry-run mode (default). No files are deleted.
    #[arg(long, default_value_t = true)]
    pub dry_run: bool,

    /// Execute pending deletions.
    #[arg(long)]
    pub execute: bool,

    /// Skip confirmation prompts
    #[arg(long)]
    pub force: bool,

    /// Verbose logging
    #[arg(short, long)]
    pub verbose: bool,

    /// Enable ML-based semantic matching (options: mobilenet, clip)
    #[arg(long, value_name = "MODEL")]
    pub ml_model: Option<String>,

    /// Root directory to scan (optional if --init-config is used)
    pub path: Option<PathBuf>,
}
