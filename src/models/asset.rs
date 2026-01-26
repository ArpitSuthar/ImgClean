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

/// Builder for creating Asset instances
#[derive(Default)]
pub struct AssetBuilder {
    path: String,
    file_hash: String,
    sampling_hash: Option<String>,
    mtime: i64,
    size_bytes: i64,
    width: Option<u32>,
    height: Option<u32>,
    format: Option<String>,
}

impl AssetBuilder {
    pub fn new(path: String, file_hash: String, mtime: i64, size_bytes: i64) -> Self {
        Self {
            path,
            file_hash,
            mtime,
            size_bytes,
            sampling_hash: None,
            width: None,
            height: None,
            format: None,
        }
    }

    pub fn sampling_hash(mut self, sampling_hash: Option<String>) -> Self {
        self.sampling_hash = sampling_hash;
        self
    }

    pub fn dimensions(mut self, width: Option<u32>, height: Option<u32>) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn format(mut self, format: Option<String>) -> Self {
        self.format = format;
        self
    }

    pub fn build(self) -> Asset {
        Asset {
            id: 0,
            path: self.path,
            file_hash: self.file_hash,
            sampling_hash: self.sampling_hash,
            mtime: self.mtime,
            size_bytes: self.size_bytes,
            width: self.width,
            height: self.height,
            format: self.format,
            scan_timestamp: chrono::Utc::now().timestamp(),
            dirty: true,
        }
    }
}
