# Quickstart: ImgClean

## Installation

```bash
# Build from source
cargo install --path .
```

## Basic Usage

### 1. Scan for Duplicates (Safe Mode)

Scan a directory to see what duplicates exist without deleting anything:

```bash
imgclean --dry-run ~/Pictures/Vacation
```

This will:
1. Scan the directory.
2. Compute hashes.
3. Print duplicate groups found.
4. Show how much space can be saved.

### 2. Configure Settings

Generate a default configuration file:

```bash
imgclean --init-config
```

Edit `imgclean.toml` to enable specific algorithms or change thresholds.

### 3. Clean Duplicates

**Warning**: This deletes files. Backups are enabled by default.

```bash
imgclean --execute ~/Pictures/Vacation
```

You will be prompted to confirm the deletion plan.

### 4. Advanced: ML-Based Matching

To find semantically similar images (e.g., crops, edits) using AI:

```bash
imgclean --ml-model mobilenet ~/Pictures/Vacation
```

*Note: The first run will download the model file (~20MB).*
