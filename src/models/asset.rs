use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Asset {
    pub id: i64,
    pub path: String,
    pub file_hash: String,
    pub sampling_hash: Option<String>,
    pub mtime: i64,
    pub size_bytes: i64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub format: Option<String>,
    pub scan_timestamp: i64,
    pub dirty: bool,
}

impl Asset {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        path: String,
        file_hash: String,
        sampling_hash: Option<String>,
        mtime: i64,
        size_bytes: i64,
        width: Option<u32>,
        height: Option<u32>,
        format: Option<String>,
    ) -> Self {
        Self {
            id: 0,
            path,
            file_hash,
            sampling_hash,
            mtime,
            size_bytes,
            width,
            height,
            format,
            scan_timestamp: chrono::Utc::now().timestamp(),
            dirty: true,
        }
    }
}
