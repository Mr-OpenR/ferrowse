# Contributing

Maintainer: @Mr-OpenR. Pull requests are reviewed by the maintainer.

1. Keep changes small. Each pull request should do one thing.
2. Run the checks before you push:
   ```
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```
3. Do not copy code from Chromium or any other project unless its license
   allows it and you add its notice to [NOTICE](NOTICE). Read the upstream
   license on the project's own site first.
4. Do not use "Chrome" or "Chromium" in names of crates, binaries or files.
5. New non-trivial logic needs a test.
