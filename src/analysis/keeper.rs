use crate::models::asset::Asset;
use std::cmp::Ordering;

pub fn select_keeper(assets: &[Asset]) -> Option<&Asset> {
    if assets.is_empty() {
        return None;
    }

    // Priority:
    // 1. Resolution (Width * Height)
    // 2. File Size
    // 3. ID (older ID = older file usually, prefer older? Or newer? Path length?)
    //    Prefer shorter path?

    assets.iter().max_by(|a, b| {
        let res_a = a.width.unwrap_or(0) * a.height.unwrap_or(0);
        let res_b = b.width.unwrap_or(0) * b.height.unwrap_or(0);

        match res_a.cmp(&res_b) {
            Ordering::Equal => {
                match a.size_bytes.cmp(&b.size_bytes) {
                    Ordering::Equal => {
                        // Tiebreaker: ID (stable)
                        // Prefer smaller ID (earlier import)?
                        b.id.cmp(&a.id)
                    }
                    other => other,
                }
            }
            other => other,
        }
    })
}
