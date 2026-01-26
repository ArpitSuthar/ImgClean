# Implementation Plan: Build ImgClean Application

**Branch**: `001-build-imgclean-app` | **Date**: 2026-01-22 | **Spec**: [specs/001-build-imgclean-app/spec.md](spec.md)
**Input**: Feature specification from `/specs/001-build-imgclean-app/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Build the initial version (v1.0) of ImgClean, a cross-platform CLI tool for finding and cleaning duplicate images. The system features a 4-phase pipeline (Ingestion, Enrichment, Analysis, Execution), supports Perceptual Hashing and ML embeddings (MobileNet/CLIP), and enforces strict safety protocols for file deletion. It uses a SQLite database for state persistence and incremental scanning.

## Technical Context

**Language/Version**: Rust (Edition 2021+)
**Primary Dependencies**: 
- `rusqlite` (SQLite)
- `ort` (ONNX Runtime)
- `image`, `img_hash`, `imageproc` (Image processing)
- `rayon` (Parallelism), `tokio` (Async I/O)
- `clap`, `ratatui` (CLI/TUI)
**Storage**: SQLite (embedded)
**Testing**: `cargo test` (Unit/Integration)
**Target Platform**: Linux (x86_64, aarch64), macOS, Windows
**Project Type**: Single CLI Application
**Performance Goals**: >100 images/sec ingestion; <5 min analysis for 10k images
**Constraints**: Memory bounded (streaming), Offline capability, Safety-critical (backups required)
**Scale/Scope**: 10k-100k images typical, up to 1M potential

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- [x] **I. Immutable Domain Primitives**: Assets/Signatures/Plans modeled as immutable structs/DB rows? **YES** (Spec Requirement)
- [x] **II. Decoupled & Resumable Pipelines**: 4-phase architecture (Ingest/Enrich/Analyze/Exec)? **YES** (Spec Requirement)
- [x] **III. Safety First Execution**: User approval + Hash verification + Backups? **YES** (User Story 2)
- [x] **IV. Algorithm Independence**: Trait-based `SimilarityScorer`/`SignatureProcessor`? **YES** (Spec Design)
- [x] **V. Performance & Resource Awareness**: Rust + GPU batching + Streaming? **YES** (Technical Context)
- [x] **VI. Verifiable Quality**: Quality metrics (Laplacian) implemented? **YES** (User Story 4 / Keepers)

## Project Structure

### Documentation (this feature)

```text
specs/001-build-imgclean-app/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output (CLI help/Config schema)
└── tasks.md             # Phase 2 output
```

### Source Code (repository root)

```text
src/
├── main.rs              # Entry point
├── lib.rs               # Library root
├── models/              # Domain entities (Asset, Signature, ActionPlan)
├── db/                  # Database schema and access
├── ingestion/           # Phase 1: Crawler & Change Detection
├── enrichment/          # Phase 2: Processors (Traits + Impls)
├── analysis/            # Phase 3: Orchestrator & Grouping
├── execution/           # Phase 4: Deletion & Backup
├── cli/                 # Command line parsing & TUI
└── utils/               # Shared utilities (Hashing, etc.)

tests/
├── integration/         # E2E pipeline tests
└── unit/                # Component tests
```

**Structure Decision**: Standard Rust binary structure with modular separation of concerns aligning to the 4 pipeline phases.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| N/A       | N/A        | N/A                                 |
