use crate::models::asset::Asset;
use crate::utils::hashing::compute_sampling_hash;
use anyhow::Result;
use std::path::Path;

pub struct ChangeDetector;

impl ChangeDetector {
    pub fn should_update(
        path: &Path,
        existing: &Asset,
        current_mtime: i64,
        current_size: i64,
        use_sampling_hash: bool,
    ) -> Result<bool> {
        if use_sampling_hash {
            // v1.5: Sampling hash
            let sample_hash = compute_sampling_hash(path)?;
            let existing_sample = existing.sampling_hash.as_deref().unwrap_or("");
            Ok(sample_hash != existing_sample)
        } else {
            // v1.0: mtime + size
            Ok(existing.mtime != current_mtime || existing.size_bytes != current_size)
        }
    }
}
