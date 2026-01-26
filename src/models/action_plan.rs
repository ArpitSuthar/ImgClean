use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionPlan {
    pub session_id: String,
    pub created_at: i64,
    pub deletion_targets: Vec<DeletionTarget>,
    pub user_approved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeletionTarget {
    pub asset_id: i64,
    pub path: PathBuf,
    pub content_hash: String,
    pub backup_path: PathBuf,
    pub reason: String,
}
