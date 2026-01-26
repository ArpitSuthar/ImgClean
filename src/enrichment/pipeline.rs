use super::traits::SignatureProcessor;
use crate::db::Database;
use crate::models::asset::Asset;
use crate::models::signature::Signature;
use anyhow::{Context, Result};
use image::io::Reader as ImageReader;
use std::sync::Arc;

pub struct EnrichmentPipeline {
    db: Database,
    processors: Vec<Arc<dyn SignatureProcessor>>,
}

impl EnrichmentPipeline {
    pub fn new(db: Database) -> Self {
        Self {
            db,
            processors: Vec::new(),
        }
    }

    pub fn register<P: SignatureProcessor + 'static>(&mut self, processor: P) {
        self.processors.push(Arc::new(processor));
    }

    pub fn run(&self) -> Result<usize> {
        let dirty_assets = self.fetch_dirty_assets()?;
        let total = dirty_assets.len();

        // TODO: Parallelize/Batch
        for asset in dirty_assets {
            self.process_asset(&asset)?;
        }

        Ok(total)
    }

    fn fetch_dirty_assets(&self) -> Result<Vec<Asset>> {
        let conn = self.db.get_conn();
        let mut stmt = conn.prepare("SELECT id, path, file_hash, sampling_hash, mtime, size_bytes, width, height, format, scan_timestamp, dirty FROM assets WHERE dirty = 1")?;

        let assets = stmt
            .query_map([], |row| {
                Ok(Asset {
                    id: row.get(0)?,
                    path: row.get(1)?,
                    file_hash: row.get(2)?,
                    sampling_hash: row.get(3)?,
                    mtime: row.get(4)?,
                    size_bytes: row.get(5)?,
                    width: row.get(6)?,
                    height: row.get(7)?,
                    format: row.get(8)?,
                    scan_timestamp: row.get(9)?,
                    dirty: row.get(10)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(assets)
    }

    fn process_asset(&self, asset: &Asset) -> Result<()> {
        // Load image
        // We use image crate. handle errors gracefully (corrupt file).
        let img = match ImageReader::open(&asset.path)
            .with_context(|| format!("Failed to open image: {}", asset.path))?
            .with_guessed_format()?
            .decode()
        {
            Ok(img) => img,
            Err(e) => {
                eprintln!("Skipping corrupt image {}: {}", asset.path, e);
                // Mark clean so we don't retry forever?
                // Or maybe mark as error? Spec says "warn, log, and skip".
                // I'll mark clean to avoid stuck loop.
                self.mark_clean(asset.id)?;
                return Ok(());
            }
        };

        for processor in &self.processors {
            let vector = processor.process(&img, asset)?;

            let signature = Signature {
                id: 0,
                asset_id: asset.id,
                algorithm_id: processor.algorithm_id().to_string(),
                algorithm_version: processor.version().to_string(),
                vector,
                vector_dimension: processor.vector_dimension(),
                metadata: processor.metadata(&img),
            };

            self.save_signature(&signature)?;
        }

        self.mark_clean(asset.id)?;
        Ok(())
    }

    fn save_signature(&self, sig: &Signature) -> Result<()> {
        let conn = self.db.get_conn();
        let metadata_str = sig.metadata.as_ref().map(|v| v.to_string());
        conn.execute(
            "INSERT OR REPLACE INTO signatures (asset_id, algorithm_id, algorithm_version, vector, vector_dimension, metadata) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                sig.asset_id,
                sig.algorithm_id,
                sig.algorithm_version,
                sig.vector,
                sig.vector_dimension as i64,
                metadata_str
            ],
        )?;
        Ok(())
    }

    fn mark_clean(&self, asset_id: i64) -> Result<()> {
        let conn = self.db.get_conn();
        conn.execute("UPDATE assets SET dirty = 0 WHERE id = ?1", [asset_id])?;
        Ok(())
    }
}
