use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;

/// Compute full SHA-256 hash of a file
pub fn compute_sha256(path: &Path) -> Result<String> {
    let file =
        File::open(path).with_context(|| format!("Failed to open file for hashing: {:?}", path))?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();

    std::io::copy(&mut reader, &mut hasher)?;

    Ok(format!("{:x}", hasher.finalize()))
}

/// Compute sampling hash (first 4KB + last 4KB)
/// Faster than full SHA-256, more reliable than mtime
pub fn compute_sampling_hash(path: &Path) -> Result<String> {
    let file = File::open(path)
        .with_context(|| format!("Failed to open file for sampling hash: {:?}", path))?;
    let file_size = file.metadata()?.len();

    const SAMPLE_SIZE: u64 = 4096; // 4KB

    let mut hasher = Sha256::new();
    let mut reader = BufReader::new(file);

    // Hash first 4KB
    let head_size = std::cmp::min(file_size, SAMPLE_SIZE);
    let mut head_buffer = vec![0u8; head_size as usize];
    reader.read_exact(&mut head_buffer)?;
    hasher.update(&head_buffer);

    // Hash last 4KB (if file is large enough)
    if file_size > SAMPLE_SIZE * 2 {
        reader.seek(SeekFrom::End(-(SAMPLE_SIZE as i64)))?;
        let mut tail_buffer = vec![0u8; SAMPLE_SIZE as usize];
        reader.read_exact(&mut tail_buffer)?;
        hasher.update(&tail_buffer);
    } else if file_size > SAMPLE_SIZE {
        // If file is between 4KB and 8KB, read the rest
        // Actually, logic in spec: if file_size > SAMPLE_SIZE * 2.
        // If between SAMPLE_SIZE and 2*SAMPLE_SIZE, we just hashed the first 4KB.
        // The spec logic says:
        // if file_size > SAMPLE_SIZE * 2 { seek end... }
        // This implies for files between 4KB and 8KB, only the first 4KB is hashed.
        // This is fine for a sampling hash definition, adhering to spec.
    }

    Ok(format!("{:x}", hasher.finalize()))
}
