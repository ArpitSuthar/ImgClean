use crate::enrichment::traits::SignatureProcessor;
use crate::models::asset::Asset;
use crate::utils::model_manager::ModelManager;
use anyhow::{bail, Context, Result};
use image::{DynamicImage, GenericImageView};
use ort::session::{builder::GraphOptimizationLevel, Session};
use std::sync::{Arc, Mutex};

pub struct MobileNetProcessor {
    session: Arc<Mutex<Session>>,
}

impl MobileNetProcessor {
    pub fn new() -> Result<Self> {
        // Get model path (downloads if needed)
        let model_path =
            ModelManager::get_model_path("mobilenet").context("Failed to get MobileNet model")?;

        // Initialize ONNX session
        let session = Session::builder()?
            .with_optimization_level(GraphOptimizationLevel::Level3)?
            .commit_from_file(&model_path)
            .context("Failed to load MobileNet ONNX model")?;

        Ok(Self {
            session: Arc::new(Mutex::new(session)),
        })
    }

    /// Preprocess image for MobileNet V2 (224x224, RGB, normalized)
    fn preprocess(&self, image: &DynamicImage) -> Vec<f32> {
        // MobileNet expects 224x224 RGB input
        let img = image.resize_exact(224, 224, image::imageops::FilterType::Lanczos3);
        let rgb = img.to_rgb8();

        // Convert to CHW format and normalize to [0, 1]
        let mut input_data = vec![0.0f32; 3 * 224 * 224];

        for (channel_offset, channel) in [0, 1, 2].iter().enumerate() {
            for y in 0..224 {
                for x in 0..224 {
                    let pixel = rgb.get_pixel(x as u32, y as u32);
                    let idx = channel_offset * (224 * 224) + y * 224 + x;
                    // Normalize to [0, 1]
                    input_data[idx] = pixel[*channel] as f32 / 255.0;
                }
            }
        }

        input_data
    }
}

impl SignatureProcessor for MobileNetProcessor {
    fn algorithm_id(&self) -> &str {
        "mobilenet_v2"
    }

    fn version(&self) -> &str {
        "1.0.0"
    }

    fn vector_dimension(&self) -> usize {
        // MobileNetV2 output is 1000 classes (using that for embedding)
        1000
    }

    fn process(&self, image: &DynamicImage, _asset: &Asset) -> Result<Vec<u8>> {
        // Preprocess image
        let input_data = self.preprocess(image);

        // Create input tensor using (shape, data) tuple format
        let shape = vec![1_usize, 3, 224, 224];
        let input_tensor =
            ort::value::Value::from_array((shape.as_slice(), input_data.into_boxed_slice()))?;

        // Create inputs
        use ort::session::SessionInputValue;
        use std::borrow::Cow;
        let inputs: Vec<(Cow<str>, SessionInputValue)> =
            vec![(Cow::Borrowed("input"), input_tensor.into())];

        // Run inference (need mutex lock)
        let mut session = self.session.lock().unwrap();
        let outputs = session
            .run(inputs)
            .context("Failed to run MobileNet inference")?;

        // Extract embedding
        let embedding = outputs.values().next().context("No output from model")?;

        // Extract tensor data - ort 2.0 returns (&Shape, &[T])
        let (_shape, embedding_data) = embedding.try_extract_tensor::<f32>()?;

        // Validate output dimension
        if embedding_data.len() < self.vector_dimension() {
            bail!(
                "Model output dimension {} is less than expected {}",
                embedding_data.len(),
                self.vector_dimension()
            );
        }

        // Take first N dimensions (1000 for MobileNet classification output)
        let embedding_vec: Vec<f32> = embedding_data
            .iter()
            .take(self.vector_dimension())
            .copied()
            .collect();

        // Convert f32 to bytes for storage
        let mut bytes = Vec::with_capacity(embedding_vec.len() * 4);
        for val in embedding_vec {
            bytes.extend_from_slice(&val.to_le_bytes());
        }

        Ok(bytes)
    }

    fn metadata(&self, image: &DynamicImage) -> Option<serde_json::Value> {
        Some(serde_json::json!({
            "input_size": "224x224",
            "original_size": format!("{}x{}", image.width(), image.height()),
        }))
    }
}
