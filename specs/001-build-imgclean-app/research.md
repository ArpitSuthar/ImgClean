# Research & Technology Decisions

**Feature**: Build ImgClean Application
**Date**: 2026-01-22

## Decision 1: ML Model Strategy
- **Decision**: Use `ort` (ONNX Runtime) with pre-trained models.
- **Models**:
  - **MobileNetV3 (Small)**: For fast, lightweight embedding generation. Source: ONNX Model Zoo.
  - **CLIP (ViT-B/32)**: For high-quality semantic matching. Source: HuggingFace (converted to ONNX).
- **Rationale**: Rust's `ort` crate provides high-performance inference. Using standard ONNX models avoids the need for Python dependencies or heavy PyTorch/TensorFlow bindings.
- **Alternatives Considered**: 
  - `tract`: Pure Rust inference, but less operator support than ONNX Runtime.
  - `torch-rs`: Too heavy, requires LibTorch.

## Decision 2: Database Layer
- **Decision**: SQLite via `rusqlite` (bundled mode).
- **Rationale**: 
  - Zero-config deployment (single binary).
  - ACID compliance for the critical asset state.
  - `bundled` feature ensures no system library dependency issues on Linux/Windows.
- **Schema Strategy**: Normalized tables (`assets`, `signatures`, `candidate_groups`) to allow N:M relationships between assets and signatures (multiple algorithms).

## Decision 3: Concurrency Model
- **Decision**: Hybrid Parallelism.
  - **I/O (Ingestion)**: `tokio` for async file system traversal.
  - **CPU (Hashing)**: `rayon` for data parallelism across cores.
  - **ML Inference**: Batched execution (batch size 32) to maximize throughput, executed on blocking threads to avoid starving the async runtime.
- **Rationale**: Matches the distinct characteristics of the pipeline phases (I/O bound vs CPU bound).

## Decision 4: Sampling Hash (v1.5 Feature)
- **Decision**: Implement from day one.
- **Mechanism**: Hash first 4KB + last 4KB of file.
- **Rationale**: Prevents "mtime trap" where extracted archives preserve timestamps but might differ in content (or corruption). 100x faster than full hash for change detection.

## Decision 5: Safety Protocols
- **Decision**: Mandatory hash verification + Backup.
- **Flow**: 
  1. Generate Action Plan (read-only).
  2. User Approves.
  3. Execution Loop: 
     a. Re-hash file on disk.
     b. Verify matches DB hash. 
     c. Copy to backup. 
     d. Delete original.
- **Rationale**: Time-of-check to Time-of-use (TOCTOU) race condition mitigation. Files could change between scan and delete.
