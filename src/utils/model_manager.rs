use anyhow::{Context, Result};
use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;

pub struct ModelManager;

impl ModelManager {
    pub fn get_model_path(model_name: &str) -> Result<PathBuf> {
        let dirs = ProjectDirs::from("com", "imgclean", "imgclean")
            .context("Could not determine config directory")?;
        let cache_dir = dirs.cache_dir();
        fs::create_dir_all(cache_dir)?;

        let file_name = format!("{}.onnx", model_name);
        let path = cache_dir.join(&file_name);

        if !path.exists() {
            println!("Downloading model {} to {:?}...", model_name, path);
            let url = match model_name {
                "mobilenet" => "https://github.com/onnx/models/raw/main/validated/vision/classification/mobilenet/model/mobilenetv2-7.onnx",
                _ => anyhow::bail!("Unknown model: {}", model_name),
            };

            let mut response = reqwest::blocking::get(url)?;
            let mut file = fs::File::create(&path)?;
            response.copy_to(&mut file)?;
            println!("Download complete.");
        }

        Ok(path)
    }
}
