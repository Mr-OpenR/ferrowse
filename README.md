# ferrowse

A small web renderer written in Rust, released under the MIT License.

**Status: stage 1.** `ferrowse <file.html>` parses a local HTML file and prints
its DOM tree on Linux, macOS and Windows. There is no CSS, layout, painting or
window yet, so it does not show a page on screen.

## Goals (in priority order)

1. Faster than Chromium on the same fixture pages.
2. Lower peak memory than Chromium on the same fixture pages.
3. Secure: no memory-safety bugs in parsers, fuzzed, and unsafe code kept to
   reviewed modules.
4. Built-in integration: fonts first, then TLS and image decoding.
5. Stable: golden tests pass and no crashes on the fixture corpus.

Speed and memory targets are set only after a baseline run against headless
Chromium on the same machine. Until then there are no numbers to claim.

## Run

```
cargo run -p shell -- examples/hello.html
```

## Layout

```
crates/dom     DOM tree
crates/shell   command-line entry point: parses a file and prints its tree
examples/      sample pages
```

## Build and test

```
cargo build --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

## Roadmap

Each stage must work on Linux, macOS and Windows before the next starts.

| Stage | What it adds | Status |
|---|---|---|
| 0 | Workspace, DOM tree, CI on Linux | done |
| 1 | Open a local HTML file and print its DOM tree; CI on Linux, macOS, Windows | done |
| 2 | CSS parsing, block and inline layout, PNG output with golden tests | next |
| 3 | Desktop window (Linux, macOS, Windows) showing the laid-out page | planned |
| 4 | Android build and app package | planned, see below |
| 5 | JavaScript, networking and the security sandbox | planned, not scoped |

Speed and memory targets are set only after the Chromium baseline run.

### Android (stage 4)

Needs before work starts:
- Android NDK (r26 or later) and the SDK, with `ANDROID_NDK_HOME` set.
- Rust targets: `aarch64-linux-android`, `armv7-linux-androideabi`,
  `x86_64-linux-android`, installed with rustup.
- `cargo-ndk` to build the shared library.
- A window layer that runs on Android (for example winit with an Android
  activity), and a Gradle project that packages the library as an APK.
- An emulator or device to test. CI can build the APK; running it needs an
  emulator job.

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
Every third-party crate and its license is listed in [DEPENDENCIES.md](DEPENDENCIES.md).
