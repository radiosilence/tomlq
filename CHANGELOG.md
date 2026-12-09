# Changelog

## Unreleased

### Added

- **Numeric path segments index arrays.** `tq -f Cargo.toml bin.0.name` reads the first `[[bin]]` table.

### Changed

- **JSON output is always built in.** The `json` feature is gone; `-o json` and `-p` are part of every build.
- **JSON input is parsed as JSON.** `-i json` no longer falls back to reading the input as TOML when it is not valid JSON; it reports the JSON error.
- **Tables print as TOML documents.** `tq -f Cargo.toml dependencies` prints one `key = value` line per entry instead of a single inline table, and keys keep the document's order.

### Removed

- **`load_toml_from_file`, the `color` feature and the cargo-binstall metadata.** The library is `extract_pattern` and its `PatternNotFound` error; read files with `toml::from_str`.

### Fixed

- **`-r` prints the string itself.** It printed the quoted TOML form with the outer quotes trimmed, so escapes such as `\"` and `\n` came out literally.

### Internal

- **mise tasks and a new CI.** `mise run check` runs what CI runs; CI ends in a single `Checks` status, and a version bump merged to main publishes static Linux and macOS binaries to a GitHub release, which `mise use github:radiosilence/tomlq` installs. Releases are opened with `mise run release`. Every dependency is on its latest major, on edition 2024.
