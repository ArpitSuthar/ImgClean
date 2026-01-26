# Feature Specification: Build ImgClean Application

**Feature Branch**: `001-build-imgclean-app`
**Created**: 2026-01-22
**Status**: Draft
**Input**: User description: "Build ImgClean application based on specification"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Core Ingestion & Duplicate Detection (Priority: P1)

As a user, I want to scan a directory of images and identify duplicates using Perceptual Hashing so that I can see what space I can save without deleting anything yet.

**Why this priority**: Establishes the fundamental data pipeline (Ingestion -> Enrichment -> Analysis) and database schema. Delivers the core value proposition (finding duplicates) in a safe, read-only mode.

**Independent Test**: Can be tested by running `imgclean --dry-run /path/to/images` on a folder with known duplicates (e.g., resized versions). The output should list the duplicate groups.

**Acceptance Scenarios**:

1. **Given** a folder with 10 images (2 exact copies, 2 resized copies, 6 unique), **When** running `imgclean --dry-run`, **Then** the output reports 2 duplicate groups and 0 deletions.
2. **Given** a populated SQLite database, **When** re-running the scan, **Then** it only processes modified/new files (incremental scanning).

## Clarifications

### Session 2026-01-22
- Q: Algorithm Scope → A: **Core Only** (pHash + MobileNet + CLIP). Sticking to the core set keeps the initial build focused while delivering primary value.
- Q: Reliability vs. Complexity (Sampling Hash) → A: **Implement Sampling Hash (v1.5)**. Implemented from day one to avoid "mtime trap" and ensure robust change detection.
- Q: Default Similarity Strategy → A: **Intersection (Conservative)**. Prioritizing safety (avoiding false positives) is critical for a deletion tool.

---

### User Story 2 - Safe Execution & Deletion (Priority: P2)

As a user, I want to execute the cleanup plan to delete duplicates, ensuring backups are created, so that I can reclaim disk space safely.

**Why this priority**: Enables the destructive capability of the tool. Must be implemented after detection is proven to ensure safety protocols (backups, hash verification) are correct.

**Independent Test**: Can be tested by running `imgclean --execute` (or interactive approval). Verifying that "deleted" files are gone from source but exist in backup folder.

**Acceptance Scenarios**:

1. **Given** a detected duplicate group, **When** execution is approved, **Then** the non-keeper file is moved to the backup directory and removed from the original location.
2. **Given** a file modification between scan and execution, **When** execution attempts to delete, **Then** it fails with a safety error (hash mismatch).

---

### User Story 3 - ML-Based Semantic Matching (Priority: P3)

As a user, I want to find duplicates based on semantic content (using MobileNet/CLIP) so that I can find similar images that pHash might miss (e.g., different crops or filters).

**Why this priority**: Adds the "Intelligent" part of ImgClean. Relies on the plugin architecture established in P1.

**Independent Test**: Test with two images that look similar but have different pixel structures (e.g., one is a crop of the other). ML model should flag them; pHash might not (depending on threshold).

**Acceptance Scenarios**:

1. **Given** the MobileNet model enabled, **When** scanning, **Then** the system downloads the ONNX model and generates 1280-dim embeddings.
2. **Given** two semantically similar images, **When** analyzed, **Then** they are grouped with a high confidence score from the ML scorer.

---

### User Story 4 - Small File Cleanup & Configuration (Priority: P4)

As a user, I want to delete undersized "junk" images and configure thresholds via a file, so that I can customize the cleanup process.

**Why this priority**: Polish features. Useful utility but secondary to the core duplicate finding mission.

**Independent Test**: Create a config file setting jpeg threshold to 50KB. Run on folder with 10KB images. They should be flagged for deletion.

**Acceptance Scenarios**:

1. **Given** a config file with `jpeg_base = "50KB"`, **When** scanning a folder with a 10KB JPEG, **Then** it is added to the deletion targets.
2. **Given** an interactive CLI session, **When** prompted for deletion, **Then** I can choose to keep or delete specific groups.

### Edge Cases

- **Corrupted Files**: When the scanner encounters a corrupted or unreadable image, it MUST log a warning and skip the file without crashing.
- **Permission Denied**: If the scanner lacks read permissions for a file or directory, it MUST log the error and continue scanning other files.
- **Zero-Byte Files**: Empty files should be handled gracefully (either ignored or hashed as empty string) without causing division-by-zero or logic errors.
- **Symlink Loops**: The scanner MUST detect and avoid following recursive symlinks to prevent infinite loops.
- **Database Locked**: If the SQLite database is locked by another process, the system should gracefully fail with a clear message or wait with a timeout.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST scan directories recursively to identify image files (JPEG, PNG, HEIF, WebP, TIFF, BMP, GIF).
- **FR-002**: System MUST persist file metadata (path, mtime, size, hash, sampling_hash) to a SQLite database to support incremental runs.
- **FR-003**: System MUST compute Perceptual Hash (pHash) signatures for all images.
- **FR-004**: System MUST support pluggable ML models (MobileNetV3, CLIP) for signature generation.
- **FR-005**: System MUST identify candidate duplicate groups based on signature similarity (Hamming distance for hashes, Cosine similarity for embeddings).
- **FR-006**: System MUST create an "Action Plan" (Session) detailing intended deletions before execution.
- **FR-007**: System MUST create backups of all files before deletion (unless explicitly disabled).
- **FR-008**: System MUST verify file content hash immediately before deletion to prevent race conditions.
- **FR-009**: System MUST select a "keeper" image in a duplicate group based on resolution, size, and sharpness (Laplacian variance).
- **FR-010**: System MUST allow configuration via CLI flags and TOML config file.
- **FR-011**: System MUST compute and store a "Sampling Hash" (hashing start/end bytes) during ingestion for robust change detection.
- **FR-012**: System MUST use "Intersection" as the default orchestration strategy (all enabled algorithms must agree) to minimize false positives.

### Key Entities

- **Asset**: Immutable reference to a file (path, hash, sampling_hash, mtime).
- **Signature**: Versioned byte vector (hash or embedding) derived from an Asset.
- **CandidateGroup**: Set of Assets suspected to be duplicates.
- **ActionPlan**: Serializable record of intended operations (session).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Processing speed of >100 images per second for ingestion on standard SSD.
- **SC-002**: Full analysis of 10,000 images completes in under 5 minutes (excluding initial ML model download).
- **SC-003**: 100% of executed deletions have a corresponding backup (in default mode).
- **SC-004**: System successfully identifies >95% of resized/compressed duplicate pairs in the test dataset.
