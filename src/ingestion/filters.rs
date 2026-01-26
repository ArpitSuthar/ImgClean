use crate::models::asset::Asset;

/// Filter for detecting small files that should be flagged for cleanup
pub struct SmallFileFilter {
    threshold_bytes: Option<u64>,
}

impl SmallFileFilter {
    /// Create a new small file filter with the given threshold
    pub fn new(threshold_bytes: Option<u64>) -> Self {
        Self { threshold_bytes }
    }

    /// Check if an asset should be flagged as a small file
    pub fn is_small_file(&self, asset: &Asset) -> bool {
        if let Some(threshold) = self.threshold_bytes {
            asset.size_bytes <= threshold as i64
        } else {
            false
        }
    }

    /// Apply the filter to a list of assets and return those that are small files
    pub fn filter_small_files<'a>(&self, assets: &'a [Asset]) -> Vec<&'a Asset> {
        assets
            .iter()
            .filter(|asset| self.is_small_file(asset))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_asset(size_bytes: i64) -> Asset {
        Asset {
            id: 0,
            path: "/test/image.jpg".to_string(),
            file_hash: "hash".to_string(),
            sampling_hash: Some("sample".to_string()),
            mtime: 0,
            size_bytes,
            width: Some(100),
            height: Some(100),
            format: Some("jpeg".to_string()),
            scan_timestamp: 0,
            dirty: false,
        }
    }

    #[test]
    fn test_no_threshold() {
        let filter = SmallFileFilter::new(None);
        let asset = create_test_asset(500);
        assert!(!filter.is_small_file(&asset));
    }

    #[test]
    fn test_small_file_detection() {
        let filter = SmallFileFilter::new(Some(1024));

        let small_asset = create_test_asset(500);
        assert!(filter.is_small_file(&small_asset));

        let large_asset = create_test_asset(2048);
        assert!(!filter.is_small_file(&large_asset));

        let exact_asset = create_test_asset(1024);
        assert!(filter.is_small_file(&exact_asset));
    }

    #[test]
    fn test_filter_collection() {
        let filter = SmallFileFilter::new(Some(1024));
        let assets = vec![
            create_test_asset(100),
            create_test_asset(500),
            create_test_asset(1000),
            create_test_asset(2000),
            create_test_asset(5000),
        ];

        let small_files = filter.filter_small_files(&assets);
        assert_eq!(small_files.len(), 3); // 100, 500, 1000
    }
}
