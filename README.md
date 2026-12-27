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
crates/engine  parse, style, lay out and paint one page (shared)
crates/android Android NativeActivity app (Android builds only)
crates/shell   command-line entry point
examples/      sample pages
```

### Limits of stage 2

- Without a system font, text is drawn as bars the width of the estimated text.
- Lengths are px only. Margins apply to all four sides, and vertical margins do not collapse.
- Layout is block flow, basic flex (row and column, grow, shrink, gap, justify-content, align-items) and inline text runs with per-span colour and size. Inline boxes get no own padding, margin or background, and lines are top-aligned (no baseline). Floats only as one top row (text does not wrap beside them), no flex-basis or wrapping, no positioning or grid. Images: PNG and JPEG only, block-level, no alt text, loaded from the page's URL or folder.
- Pages taller than 16,384 px are cut at that height.
- No JavaScript, no sandbox. Do not open untrusted pages yet. Pages are fetched with certificate checks always on; the shell takes an https URL in place of a file.

## Address bar

The desktop window has an address bar. Press Ctrl+L (Cmd+L on macOS), type a URL, and press Enter. Text without a scheme is loaded as https. Escape cancels the edit. Alt+Left and Alt+Right go back and forward through the pages you loaded in this window.
The key handling was not checked on a real display, so treat it as unverified until someone tries it.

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
| 4 | Android app (NativeActivity) that draws the page; emulator check in CI | in review |
| 4b | Basic flex layout, inline text runs, a top row of floats | in review |
| 5 | Networking: fetch http and https pages (shell only; URL bar and Android fetch next); JavaScript and the sandbox later | in review |

Speed and memory targets are set only after the Chromium baseline run.

### Android (stage 4)

The app is in `android/` and `crates/android`. It draws the example page once when
its window is created. It first fetches https://example.com/ and draws the bundled page if that fails. See [android/README.md](android/README.md) for the build steps.
CI builds the APK and runs it on an emulator, then checks the log for `drew`.


## Build and test

```
cargo build --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

## Maintainer

@Mr-OpenR. See [CONTRIBUTING.md](CONTRIBUTING.md) for how to send changes.

## License

MIT. See [LICENSE](LICENSE) and [NOTICE](NOTICE) for reused third-party code.
Every third-party crate and its license is listed in [DEPENDENCIES.md](DEPENDENCIES.md).
