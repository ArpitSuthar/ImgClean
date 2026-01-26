use std::path::Path;
use walkdir::{DirEntry, WalkDir};

pub struct ImageWalker;

impl ImageWalker {
    pub fn walk(root: &Path) -> impl Iterator<Item = walkdir::Result<DirEntry>> {
        WalkDir::new(root)
            .follow_links(false)
            .into_iter()
            .filter_entry(|e| !is_hidden(e))
    }

    pub fn is_image(path: &Path) -> bool {
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| {
                let ext = ext.to_lowercase();
                matches!(
                    ext.as_str(),
                    "jpg"
                        | "jpeg"
                        | "png"
                        | "heif"
                        | "heic"
                        | "webp"
                        | "tiff"
                        | "tif"
                        | "bmp"
                        | "gif"
                )
            })
            .unwrap_or(false)
    }
}

fn is_hidden(entry: &DirEntry) -> bool {
    entry
        .file_name()
        .to_str()
        .map(|s| s.starts_with('.'))
        .unwrap_or(false)
}
