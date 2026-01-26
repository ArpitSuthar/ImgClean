# Data Model: ImgClean

**Feature**: Build ImgClean Application
**Branch**: `001-build-imgclean-app`

## Entities

### Asset
Immutable reference to a file on disk at a specific point in time.

| Field | Type | Description |
|-------|------|-------------|
| `id` | `i64` (PK) | Unique identifier |
| `path` | `String` (Unique) | Absolute path to the file |
| `file_hash` | `String` | SHA-256 of full content |
| `sampling_hash` | `String` | SHA-256 of start/end bytes (change detection) |
| `mtime` | `i64` | Unix timestamp of modification |
| `size_bytes` | `i64` | File size in bytes |
| `width` | `u32` | Image width |
| `height` | `u32` | Image height |
| `format` | `String` | Image format (jpeg, png, etc.) |
| `scan_timestamp` | `i64` | When this asset was last ingested |
| `dirty` | `bool` | True if signatures need recomputing |

### Signature
A computed fingerprint for an asset using a specific algorithm.

| Field | Type | Description |
|-------|------|-------------|
| `id` | `i64` (PK) | Unique identifier |
| `asset_id` | `i64` (FK) | Reference to Asset |
| `algorithm_id` | `String` | "phash_v1", "mobilenet_v3", etc. |
| `algorithm_version` | `String` | "1.0.0" |
| `vector` | `Blob` | Binary hash or float embedding |
| `vector_dimension` | `usize` | 1 (hash) or 1280/512 (embedding) |
| `metadata` | `JSON` | Algorithm-specific metadata |

### CandidateGroup
A set of assets suspected to be duplicates.

| Field | Type | Description |
|-------|------|-------------|
| `id` | `i64` (PK) | Unique identifier |
| `session_id` | `String` | Grouping identifier for the run |
| `created_at` | `i64` | Creation timestamp |

### CandidateMember
Link between a Group and an Asset with scoring.

| Field | Type | Description |
|-------|------|-------------|
| `group_id` | `i64` (FK) | Reference to Group |
| `asset_id` | `i64` (FK) | Reference to Asset |
| `confidence_score` | `f32` | 0.0 to 1.0 normalized score |
| `detection_method` | `String` | "phash+mobilenet" |
| `is_keeper` | `bool` | True if this is the recommended file to keep |

### ActionPlan (Session)
A record of intended operations. Serialized to JSON/File, not primarily DB.

| Field | Type | Description |
|-------|------|-------------|
| `session_id` | `String` | UUID for the session |
| `deletion_targets` | `List<DeletionTarget>` | Files to delete |
| `user_approved` | `bool` | Safety flag |

## Storage Schema

**Database**: SQLite

```sql
CREATE TABLE assets (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    path TEXT UNIQUE NOT NULL,
    file_hash TEXT NOT NULL,
    sampling_hash TEXT,
    mtime INTEGER NOT NULL,
    size_bytes INTEGER NOT NULL,
    width INTEGER,
    height INTEGER,
    format TEXT,
    scan_timestamp INTEGER NOT NULL,
    dirty BOOLEAN DEFAULT true,
    CONSTRAINT valid_dims CHECK (width > 0 AND height > 0)
);

CREATE TABLE signatures (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    asset_id INTEGER NOT NULL,
    algorithm_id TEXT NOT NULL,
    algorithm_version TEXT NOT NULL,
    vector BLOB NOT NULL,
    vector_dimension INTEGER NOT NULL,
    FOREIGN KEY(asset_id) REFERENCES assets(id) ON DELETE CASCADE,
    UNIQUE(asset_id, algorithm_id, algorithm_version)
);

CREATE TABLE candidate_groups (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE TABLE candidate_members (
    group_id INTEGER NOT NULL,
    asset_id INTEGER NOT NULL,
    confidence_score REAL NOT NULL,
    is_keeper BOOLEAN DEFAULT false,
    FOREIGN KEY(group_id) REFERENCES candidate_groups(id) ON DELETE CASCADE,
    FOREIGN KEY(asset_id) REFERENCES assets(id) ON DELETE CASCADE
);
```
