# Dependency licenses

Every third-party crate in the build, as of stage 1. Generated from `cargo metadata --locked`.
Re-check this table whenever `Cargo.lock` changes.

Rule: our own code is MIT. Dependencies must be MIT, or Apache-2.0 or BSD only when no
MIT option exists. No GPL or other copyleft dependencies.

Where a crate is dual-licensed "MIT OR Apache-2.0", ferrowse uses it under the MIT terms.

| Crate | Version | License | Why it is here |
|---|---|---|---|
| html5ever | 0.40.1 | MIT OR Apache-2.0 | HTML5 parser (stage 1) |
| markup5ever | 0.40.0 | MIT OR Apache-2.0 | html5ever dependency |
| markup5ever_rcdom | 0.40.1+unofficial | MIT OR Apache-2.0 | parser tree sink, converted into our DOM |
| xml5ever | 0.40.0 | MIT OR Apache-2.0 | html5ever dependency |
| web_atoms | 0.3.0 | MIT OR Apache-2.0 | html5ever dependency |
| string_cache | 0.11.0 | MIT OR Apache-2.0 | html5ever dependency |
| string_cache_codegen | 0.11.2 | MIT OR Apache-2.0 | build-time codegen for string_cache |
| tendril | 0.5.1 | MIT OR Apache-2.0 | html5ever dependency |
| phf | 0.14.0 | MIT | html5ever dependency |
| phf_codegen | 0.14.0 | MIT | build-time codegen for phf |
| phf_generator | 0.14.0 | MIT | phf dependency |
| phf_shared | 0.14.0 | MIT | phf dependency |
| precomputed-hash | 0.1.1 | MIT | string_cache dependency |
| new_debug_unreachable | 1.0.6 | MIT | tendril dependency |
| log | 0.4.35 | MIT OR Apache-2.0 | logging facade used by html5ever |
| serde | 1.0.230 | MIT OR Apache-2.0 | serialization, via html5ever |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | serde dependency |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | build-time derive for serde |
| syn | 3.0.10 | MIT OR Apache-2.0 | build-time, proc macros |
| quote | 1.0.47 | MIT OR Apache-2.0 | build-time, proc macros |
| proc-macro2 | 1.0.112 | MIT OR Apache-2.0 | build-time, proc macros |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | build-time, identifier tables |
| libc | 0.2.192 | MIT OR Apache-2.0 | system calls, via parking_lot |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | locks, via string_cache |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | parking_lot dependency |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | parking_lot dependency |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | parking_lot dependency |
| redox_syscall | 0.5.18 | MIT | parking_lot_core dependency |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | Windows system link, via parking_lot_core |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | conditional compilation helper |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | flags type, via html5ever |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | random numbers, via tendril |
| memchr | 2.8.4 | Unlicense OR MIT | byte search, via html5ever |
| siphasher | 1.0.6 | MIT OR Apache-2.0 | hashing, via phf |
| smallvec | 1.16.7 | MIT OR Apache-2.0 | small vectors, via html5ever |

## Chosen and why

- **html5ever** over writing our own HTML5 parser. The HTML spec's parsing rules are large
  and error recovery is hard to get right. html5ever is mature, permissively licensed
  (MIT OR Apache-2.0) and used by Servo. Our own code covers the DOM, the shell and the
  tree conversion.
- **Our own code** stays our own. The DOM crate and the shell are written from scratch.

## Stage 2: no new dependencies

- **CSS parser:** our own, in `crates/css`. The usual choice, `cssparser`, is MPL-2.0
  (file-level copyleft), which our rule excludes.
- **PNG encoder:** our own, in `crates/paint`. The `png` crate would pull in a deflate
  implementation. Our encoder writes stored (uncompressed) deflate blocks, which is
  valid PNG and about 100 lines. Compression can be added later with a permissive crate.

## Candidates for later stages (not yet added, research before adding)

- **Fonts:** a pure-Rust font parser with an MIT option (for example `ttf-parser`, which
  I recall as MIT OR Apache-2.0; check before adding).
- **TLS:** a pure-Rust TLS stack with an MIT option (for example `rustls` with a
  permissive crypto provider; check the crypto provider's license first, since some
  crypto crates are ISC or BSD-style and need a check).
- **Image decoding:** the `image` crate's codecs are mostly MIT OR Apache-2.0; check
  each codec before enabling it.

Each candidate gets a row in the table above before it goes into `Cargo.toml`.
