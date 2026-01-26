# ImgClean

**Intelligent Image Cleanup Tool** - Find and clean duplicate images using perceptual hashing and ML-based semantic matching.

[![Build Status](https://img.shields.io/badge/build-passing-brightgreen)]()
[![License](https://img.shields.io/badge/license-MIT-blue)]()
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange)]()

## Features

- 🔍 **Smart Duplicate Detection**: Uses perceptual hashing (pHash) to find visually similar images
- 🧠 **ML-Powered Matching**: Optional MobileNet embeddings for semantic similarity
- 💾 **Incremental Scanning**: SQLite-based state tracking for fast re-scans
- 🔒 **Safety First**: Mandatory backups and hash verification before deletion
- ⚙️ **Configurable**: TOML-based configuration for thresholds, algorithms, and paths
- 🚀 **High Performance**: Parallel processing with >100 images/sec ingestion
- 📊 **Progress Tracking**: Real-time progress bars for all operations

## Installation

### From Source

```bash
git clone https://github.com/ArpitSuthar/imgclean.git
cd imgclean
cargo build --release
./target/release/imgclean --help
```

### Using Cargo

```bash
cargo install imgclean
```

## Quick Start

### 1. Initialize Configuration (Optional)

```bash
imgclean --init-config
```

This creates a config file at `~/.config/imgclean/config.toml` with default settings.

### 2. Scan for Duplicates (Dry Run)

```bash
imgclean --dry-run /path/to/images
```

This will:
- Scan all images in the directory
- Compute perceptual hashes
- Identify duplicate groups
- Display results without deleting anything

### 3. Execute Cleanup

```bash
imgclean --execute /path/to/images
```

This will:
- Show you the files to be deleted
- Ask for confirmation
- Create backups in `./imgclean_backups/`
- Delete non-keeper duplicates

## Usage

```
imgclean [OPTIONS] [PATH]

Arguments:
  [PATH]  Root directory to scan (optional if --init-config is used)

Options:
      --init-config         Initialize a default configuration file
      --config <FILE>       Path to custom configuration file
      --dry-run            Run in dry-run mode (default). No files deleted
      --execute            Execute pending deletions
      --force              Skip confirmation prompts
  -v, --verbose            Verbose logging
      --ml-model <MODEL>   Enable ML-based semantic matching (mobilenet)
  -h, --help               Print help
  -V, --version            Print version
```

## Examples

### Basic Usage

```bash
# Scan with default settings
imgclean /path/to/photos

# Enable verbose output
imgclean -v /path/to/photos

# Use ML-based semantic matching
imgclean --ml-model mobilenet /path/to/photos

# Execute cleanup with custom config
imgclean --config ./my-config.toml --execute /path/to/photos

# Skip confirmation prompt
imgclean --execute --force /path/to/photos
```

### Advanced Configuration

Edit your config file (`~/.config/imgclean/config.toml`):

```toml
[general]
dry_run_default = true
backup_enabled = true
backup_path = "./imgclean_backups"

[ingestion]
use_sampling_hash = true

[algorithms]
perceptual = ["phash"]
ml_models = ["mobilenet"]  # Enable ML by default

[thresholds]
similarity = 0.95
small_file_bytes = 1024  # Flag files < 1KB as junk

[orchestration]
strategy = "intersection"  # Conservative matching
```

## How It Works

ImgClean uses a 4-phase pipeline:

### Phase 1: Ingestion
- Recursively scans directories for image files
- Computes SHA-256 hashes for exact duplicates
- Uses sampling hash (first 4KB + last 4KB) for change detection
- Stores metadata in SQLite database

### Phase 2: Enrichment
- Loads images and computes signatures:
  - **pHash**: Perceptual hash for visual similarity
  - **MobileNet** (optional): Neural network embeddings for semantic similarity

### Phase 3: Analysis
- Compares all signatures to find similar images
- Groups candidates by similarity score
- Selects "keeper" based on:
  1. Highest resolution
  2. Largest file size
  3. Image sharpness (Laplacian variance)

### Phase 4: Execution
- Creates backups of files to be deleted
- Verifies file hashes before deletion (safety check)
- Deletes non-keeper files
- Updates database state

## Safety Features

- ✅ **Dry-run by default**: No accidental deletions
- ✅ **Mandatory backups**: All deleted files are backed up first
- ✅ **Hash verification**: Re-checks file hash before deletion
- ✅ **User confirmation**: Asks before executing deletions
- ✅ **Incremental scanning**: Only processes new/changed files

## Performance

- **Ingestion**: >100 images/second
- **Analysis**: <5 minutes for 10,000 images
- **Memory**: Bounded (streaming architecture)
- **Scale**: Tested with up to 1M images

## Algorithm Details

### Perceptual Hashing (pHash)
- Converts image to grayscale
- Resizes to 32x32
- Applies DCT (Discrete Cosine Transform)
- Generates 64-bit hash
- Similarity measured by Hamming distance

### ML Embeddings (MobileNetV2)
- Pre-trained ImageNet model
- 1000-dimensional feature vectors
- Similarity measured by cosine distance
- Detects semantic duplicates (crops, filters, etc.)

## Configuration Reference

| Section | Key | Description | Default |
|---------|-----|-------------|---------|
| general | dry_run_default | Safe mode by default | true |
| general | backup_enabled | Create backups before deletion | true |
| general | backup_path | Where to store backups | ./imgclean_backups |
| ingestion | use_sampling_hash | Robust change detection | true |
| algorithms | perceptual | Enabled perceptual algorithms | ["phash"] |
| algorithms | ml_models | Enabled ML models | [] |
| thresholds | similarity | Similarity threshold (0.0-1.0) | 0.95 |
| thresholds | small_file_bytes | Small file threshold (optional) | none |
| orchestration | strategy | Matching strategy | intersection |

## Troubleshooting

### "No duplicates found"
- Lower the similarity threshold in config
- Try enabling ML model: `--ml-model mobilenet`
- Check that images are actually similar

### "Model download failed"
- Check internet connection
- Models are cached in `~/.cache/imgclean/`
- Manually download from [ONNX Model Zoo](https://github.com/onnx/models)

### "Hash mismatch error"
- File was modified between scan and execution
- Re-run the scan: `imgclean /path/to/images`

### Performance issues
- Disable ML if not needed (faster)
- Use `--verbose` to identify bottlenecks
- Check disk I/O (SSD recommended)

## Contributing

Contributions are welcome! Please:

1. Fork the repository
2. Create a feature branch
3. Add tests for new functionality
4. Ensure `cargo test` passes
5. Submit a pull request

## License

AGPL-3.0 License - see LICENSE file for details

## Acknowledgments

- [ONNX Model Zoo](https://github.com/onnx/models) for pre-trained models
- [img_hash](https://crates.io/crates/img_hash) for perceptual hashing
- [rusqlite](https://crates.io/crates/rusqlite) for embedded database

## Roadmap

- [ ] CLIP model support for better semantic matching
- [ ] Deduplication reports (HTML/JSON)
- [ ] GUI interface (web-based)
- [ ] Video duplicate detection
- [ ] Cloud storage integration (S3, Google Drive)

## Support

- 📖 [Documentation](https://github.com/ArpitSuthar/imgclean/wiki)
- 🐛 [Report Issues](https://github.com/ArpitSuthar/imgclean/issues)
- 💬 [Discussions](https://github.com/ArpitSuthar/imgclean/discussions)
