pub mod change_detector;
pub mod filters;
pub mod walker;

use self::change_detector::ChangeDetector;
use self::walker::ImageWalker;
use crate::db::Database;
use crate::models::asset::Asset;
use crate::utils::hashing::{compute_sampling_hash, compute_sha256};
use anyhow::Result;
use std::path::Path;

pub struct IngestionPipeline {
    db: Database,
}

#[derive(Default, Debug)]
pub struct IngestionStats {
    pub new: usize,
    pub modified: usize,
    pub unchanged: usize,
    pub scan_timestamp: i64,
}

impl IngestionPipeline {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub fn run(&self, root: &Path, use_sampling_hash: bool) -> Result<IngestionStats> {
        let mut stats = IngestionStats {
            scan_timestamp: chrono::Utc::now().timestamp(),
            ..Default::default()
        };

        // Canonicalize root path for consistent DB storage
        let root = std::fs::canonicalize(root).unwrap_or(root.to_path_buf());

        for entry in ImageWalker::walk(&root) {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            if !ImageWalker::is_image(path) {
                continue;
            }

            self.process_file(path, &mut stats, use_sampling_hash)?;
        }

        // Prune deleted files
        let _deleted = self.db.prune_unseen_assets(stats.scan_timestamp)?;

        Ok(stats)
    }

    fn process_file(
        &self,
        path: &Path,
        stats: &mut IngestionStats,
        use_sampling_hash: bool,
    ) -> Result<()> {
        let metadata = std::fs::metadata(path)?;
        let mtime = metadata
            .modified()?
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs() as i64;
        let size = metadata.len() as i64;
        let path_str = path.to_string_lossy().to_string();

        if let Some(mut asset) = self.db.get_asset_by_path(&path_str)? {
            if ChangeDetector::should_update(path, &asset, mtime, size, use_sampling_hash)? {
                // Update
                asset.mtime = mtime;
                asset.size_bytes = size;
                asset.file_hash = compute_sha256(path)?;
                if use_sampling_hash {
                    asset.sampling_hash = Some(compute_sampling_hash(path)?);
                }
                asset.scan_timestamp = stats.scan_timestamp;
                asset.dirty = true;

                let (w, h, fmt) = get_image_metadata(path);
                asset.width = w;
                asset.height = h;
                asset.format = fmt;

                self.db.update_asset(&asset)?;
                stats.modified += 1;
            } else {
                // Unchanged
                self.db.touch_asset(asset.id, stats.scan_timestamp)?;
                stats.unchanged += 1;
            }
        } else {
            // New
            let file_hash = compute_sha256(path)?;
            let sampling_hash = if use_sampling_hash {
                Some(compute_sampling_hash(path)?)
            } else {
                None
            };
            let (width, height, format) = get_image_metadata(path);

            let mut asset = Asset::new(
                path_str,
                file_hash,
                sampling_hash,
                mtime,
                size,
                width,
                height,
                format,
            );
            asset.scan_timestamp = stats.scan_timestamp;

            self.db.insert_asset(&asset)?;
            stats.new += 1;
        }
        Ok(())
    }
}

fn get_image_metadata(path: &Path) -> (Option<u32>, Option<u32>, Option<String>) {
    match image::image_dimensions(path) {
        Ok((w, h)) => {
            let fmt = path
                .extension()
                .and_then(|s| s.to_str())
                .map(|s| s.to_lowercase());
            (Some(w), Some(h), fmt)
        }
        Err(_) => (None, None, None),
    }
}
