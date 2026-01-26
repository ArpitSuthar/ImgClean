use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
pub enum OrchestratorStrategy {
    Intersection,
    Union,
    Weighted,
}

pub struct ComparisonResult {
    pub confidence: f32,
    pub per_algorithm_scores: HashMap<String, f32>,
}

impl OrchestratorStrategy {
    pub fn combine(&self, scores: &HashMap<String, f32>, weights: &HashMap<String, f32>) -> f32 {
        if scores.is_empty() {
            return 0.0;
        }

        match self {
            OrchestratorStrategy::Intersection => scores.values().cloned().fold(1.0, f32::min),
            OrchestratorStrategy::Union => scores.values().cloned().fold(0.0, f32::max),
            OrchestratorStrategy::Weighted => {
                let mut sum = 0.0;
                let mut total_weight = 0.0;
                for (algo, score) in scores {
                    let w = weights.get(algo).unwrap_or(&1.0);
                    sum += score * w;
                    total_weight += w;
                }
                if total_weight == 0.0 {
                    0.0
                } else {
                    sum / total_weight
                }
            }
        }
    }
}
