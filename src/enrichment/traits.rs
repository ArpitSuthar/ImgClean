use crate::models::asset::Asset;
use anyhow::Result;
use image::DynamicImage;

pub trait SignatureProcessor: Send + Sync {
    fn algorithm_id(&self) -> &str;
    fn version(&self) -> &str;

    /// Return vector dimension (1 for hashes, N for embeddings)
    fn vector_dimension(&self) -> usize;

    /// Process an image and return its signature vector
    fn process(&self, image: &DynamicImage, asset: &Asset) -> Result<Vec<u8>>;

    /// Optional metadata
    fn metadata(&self, _image: &DynamicImage) -> Option<serde_json::Value> {
        None
    }
}

pub trait SimilarityScorer: Send + Sync {
    fn algorithm_id(&self) -> &str;
    fn version(&self) -> &str;

    /// Compare two signature vectors, return normalized confidence [0.0, 1.0]
    fn compare(&self, vector_a: &[u8], vector_b: &[u8]) -> Result<f32>;
}
