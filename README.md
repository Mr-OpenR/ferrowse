# ferrowse

A small web renderer written in Rust, released under the MIT License.

**Status: slice 0.** The workspace builds and has one passing test. There is no
HTML parser, CSS, layout or painting yet.

## Goals (in priority order)

1. Faster than Chromium on the same fixture pages.
2. Lower peak memory than Chromium on the same fixture pages.
3. Secure: no memory-safety bugs in parsers, fuzzed, and unsafe code kept to
   reviewed modules.
4. Built-in integration: fonts first, then TLS and image decoding.
5. Stable: golden tests pass and no crashes on the fixture corpus.

Speed and memory targets are set only after a baseline run against headless
Chromium on the same machine. Until then there are no numbers to claim.

## Layout

```
crates/dom     DOM tree
crates/shell   command-line entry point
```

## Build and test

```
cargo build --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

## Roadmap

- Slice 0 (done): workspace, DOM tree, CI.
- Baseline: render a fixture set in headless Chromium and record time and peak memory.
- Slice 1: HTML parsing (html5ever if its license checks out), with fixture tests.
- Slice 2: CSS parsing, block and inline layout, PNG output with golden tests.

## License

MIT. See [LICENSE](LICENSE) and [NOTICE](NOTICE) for reused third-party code.
