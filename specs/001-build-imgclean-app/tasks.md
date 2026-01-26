---
description: "Task list for ImgClean implementation"
---

# Tasks: Build ImgClean Application

**Input**: Design documents from `/specs/001-build-imgclean-app/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [x] T001 Create project structure (src folders: models, db, ingestion, enrichment, analysis, execution, cli, utils)
- [x] T002 Initialize Cargo.toml with dependencies (rusqlite, ort, image, rayon, tokio, clap, ratatui)
- [x] T003 [P] Configure rustfmt and clippy in `rustfmt.toml` and `.clippy.toml`

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [x] T004 Setup DB connection and schema migration logic in `src/db/mod.rs`
- [x] T005 [P] Create Asset model struct in `src/models/asset.rs`
- [x] T006 [P] Create Signature model struct in `src/models/signature.rs`
- [x] T007 [P] Create CandidateGroup and CandidateMember models in `src/models/candidate.rs`
- [x] T008 Implement shared hashing utilities (SHA256, Sampling Hash) in `src/utils/hashing.rs`

**Checkpoint**: Foundation ready - user story implementation can now begin

---

## Phase 3: User Story 1 - Core Ingestion & Duplicate Detection (Priority: P1) 🎯 MVP

**Goal**: Scan directory, ingest assets, compute pHash, find duplicates (Read-Only)

**Independent Test**: Run `imgclean --dry-run <path>` on a folder with duplicates and verify output lists groups without deleting files.

### Implementation for User Story 1

- [x] T009 [US1] Implement IngestionPipeline struct and state management in `src/ingestion/mod.rs`
- [x] T010 [US1] Implement recursive directory walker using `walkdir` in `src/ingestion/walker.rs`
- [x] T011 [US1] Implement Change Detection logic (mtime + size + sampling hash) in `src/ingestion/change_detector.rs`
- [x] T012 [US1] Define `SignatureProcessor` and `SimilarityScorer` traits in `src/enrichment/traits.rs`
- [x] T013 [P] [US1] Implement `PerceptualHashProcessor` (pHash) in `src/enrichment/phash.rs`
- [x] T014 [P] [US1] Implement `PerceptualHashScorer` (Hamming distance) in `src/enrichment/phash.rs`
- [x] T015 [US1] Implement `EnrichmentPipeline` to drive processors in `src/enrichment/pipeline.rs`
- [x] T016 [US1] Implement `AnalysisPipeline` (Orchestrator) to find candidates in `src/analysis/mod.rs`
- [x] T017 [US1] Implement "Intersection" orchestration strategy in `src/analysis/strategy.rs`
- [x] T018 [US1] Implement basic CLI structure and `dry-run` handler in `src/cli/mod.rs`

**Checkpoint**: User Story 1 functional - basic duplicate detection works

---

## Phase 4: User Story 2 - Safe Execution & Deletion (Priority: P2)

**Goal**: Execute deletion plan with backups and safety checks

**Independent Test**: Run `imgclean --execute` on duplicates, verify non-keepers are moved to backup and removed from source.

### Implementation for User Story 2

- [x] T019 [P] [US2] Create `ActionPlan` struct and JSON serialization in `src/models/action_plan.rs`
- [x] T020 [US2] Implement Keeper Selection logic (Resolution > Size > Sharpness) in `src/analysis/keeper.rs`
- [x] T021 [US2] Implement Backup logic (copy to backup dir) in `src/execution/backup.rs`
- [x] T022 [US2] Implement Deletion logic with CRITICAL Hash Verification in `src/execution/delete.rs`
- [x] T023 [US2] Implement `ExecutionPipeline` to coordinate backup/delete in `src/execution/mod.rs`
- [x] T024 [US2] Add `--execute` flag handling and user confirmation prompt in `src/cli/handlers.rs`

**Checkpoint**: User Story 2 functional - safe deletion enabled

---

## Phase 5: User Story 3 - ML-Based Semantic Matching (Priority: P3)

**Goal**: Add "Intelligence" via ONNX Runtime for semantic duplicate finding

**Independent Test**: Run `imgclean --ml-model mobilenet` on semantic duplicates (crops/edits) and verify detection.

### Implementation for User Story 3

- [x] T025 [US3] Add `ort` dependency and implement Model Manager (download logic) in `src/utils/model_manager.rs`
- [x] T026 [P] [US3] Implement `MobileNetProcessor` (ONNX inference) in `src/enrichment/mobilenet.rs`
- [x] T027 [P] [US3] Implement `MLEmbeddingScorer` (Cosine similarity) in `src/enrichment/embedding.rs`
- [x] T028 [US3] Update `EnrichmentPipeline` to support multiple active processors in `src/enrichment/pipeline.rs`
- [x] T029 [US3] Add `--ml-model` flag support in `src/cli/args.rs`

**Checkpoint**: User Story 3 functional - AI detection enabled

---

## Phase 6: User Story 4 - Small File Cleanup & Configuration (Priority: P4)

**Goal**: Configurability and junk cleanup

**Independent Test**: Set config threshold for small files, verify small files are flagged for deletion.

### Implementation for User Story 4

- [x] T030 [P] [US4] Create Config struct and TOML parsing logic in `src/utils/config.rs`
- [x] T031 [US4] Implement Small File detection filter in `src/ingestion/filters.rs`
- [x] T032 [US4] Add `--init-config` command handler in `src/cli/handlers.rs`
- [x] T033 [US4] specific setup: Integrate config loading into CLI startup in `src/main.rs`

**Checkpoint**: User Story 4 functional - fully configurable

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [x] T034 Add progress bars using `indicatif` in `src/cli/progress.rs`
- [x] T035 Add structured logging using `tracing` in `src/utils/logger.rs`
- [x] T036 Create README.md with usage instructions
- [x] T037 Run integration tests on a large dataset (performance verification)

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: Start immediately
- **Foundational (Phase 2)**: Blocked by Phase 1. Blocks ALL User Stories.
- **User Stories (Phase 3-6)**: 
  - US1 (Phase 3) is the MVP.
  - US2 (Phase 4) depends on US1 (needs detection to have something to delete).
  - US3 (Phase 5) depends on US1 enrichment structure (traits).
  - US4 (Phase 6) is largely independent but integrates into the pipeline.

### Parallel Opportunities

- **Models**: T005, T006, T007 can be built in parallel.
- **Enrichment**: T013 (pHash Proc) and T014 (pHash Scorer) are parallelizable.
- **ML**: T026 (MobileNet Proc) and T027 (Embedding Scorer) are parallelizable.
- **US3/US4**: Once Phase 3 is done, US3 (ML) and US4 (Config) could conceptually be built in parallel by different devs.

## Implementation Strategy

### MVP First (User Story 1)

1. Complete Phase 1 & 2.
2. Complete Phase 3 (Ingestion + pHash).
3. **STOP and VALIDATE**: Verify `imgclean --dry-run` finds duplicates reliably.

### Incremental Delivery

1. **v0.1**: Dry-run only (US1) - Safe to release as "Scanner".
2. **v0.2**: Execution enabled (US2) - Complete "Cleaner".
3. **v0.3**: AI enabled (US3) - "Intelligent Cleaner".
4. **v1.0**: Config & Polish (US4 + Phase 7) - Final Release.
