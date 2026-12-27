# ferrowse

A small web renderer written in Rust, released under the MIT License.

**Status: stage 2.** `ferrowse <file.html>` parses a local HTML file,
applies its `<style>` rules, lays it out and writes a PNG. There is no window
yet, and text is drawn as placeholder bars until fonts arrive (stage 3).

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
cargo run -p shell -- examples/hello.html                 # writes hello.png
cargo run -p shell -- examples/hello.html --out page.png --width 1024
cargo run -p shell -- examples/hello.html --window        # show it in a window (Esc closes)
cargo run -p shell -- examples/hello.html --font path/to/font.ttf
cargo run -p shell -- examples/hello.html --tree          # print the DOM instead
```

## Layout

```
crates/dom     DOM tree
crates/css     CSS parser, selectors, cascade (px lengths, a few properties)
crates/layout  block layout, margins, padding, word-wrapped text lines
crates/text    fonts (fontdue): loading, measuring, glyph rasterizing
crates/paint   pixel canvas, box painting, PNG encoder
crates/window  desktop window (minifb)
crates/shell   command-line entry point
examples/      sample pages
```

### Limits of stage 2

- Without a system font, text is drawn as bars the width of the estimated text.
- Lengths are px only. Margins apply to all four sides, and vertical margins do not collapse.
- No floats, positioning, inline boxes beyond text runs, or images.
- Pages taller than 16,384 px are cut at that height.
- No JavaScript, no networking, no sandbox. Do not open untrusted pages yet.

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
| 2 | CSS parsing, block layout, PNG output with golden tests | done |
| 3 | Fonts and text; desktop window on Linux, macOS, Windows | in review |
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

### Limits of stage 2

- Without a system font, text is drawn as bars the width of the estimated text.
- Lengths are px only. Margins apply to all four sides, and vertical margins do not collapse.
- No floats, positioning, inline boxes beyond text runs, or images.
- Pages taller than 16,384 px are cut at that height.
- No JavaScript, no networking, no sandbox. Do not open untrusted pages yet.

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
