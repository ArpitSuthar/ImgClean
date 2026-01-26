use super::traits::{SignatureProcessor, SimilarityScorer};
use crate::models::asset::Asset;
use anyhow::Result;
use image::DynamicImage;
use img_hash::{HashAlg, HasherConfig};

pub struct PerceptualHashProcessor;

impl SignatureProcessor for PerceptualHashProcessor {
    fn algorithm_id(&self) -> &str {
        "phash_v1"
    }
    fn version(&self) -> &str {
        "1.0.0"
    }
    fn vector_dimension(&self) -> usize {
        1
    }

    fn process(&self, image: &DynamicImage, _asset: &Asset) -> Result<Vec<u8>> {
        // Using Gradient (dHash) as a robust default perceptual hash
        let hasher = HasherConfig::new().hash_alg(HashAlg::Gradient).to_hasher();
        let hash = hasher.hash_image(image);
        Ok(hash.as_bytes().to_vec())
    }
}

pub struct PerceptualHashScorer;

impl SimilarityScorer for PerceptualHashScorer {
    fn algorithm_id(&self) -> &str {
        "phash_v1"
    }
    fn version(&self) -> &str {
        "1.0.0"
    }

    fn compare(&self, vector_a: &[u8], vector_b: &[u8]) -> Result<f32> {
        if vector_a.len() != 8 || vector_b.len() != 8 {
            return Ok(0.0); // Invalid length, cannot compare
        }

        let a = u64::from_le_bytes(vector_a.try_into()?);
        let b = u64::from_le_bytes(vector_b.try_into()?);
        let dist = (a ^ b).count_ones();

        // Normalize 0-64 to 1.0-0.0
        // Distance 0 => 1.0 (Identical)
        // Distance 64 => 0.0 (Different)
        Ok(1.0 - (dist as f32 / 64.0))
    }
}
