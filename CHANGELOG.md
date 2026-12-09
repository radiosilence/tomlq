# Changelog

## Unreleased

### Added

- **Numeric path segments index arrays.** `tq -f Cargo.toml bin.0.name` reads the first `[[bin]]` table.

### Changed

- **JSON output is always built in.** The `json` feature is gone; `-o json` and `-p` are part of every build.
- **JSON input is parsed as JSON.** `-i json` no longer falls back to reading the input as TOML when it is not valid JSON; it reports the JSON error.
- **Tables print as TOML documents.** `tq -f Cargo.toml dependencies` prints the table as it would appear in a file, its plain values first and each nested table as a `[section]`, instead of as one inline table. An empty table still prints `{}`.

### Removed

- **`load_toml_from_file`, the `color` feature and the cargo-binstall metadata.** The library is `extract_pattern` and its `PatternNotFound` error; read files with `toml::from_str`.

### Fixed

- **JSON output writes datetimes and non-finite floats as strings.** A TOML datetime came out as toml's internal `{"$__toml_private_datetime": …}` wrapper, and `nan` and `inf` as `null`.
- **`-r` prints the string itself.** It printed the quoted TOML form with the outer quotes trimmed, so escapes such as `\"` and `\n` came out literally.
- **A file that cannot be read is named in the error.**

### Internal

- **mise tasks and a new CI/CD.** `mise run check` runs what CI does bar the advisory audit; CI ends in a single `Checks` status, and a version bump merged to main publishes static Linux and macOS binaries to a GitHub release, which `mise use github:radiosilence/tomlq` installs. Releases are opened with `mise run release`. Every dependency is on its latest major, on edition 2024.
