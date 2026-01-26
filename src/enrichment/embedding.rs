use crate::enrichment::traits::SimilarityScorer;
use anyhow::{bail, Result};

pub struct MLEmbeddingScorer;

impl MLEmbeddingScorer {
    /// Convert byte slice to f32 vector
    fn bytes_to_f32(bytes: &[u8]) -> Result<Vec<f32>> {
        if !bytes.len().is_multiple_of(4) {
            bail!("Invalid embedding byte length: must be multiple of 4");
        }

        let mut vec = Vec::with_capacity(bytes.len() / 4);
        for chunk in bytes.chunks_exact(4) {
            let value = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            vec.push(value);
        }

        Ok(vec)
    }

    /// Compute cosine similarity between two embeddings
    /// Returns value in [0.0, 1.0] where 1.0 = identical
    fn cosine_similarity(a: &[f32], b: &[f32]) -> Result<f32> {
        if a.len() != b.len() {
            bail!("Embedding dimension mismatch: {} vs {}", a.len(), b.len());
        }

        if a.is_empty() {
            bail!("Empty embeddings");
        }

        // Compute dot product and magnitudes
        let mut dot_product = 0.0;
        let mut mag_a = 0.0;
        let mut mag_b = 0.0;

        for i in 0..a.len() {
            dot_product += a[i] * b[i];
            mag_a += a[i] * a[i];
            mag_b += b[i] * b[i];
        }

        mag_a = mag_a.sqrt();
        mag_b = mag_b.sqrt();

        // Avoid division by zero
        if mag_a == 0.0 || mag_b == 0.0 {
            return Ok(0.0);
        }

        // Cosine similarity: dot(a,b) / (||a|| * ||b||)
        // Range: [-1, 1], normalize to [0, 1]
        let similarity = dot_product / (mag_a * mag_b);

        // Clamp and normalize to [0, 1]
        let normalized = (similarity + 1.0) / 2.0;

        Ok(normalized.clamp(0.0, 1.0))
    }
}

impl SimilarityScorer for MLEmbeddingScorer {
    fn algorithm_id(&self) -> &str {
        "ml_embedding_cosine"
    }

    fn version(&self) -> &str {
        "1.0.0"
    }

    fn compare(&self, vector_a: &[u8], vector_b: &[u8]) -> Result<f32> {
        let embedding_a = Self::bytes_to_f32(vector_a)?;
        let embedding_b = Self::bytes_to_f32(vector_b)?;

        Self::cosine_similarity(&embedding_a, &embedding_b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identical_embeddings() {
        let embedding = vec![1.0f32, 2.0, 3.0, 4.0];
        let sim = MLEmbeddingScorer::cosine_similarity(&embedding, &embedding).unwrap();
        assert!((sim - 1.0).abs() < 0.001); // Should be ~1.0
    }

    #[test]
    fn test_orthogonal_embeddings() {
        let a = vec![1.0f32, 0.0, 0.0];
        let b = vec![0.0f32, 1.0, 0.0];
        let sim = MLEmbeddingScorer::cosine_similarity(&a, &b).unwrap();
        assert!((sim - 0.5).abs() < 0.001); // Should be ~0.5 (normalized from 0.0)
    }

    #[test]
    fn test_opposite_embeddings() {
        let a = vec![1.0f32, 0.0, 0.0];
        let b = vec![-1.0f32, 0.0, 0.0];
        let sim = MLEmbeddingScorer::cosine_similarity(&a, &b).unwrap();
        assert!((sim - 0.0).abs() < 0.001); // Should be ~0.0 (normalized from -1.0)
    }

    #[test]
    fn test_bytes_to_f32_conversion() {
        let values = vec![1.5f32, 2.5, 3.5];
        let mut bytes = Vec::new();
        for v in &values {
            bytes.extend_from_slice(&v.to_le_bytes());
        }

        let decoded = MLEmbeddingScorer::bytes_to_f32(&bytes).unwrap();
        assert_eq!(decoded, values);
    }
}
