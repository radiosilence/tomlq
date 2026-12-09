# tq

Reads a value out of a TOML document by its dotted path.

This repository is archived. [yq](https://github.com/mikefarah/yq) reads and writes TOML with the full jq expression language (`yq '.package.version' Cargo.toml`), which covers everything `tq` does and more; prefer it for new work.

## Installing

```sh
mise use -g github:radiosilence/tomlq
```

Release binaries cover Linux (static, musl) and macOS on x86_64 and aarch64. From source: `cargo install --locked --git https://github.com/radiosilence/tomlq`.

## Usage

```sh
tq -f Cargo.toml package.version      # "0.3.0"
tq -r -f Cargo.toml package.version   # 0.3.0
tq -f Cargo.toml dependencies         # the table, as TOML
tq -o json -p -f Cargo.toml features  # as indented JSON
cat config.json | tq -i json server.port
```

The pattern is a dotted path from the root, with a number indexing an array (`bin.0.name`); `.` is the whole document. Without `-f`, `tq` reads standard input. `-r` prints a string without its quotes and escapes, which is what a shell variable wants. A missing key exits non-zero.

Building with `--features syntax-highlighting` colours the output through bat; it is off by default because it adds several megabytes of syntax definitions to the binary.

### In GitHub Actions

```yaml
jobs:
  version:
    runs-on: ubuntu-latest
    outputs:
      version: ${{ steps.version.outputs.version }}
    steps:
      - uses: actions/checkout@v7
      - uses: jdx/mise-action@v5
        with:
          mise_toml: |
            [tools]
            "github:radiosilence/tomlq" = "latest"
      - id: version
        run: echo "version=$(tq -r -f Cargo.toml package.version)" >> "$GITHUB_OUTPUT"
```

## Development

```sh
mise run check   # fmt --check, clippy -D warnings, tests
mise run fmt
```

## License

[MIT](./LICENSE)
