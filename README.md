# File Crawler

A fast and efficient file system crawler written in Rust that analyzes directory structures, identifies duplicate files, locates large files, and generates detailed reports.

## Features

- **Fast Directory Traversal**: Recursively scans directories and collects file information
- **Duplicate File Detection**: Identifies files with identical size and name across the file system
- **Large File Reporting**: Finds files exceeding a configurable size threshold
- **Zero-Sized File Detection**: Lists all empty files in the scanned directory
- **File System Tree Generation**: Creates a hierarchical JSON representation of the directory structure with size information
- **Configurable Filtering**: Customize minimum file sizes and directories to ignore via configuration file

## Output Reports

The tool generates the following JSON reports:

1. **duplicates.json**: Lists duplicate files (same name and size) found in different locations
2. **big_files.json**: Contains files larger than the configured threshold
3. **zero_sized.json**: Lists all files with 0 bytes
4. **file_system.json**: Hierarchical tree structure of the scanned directory with size information, sorted by size in descending order

## Installation

### Prerequisites

- Rust toolchain (install from [rustup.rs](https://rustup.rs/))

### Build from Source

```bash
git clone <repository-url>
cd file_crawler
cargo build --release
```

The compiled binary will be available at `target/release/file_crawler`

## Usage

```bash
file_crawler <directory_path>
```

### Example

```bash
file_crawler /path/to/scan
```

or on Windows:

```bash
file_crawler.exe C:\Users\YourName\Documents
```

### Output

The tool will display:

- Number of duplicate files found
- Number of large files found
- Number of zero-sized files found
- Total execution time and file count

All detailed reports are written to JSON files in the current working directory.

## Configuration

Create or edit `config.json` in the same directory as the executable:

```json
{
  "duplicates": {
    "min_file_size": 0,
    "dir_paths_to_ignore": []
  },
  "large_files": {
    "min_file_size": 20000000
  },
  "file_system": {
    "min_file_size": 20000000
  }
}
```

### Configuration Options

- **duplicates.min_file_size**: Minimum file size (in bytes) to consider for duplicate detection (default: 0)
- **duplicates.dir_paths_to_ignore**: Array of directory path patterns to exclude from duplicate detection
- **large_files.min_file_size**: Minimum file size (in bytes) to be considered a "large file" (default: 20MB)
- **file_system.min_file_size**: Minimum file size (in bytes) to include in the file system tree output (default: 20MB). Note: Files below this threshold are still counted in folder sizes but not individually listed in the tree

### Example Configuration

```json
{
  "duplicates": {
    "min_file_size": 1024,
    "dir_paths_to_ignore": ["node_modules", ".git", "target"]
  },
  "large_files": {
    "min_file_size": 50000000
  },
  "file_system": {
    "min_file_size": 10000000
  }
}
```

This configuration will:

- Only detect duplicates for files larger than 1KB
- Ignore duplicates in `node_modules`, `.git`, and `target` directories
- Report files larger than 50MB as large files
- Only include files larger than 10MB in the file system tree (smaller files still count toward folder totals)

## Technical Details

### Dependencies

- **walkdir**: Efficient recursive directory traversal
- **serde**: Serialization/deserialization framework
- **serde_json**: JSON support for reports

### Architecture

The project is organized into the following modules:

- **crawler** (src/crawler.rs): Core file system traversal logic
- **reporters** (src/reporters.rs): Report generation for duplicates, large files, and zero-sized files
- **tree** (src/tree.rs): File system tree structure generation
- **config** (src/config.rs): Configuration file handling
- **json** (src/json.rs): JSON serialization utilities

## Performance

The crawler is optimized for performance:

- Single-pass directory traversal using WalkDir
- Efficient duplicate detection using BTreeMap with size-prefixed keys
- Execution time reported after completion

## License

See LICENSE file for details.

## Contributing

Contributions are welcome! Please feel free to submit issues or pull requests.
