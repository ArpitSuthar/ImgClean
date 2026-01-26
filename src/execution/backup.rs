use anyhow::{Result, Context};
use std::path::{Path, PathBuf};
use std::fs;

pub struct BackupService {
    root: PathBuf,
}

impl BackupService {
    pub fn new<P: AsRef<Path>>(root: P) -> Result<Self> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(&root).context("Failed to create backup root")?;
        Ok(Self { root })
    }

    pub fn backup(&self, source: &Path, session_id: &str) -> Result<PathBuf> {
        // Create session-specific backup folder
        let session_root = self.root.join(session_id);
        
        // Mirror structure: remove drive/root prefix
        // e.g. /home/user/img.jpg -> imgclean_backups/session/home/user/img.jpg
        let relative_path = match source.is_absolute() {
            true => {
                // Skip the root component (e.g., / or C:\)
                source.components().skip(1).collect::<PathBuf>()
            },
            false => source.to_path_buf()
        };
        
        let target_path = session_root.join(relative_path);
        
        if let Some(parent) = target_path.parent() {
            fs::create_dir_all(parent)?;
        }
        
        fs::copy(source, &target_path)?;
        
        Ok(target_path)
    }
}
