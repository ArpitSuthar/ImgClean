pub mod keeper;
pub mod strategy;

use self::keeper::select_keeper;
use self::strategy::{ComparisonResult, OrchestratorStrategy};
use crate::db::Database;
use crate::enrichment::traits::SimilarityScorer;
use crate::models::asset::Asset;
use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;

pub struct AnalysisPipeline {
    db: Database,
    scorers: HashMap<String, Arc<dyn SimilarityScorer>>,
    weights: HashMap<String, f32>,
    strategy: OrchestratorStrategy,
}

impl AnalysisPipeline {
    pub fn new(db: Database) -> Self {
        Self {
            db,
            scorers: HashMap::new(),
            weights: HashMap::new(),
            strategy: OrchestratorStrategy::Intersection,
        }
    }

    pub fn register<S: SimilarityScorer + 'static>(&mut self, scorer: S, weight: f32) {
        let algo_id = scorer.algorithm_id().to_string();
        self.scorers.insert(algo_id.clone(), Arc::new(scorer));
        self.weights.insert(algo_id, weight);
    }

    pub fn run(&self) -> Result<()> {
        let assets = self.fetch_all_assets()?;

        // 1. Bucket by Aspect Ratio + Resolution
        // Simple O(N^2) reduction
        let mut buckets: HashMap<(i32, u32), Vec<Asset>> = HashMap::new();

        for asset in assets {
            if let (Some(w), Some(h)) = (asset.width, asset.height) {
                if h == 0 {
                    continue;
                }
                let ratio = w as f32 / h as f32;
                let bucket_ratio = (ratio * 100.0).round() as i32; // +/- 1% approx
                let bucket_res = self.resolution_bucket(w, h);
                buckets
                    .entry((bucket_ratio, bucket_res))
                    .or_default()
                    .push(asset);
            }
        }

        let session_id = uuid::Uuid::new_v4().to_string();

        for (_, bucket_assets) in buckets {
            if bucket_assets.len() < 2 {
                continue;
            }

            // Compare all pairs in bucket
            // In a full implementation, we'd fetch signatures in bulk.
            // Here, we'll fetch on demand or cache.
            // Caching is better.

            for i in 0..bucket_assets.len() {
                for j in (i + 1)..bucket_assets.len() {
                    let a = &bucket_assets[i];
                    let b = &bucket_assets[j];

                    let result = self.compare(a, b)?;
                    if result.confidence >= 0.95 {
                        // Default threshold
                        self.create_candidate_group(&session_id, a, b, &result)?;
                    }
                }
            }
        }

        Ok(())
    }

    fn fetch_all_assets(&self) -> Result<Vec<Asset>> {
        let conn = self.db.get_conn();
        let mut stmt = conn.prepare("SELECT id, path, file_hash, sampling_hash, mtime, size_bytes, width, height, format, scan_timestamp, dirty FROM assets WHERE dirty = 0")?;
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

    fn resolution_bucket(&self, w: u32, h: u32) -> u32 {
        let pixels = w * h;
        if pixels < 1_000_000 {
            0
        } else if pixels < 5_000_000 {
            1
        } else {
            2
        }
    }

    fn compare(&self, a: &Asset, b: &Asset) -> Result<ComparisonResult> {
        let mut scores = HashMap::new();

        for (id, scorer) in &self.scorers {
            // Fetch sigs
            // Inefficent DB calls in loop, but acceptable for MVP
            let sig_a = self.fetch_signature(a.id, id)?;
            let sig_b = self.fetch_signature(b.id, id)?;

            if let (Some(sa), Some(sb)) = (sig_a, sig_b) {
                let score = scorer.compare(&sa, &sb)?;
                scores.insert(id.clone(), score);
            }
        }

        let confidence = self.strategy.combine(&scores, &self.weights);

        Ok(ComparisonResult {
            confidence,
            per_algorithm_scores: scores,
        })
    }

    fn fetch_signature(&self, asset_id: i64, algo_id: &str) -> Result<Option<Vec<u8>>> {
        let conn = self.db.get_conn();
        let mut stmt = conn
            .prepare("SELECT vector FROM signatures WHERE asset_id = ?1 AND algorithm_id = ?2")?;
        let mut rows = stmt.query(rusqlite::params![asset_id, algo_id])?;

        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }

    fn create_candidate_group(
        &self,
        session: &str,
        a: &Asset,
        b: &Asset,
        res: &ComparisonResult,
    ) -> Result<()> {
        let conn = self.db.get_conn();

        // Simple logic: Create new group for pair.
        // Spec 3.6: Circular logic -> independent groups {A,B}, {B,C}.
        // We just blindly insert for now.
        // Ideally we check if they are already in a group for this session.
        // For MVP, simplified: insert new group.

        conn.execute(
            "INSERT INTO candidate_groups (session_id, created_at) VALUES (?1, ?2)",
            rusqlite::params![session, chrono::Utc::now().timestamp()],
        )?;
        let group_id = conn.last_insert_rowid();

        // Members
        let _method = res
            .per_algorithm_scores
            .keys()
            .cloned()
            .collect::<Vec<_>>()
            .join(",");

        // Basic keeper logic: Larger file size keeps
        let keeper_id = select_keeper(&[a.clone(), b.clone()])
            .map(|k| k.id)
            .unwrap_or(a.id);
        let non_keeper_id = if keeper_id == a.id { b.id } else { a.id };

        let insert_member = "INSERT INTO candidate_members (group_id, asset_id, confidence_score, is_keeper) VALUES (?1, ?2, ?3, ?4)";

        conn.execute(
            insert_member,
            rusqlite::params![group_id, keeper_id, res.confidence, true],
        )?;
        conn.execute(
            insert_member,
            rusqlite::params![group_id, non_keeper_id, res.confidence, false],
        )?;

        Ok(())
    }
}
