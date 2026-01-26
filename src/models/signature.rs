use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Signature {
    pub id: i64,
    pub asset_id: i64,
    pub algorithm_id: String,
    pub algorithm_version: String,
    pub vector: Vec<u8>,
    pub vector_dimension: usize,
    pub metadata: Option<serde_json::Value>,
}
