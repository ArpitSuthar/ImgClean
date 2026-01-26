use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use std::time::Duration;

/// Progress bar manager for ImgClean operations
pub struct ProgressManager {
    multi: MultiProgress,
    enabled: bool,
}

impl ProgressManager {
    /// Create a new progress manager
    pub fn new(enabled: bool) -> Self {
        Self {
            multi: MultiProgress::new(),
            enabled,
        }
    }

    /// Create a progress bar for scanning files
    pub fn create_scan_bar(&self, message: &str) -> ProgressBar {
        if !self.enabled {
            return ProgressBar::hidden();
        }

        let pb = self.multi.add(ProgressBar::new_spinner());
        pb.set_style(
            ProgressStyle::default_spinner()
                .template("{spinner:.green} [{elapsed_precise}] {msg}")
                .unwrap()
                .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]),
        );
        pb.set_message(message.to_string());
        pb.enable_steady_tick(Duration::from_millis(100));
        pb
    }

    /// Create a progress bar for processing items with known count
    pub fn create_progress_bar(&self, total: u64, message: &str) -> ProgressBar {
        if !self.enabled {
            return ProgressBar::hidden();
        }

        let pb = self.multi.add(ProgressBar::new(total));
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{msg}\n{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta})")
                .unwrap()
                .progress_chars("#>-"),
        );
        pb.set_message(message.to_string());
        pb
    }

    /// Create a progress bar for batch processing
    pub fn create_batch_bar(&self, total: u64, message: &str) -> ProgressBar {
        if !self.enabled {
            return ProgressBar::hidden();
        }

        let pb = self.multi.add(ProgressBar::new(total));
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{msg}\n[{elapsed_precise}] [{bar:40.green/white}] {pos}/{len} images/sec: {per_sec}")
                .unwrap()
                .progress_chars("=>-"),
        );
        pb.set_message(message.to_string());
        pb
    }

    /// Finish and clear a progress bar with a message
    pub fn finish_with_message(&self, pb: &ProgressBar, message: &str) {
        if self.enabled {
            pb.finish_with_message(message.to_string());
        }
    }

    /// Clear all progress bars
    pub fn clear(&self) {
        if self.enabled {
            self.multi.clear().ok();
        }
    }
}

/// Helper function to create a simple progress bar
pub fn create_simple_progress(total: u64, enabled: bool) -> ProgressBar {
    if !enabled {
        return ProgressBar::hidden();
    }

    let pb = ProgressBar::new(total);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("[{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({percent}%)")
            .unwrap()
            .progress_chars("#>-"),
    );
    pb
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_progress_manager_creation() {
        let pm = ProgressManager::new(true);
        assert!(pm.enabled);

        let pm_disabled = ProgressManager::new(false);
        assert!(!pm_disabled.enabled);
    }

    #[test]
    fn test_disabled_progress_bars_are_hidden() {
        let pm = ProgressManager::new(false);
        let pb = pm.create_scan_bar("Test");
        assert!(pb.is_hidden());
    }
}
