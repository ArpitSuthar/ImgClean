use anyhow::{Result, bail};
use std::path::Path;
use std::fs;
use crate::utils::hashing::compute_sha256;

pub struct DeletionService;

impl DeletionService {
    pub fn delete(path: &Path, expected_hash: &str) -> Result<()> {
        if !path.exists() {
            bail!("File not found: {:?}", path);
        }
        
        // Critical Safety Check
        let current_hash = compute_sha256(path)?;
        if current_hash != expected_hash {
            bail!("SAFETY ERROR: Hash mismatch for {:?}. Expected {}, got {}. Aborting deletion.", path, expected_hash, current_hash);
        }
        
        fs::remove_file(path)?;
        Ok(())
    }
}
