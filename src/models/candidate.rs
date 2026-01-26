use serde::{Deserialize, Serialize};
use super::asset::Asset;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateGroup {
    pub id: i64,
    pub session_id: String,
    pub created_at: i64,
    #[serde(default)]
    pub members: Vec<CandidateMember>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateMember {
    pub group_id: i64,
    pub asset_id: i64,
    pub confidence_score: f32,
    pub detection_method: String,
    pub is_keeper: bool,
    pub asset: Option<Asset>,
}
