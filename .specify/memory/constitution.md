<!--
Sync Impact Report:
- Version change: Template → 1.0.0
- List of modified principles: Defined new principles derived from ImgClean Specification v1.0
  - Immutable Domain Primitives
  - Decoupled & Resumable Pipelines
  - Safety First Execution
  - Algorithm Independence (Plugin Architecture)
  - Performance & Resource Awareness
  - Verifiable Quality & Observability
- Added sections: Technical Constraints & Stack, Development Workflow
- Removed sections: None (template placeholders filled)
- Templates requiring updates: None (generic templates compatible)
- Follow-up TODOs: None
-->
# ImgClean Constitution

## Core Principles

### I. Immutable Domain Primitives
The domain model relies on strict immutability. An **Asset** is an immutable reference to a file state at a specific point in time; if `mtime` or content changes, it is a new Asset. **Signatures** are derived deterministically and are versioned. **Action Plans** (Sessions) are immutable records of intended mutations.
*Rationale: Ensures architectural clarity, simplifies change detection, and enables robust rollback/safety mechanisms.*

### II. Decoupled & Resumable Pipelines
The system MUST be separated into four isolated, resumable pipelines: **Ingestion** (I/O bound), **Enrichment** (CPU/GPU bound), **Analysis** (Memory bound), and **Execution** (Destructive I/O). Filesystem I/O is unreliable and must be isolated.
*Rationale: Prevents partial failures from corrupting state, allows independent optimization (e.g., GPU batching for Enrichment), and ensures resumability after interruptions.*

### III. Safety First Execution
Destructive operations (specifically file deletion) are RESTRICTED to the **Execution Pipeline**.
- **User Approval**: Explicit sign-off (interactive or flag-based) is required before any deletion.
- **Verification**: Content hashes MUST be verified against the database before deletion.
- **Reversibility**: Backups with manifest generation are mandatory unless explicitly disabled by the user (dangerous mode).
*Rationale: Data loss is the worst-case scenario; the system must be paranoid about verification and rollback.*

### IV. Algorithm Independence (Plugin Architecture)
All similarity detection logic MUST use the internal trait system (`SignatureProcessor` and `SimilarityScorer`). Algorithms (pHash, MobileNet, CLIP, etc.) must be implemented as isolated plugins with versioning. The Orchestrator MUST NOT couple to specific algorithm internals.
*Rationale: Allows adding/swapping algorithms without schema changes, enables A/B testing, and facilitates future external plugin support.*

### V. Performance & Resource Awareness
The application MUST be native, performant, and resource-conscious.
- **Language**: Rust (Memory safety + performance).
- **Concurrency**: Parallelize CPU tasks, batch GPU inference, and async I/O.
- **Bounds**: Memory usage must be bounded (streaming processing for large datasets).
- **Cross-Platform**: Must support Linux, macOS, and Windows.
*Rationale: Users may process 100k+ images on consumer hardware; efficiency is a core product feature.*

### VI. Verifiable Quality & Observability
Quality metrics (e.g., blur detection) are first-class citizens for automated keeper selection. Comprehensive testing (unit, integration) is mandatory for all core logic. The CLI must provide transparency (dry-run scores, progress bars, structured logging).
*Rationale: Users trust the tool with their memories; opaque decisions or buggy behavior are unacceptable.*

## Technical Constraints & Stack

- **Primary Language**: Rust (Edition 2021+).
- **Database**: SQLite via `rusqlite` (ACID guarantees, single-file portability).
- **ML Runtime**: ONNX Runtime via `ort` (Pre-built binaries preferred to avoid compilation complexity).
- **Key Crates**: `image` (decoding), `rayon` (parallelism), `tokio` (async), `clap` (CLI), `ratatui` (TUI).
- **Architectures**: x86_64 and ARM64 (aarch64).
- **Version Control**: Semantic Versioning (MAJOR.MINOR.PATCH).

## Development Workflow

- **Design First**: All major features require a plan and spec update before implementation.
- **Schema Evolution**: Database migrations must be additive and backward-compatible where possible.
- **Testing**:
  - **Unit**: Mock scorers to test orchestration logic.
  - **Integration**: Verify pipeline flow with sample image sets.
  - **Safety**: Test rollback and hash verification scenarios.
- **Documentation**: Updates to `imgclean_spec.txt` or usage docs must accompany functional changes.

## Governance

This Constitution supersedes all other project documentation. Amendments require a Pull Request with a corresponding version bump in the Constitution header and a sync impact report.

- **Compliance**: All Pull Requests must be reviewed against these Core Principles.
- **Versioning**: MAJOR version bumps required for breaking changes to Domain Primitives or Safety Protocols.
- **Guidance**: Refer to `imgclean_spec.txt` for detailed architectural specs.

**Version**: 1.0.0 | **Ratified**: 2026-01-22 | **Last Amended**: 2026-01-22
