# Dependency licenses

Every third-party crate in the build, as of stage 1. Generated from `cargo metadata --locked`.
Re-check this table whenever `Cargo.lock` changes.

Rule: our own code is MIT. Dependencies must be MIT, or Apache-2.0, BSD, Zlib or ISC only
when no MIT option exists (Zlib and ISC allowed by decision, stage 3). No GPL or other
copyleft dependencies.

Where a crate is dual-licensed "MIT OR Apache-2.0", ferrowse uses it under the MIT terms.

| Crate | Version | License | Why it is here |
|---|---|---|---|
| allocator-api2 | 0.2.22 | MIT OR Apache-2.0 | via fontdue |
| bitflags | 1.3.2 | MIT/Apache-2.0 | flags type, via html5ever |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | flags type, via html5ever |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 | via minifb |
| cc | 1.16.0 | MIT OR Apache-2.0 | via minifb |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | conditional compilation helper |
| console_error_panic_hook | 0.1.7 | Apache-2.0/MIT | via minifb |
| core_maths | 0.1.1 | MIT | via fontdue |
| dlib | 0.5.3 | MIT | via minifb |
| downcast-rs | 1.2.1 | MIT/Apache-2.0 | via minifb |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | via fontdue |
| errno | 0.3.15 | MIT OR Apache-2.0 | via minifb |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | random numbers, via tendril |
| find-msvc-tools | 0.1.18 | MIT OR Apache-2.0 | via minifb |
| foldhash | 0.1.5 | Zlib | via fontdue |
| fontdue | 0.9.5 | MIT OR Apache-2.0 OR Zlib | font rasterizer (stage 3), MIT option used |
| futures | 0.3.34 | MIT OR Apache-2.0 | via minifb |
| futures-channel | 0.3.34 | MIT OR Apache-2.0 | via minifb |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | via minifb |
| futures-executor | 0.3.34 | MIT OR Apache-2.0 | via minifb |
| futures-io | 0.3.34 | MIT OR Apache-2.0 | via minifb |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 | via minifb |
| futures-sink | 0.3.34 | MIT OR Apache-2.0 | via minifb |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | via minifb |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | via minifb |
| getrandom | 0.4.4 | MIT OR Apache-2.0 | via minifb |
| hashbrown | 0.15.5 | MIT OR Apache-2.0 | via fontdue |
| html5ever | 0.40.1 | MIT OR Apache-2.0 | HTML5 parser (stage 1) |
| itoa | 1.0.19 | MIT OR Apache-2.0 | via minifb |
| jni-sys | 0.3.1 | MIT OR Apache-2.0 | JNI types, via ndk-sys (Android builds only) |
| jni-sys | 0.4.1 | MIT OR Apache-2.0 | JNI types, via ndk-sys (Android builds only) |
| jni-sys-macros | 0.4.1 | MIT OR Apache-2.0 | via ndk-sys |
| js-sys | 0.3.108 | MIT OR Apache-2.0 | via minifb |
| lazy_static | 1.5.1 | MIT OR Apache-2.0 | via minifb |
| libc | 0.2.192 | MIT OR Apache-2.0 | system calls, via parking_lot |
| libloading | 0.8.9 | ISC | via minifb |
| libm | 0.2.16 | MIT | via fontdue |
| libredox | 0.1.25 | MIT | via minifb |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | via minifb |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | parking_lot dependency |
| log | 0.4.35 | MIT OR Apache-2.0 | logging facade used by html5ever |
| markup5ever | 0.40.0 | MIT OR Apache-2.0 | html5ever dependency |
| markup5ever_rcdom | 0.40.1+unofficial | MIT OR Apache-2.0 | parser tree sink, converted into our DOM |
| memchr | 2.8.4 | Unlicense OR MIT | byte search, via html5ever |
| minifb | 0.29.1 | MIT OR Apache-2.0 | desktop window (stage 3), MIT option used |
| ndk-sys | 0.6.0+11769913 | MIT OR Apache-2.0 | Android NDK bindings (crates/android, Android builds only) |
| new_debug_unreachable | 1.0.6 | MIT | tendril dependency |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | via minifb |
| orbclient | 0.4.6 | MIT | via minifb |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | locks, via string_cache |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | parking_lot dependency |
| phf | 0.14.0 | MIT | html5ever dependency |
| phf_codegen | 0.14.0 | MIT | build-time codegen for phf |
| phf_generator | 0.14.0 | MIT | phf dependency |
| phf_shared | 0.14.0 | MIT | phf dependency |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | via minifb |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | via minifb |
| plain | 0.2.3 | MIT/Apache-2.0 | via minifb |
| precomputed-hash | 0.1.1 | MIT | string_cache dependency |
| proc-macro2 | 1.0.112 | MIT OR Apache-2.0 | build-time, proc macros |
| quick-xml | 0.41.0 | MIT | via minifb |
| quote | 1.0.47 | MIT OR Apache-2.0 | build-time, proc macros |
| r-efi | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | via minifb |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib | via minifb |
| redox_syscall | 0.5.18 | MIT | parking_lot_core dependency |
| redox_syscall | 0.9.5 | MIT | parking_lot_core dependency |
| rustix | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | via minifb |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | via minifb |
| scoped-tls | 1.0.1 | MIT/Apache-2.0 | via minifb |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | parking_lot dependency |
| sdl2 | 0.38.1 | MIT | via minifb |
| sdl2-sys | 0.38.1 | MIT AND Zlib | via minifb |
| serde | 1.0.230 | MIT OR Apache-2.0 | serialization, via html5ever |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | serde dependency |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | build-time derive for serde |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | via minifb |
| shlex | 2.0.1 | MIT OR Apache-2.0 | via minifb |
| siphasher | 1.0.6 | MIT OR Apache-2.0 | hashing, via phf |
| slab | 0.4.12 | MIT | via minifb |
| smallvec | 1.16.7 | MIT OR Apache-2.0 | small vectors, via html5ever |
| string_cache | 0.11.0 | MIT OR Apache-2.0 | html5ever dependency |
| string_cache_codegen | 0.11.2 | MIT OR Apache-2.0 | build-time codegen for string_cache |
| syn | 2.0.119 | MIT OR Apache-2.0 | build-time, proc macros |
| syn | 3.0.10 | MIT OR Apache-2.0 | build-time, proc macros |
| tempfile | 3.27.0 | MIT OR Apache-2.0 | via minifb |
| tendril | 0.5.1 | MIT OR Apache-2.0 | html5ever dependency |
| tokio | 1.55.0 | MIT | via minifb |
| ttf-parser | 0.25.1 | MIT OR Apache-2.0 | via fontdue |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | build-time, identifier tables |
| version-compare | 0.1.1 | MIT | via minifb |
| wasm-bindgen | 0.2.131 | MIT OR Apache-2.0 | via minifb |
| wasm-bindgen-futures | 0.4.81 | MIT OR Apache-2.0 | via minifb |
| wasm-bindgen-macro | 0.2.131 | MIT OR Apache-2.0 | via minifb |
| wasm-bindgen-macro-support | 0.2.131 | MIT OR Apache-2.0 | via minifb |
| wasm-bindgen-shared | 0.2.131 | MIT OR Apache-2.0 | via minifb |
| wayland-backend | 0.3.17 | MIT | via minifb |
| wayland-client | 0.31.15 | MIT | via minifb |
| wayland-cursor | 0.31.14 | MIT | via minifb |
| wayland-protocols | 0.32.13 | MIT | via minifb |
| wayland-scanner | 0.31.11 | MIT | via minifb |
| wayland-sys | 0.31.11 | MIT | via minifb |
| web-sys | 0.3.108 | MIT OR Apache-2.0 | via minifb |
| web-time | 1.1.0 | MIT OR Apache-2.0 | via minifb |
| web_atoms | 0.3.0 | MIT OR Apache-2.0 | html5ever dependency |
| winapi | 0.3.9 | MIT/Apache-2.0 | via minifb |
| winapi-i686-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 | via minifb |
| winapi-x86_64-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 | via minifb |
| windows-link | 0.101.0 | MIT OR Apache-2.0 | Windows system link, via parking_lot_core |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | Windows system link, via parking_lot_core |
| windows-sys | 0.101.0 | MIT OR Apache-2.0 | via minifb |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | via minifb |
| x11-dl | 2.21.0 | MIT | via minifb |
| xcursor | 0.3.12 | MIT | via minifb |
| xml5ever | 0.40.0 | MIT OR Apache-2.0 | html5ever dependency |
| zmij | 1.0.23 | MIT | via minifb |
| core-foundation | 0.10.1 | MIT OR Apache-2.0 | macOS certificate store, via rustls-native-certs |
| core-foundation-sys | 0.8.7 | MIT OR Apache-2.0 | macOS certificate store, via rustls-native-certs |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | random bytes for TLS, via ring |
| openssl-probe | 0.2.2 | MIT OR Apache-2.0 | finds the Linux CA bundle, via rustls-native-certs |
| ring | 0.17.14 | Apache-2.0 AND ISC | TLS crypto (Apache-2.0 AND ISC; no MIT option), via rustls |
| rustls | 0.23.49 | Apache-2.0 OR ISC OR MIT | TLS, certificates always checked (MIT option used) |
| rustls-native-certs | 0.8.5 | Apache-2.0 OR ISC OR MIT | system root certificates on desktop |
| rustls-pki-types | 1.16.0 | MIT OR Apache-2.0 | certificate types, via rustls |
| rustls-webpki | 0.103.17 | ISC | certificate checks (ISC; no MIT option), via rustls |
| schannel | 0.1.31 | MIT | Windows certificate store, via rustls-native-certs |
| security-framework | 3.7.0 | MIT OR Apache-2.0 | macOS certificate store, via rustls-native-certs |
| security-framework-sys | 2.17.0 | MIT OR Apache-2.0 | macOS certificate store, via rustls-native-certs |
| subtle | 2.6.1 | BSD-3-Clause | constant-time compares in crypto (BSD-3; no MIT option), via ring |
| untrusted | 0.9.0 | ISC | input checks in certificate code (ISC; no MIT option), via ring |
| wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | build target support, via getrandom |
| windows-sys | 0.52.0 | MIT OR Apache-2.0 | Windows API bindings, via schannel |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | Windows import libraries, via windows-sys |
| zeroize | 1.9.2 | Apache-2.0 OR MIT | clears key material, via rustls |
| windows_aarch64_gnullvm, windows_aarch64_msvc, windows_i686_gnu, windows_i686_gnullvm, windows_i686_msvc, windows_x86_64_gnu, windows_x86_64_gnullvm, windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | Windows import libraries, via windows-targets |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | checksum for PNG decoding, via png |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | checksum for PNG decoding, via png |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | deflate for PNG decoding, via png |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | zlib streams for PNG decoding, via png |
| jpeg-decoder | 0.3.2 | MIT OR Apache-2.0 | JPEG decoding (parallel feature off) |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | deflate, via flate2 (MIT option used) |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | deflate, via zlib-rs or flate2 (MIT option used) |
| png | 0.17.16 | MIT OR Apache-2.0 | PNG decoding (MIT option used) |
| simd-adler32 | 0.3.10 | MIT | checksum, via flate2 |
| zlib-rs | 0.6.10 | Zlib | deflate, via flate2 (Zlib only; allowed by decision) |

## Build and CI tools (not linked into ferrowse)

- **cargo-ndk** 4.1.2, Apache-2.0 OR MIT: builds the Android library in CI.
- **Gradle 8.7 and AGP 8.5.2**, Apache-2.0: build the APK in CI and locally.
- **gradle/actions/setup-gradle**, MIT, and **actions/setup-java**, MIT: CI setup actions.
- **reactivecircus/android-emulator-runner**, MIT: runs the APK on an emulator in CI.

## Chosen and why

- **html5ever** over writing our own HTML5 parser. The HTML spec's parsing rules are large
  and error recovery is hard to get right. html5ever is mature, permissively licensed
  (MIT OR Apache-2.0) and used by Servo. Our own code covers the DOM, the shell and the
  tree conversion.
- **Our own code** stays our own. The DOM crate and the shell are written from scratch.

## Stage 3: fonts and window

- **fontdue** 0.9 (font rasterizing, the `text` crate). Its license is MIT OR Apache-2.0 OR
  Zlib; we use it under MIT. Its tree pulls in `foldhash`, which is Zlib-only.
- **minifb** 0.29 (desktop window, the `window` crate). MIT OR Apache-2.0. Its tree pulls in
  `orbclient` and `sdl2-sys` (MIT AND Zlib), `libloading` (ISC), and the Wayland and X11
  binding crates, all MIT or Apache-2.0.
- **No font is bundled.** Common bundled fonts we looked at are under the SIL Open Font
  License (for example Hack, which also carries Bitstream Vera terms). OFL is not in our
  allowed list, so the shell loads a system font (see `SYSTEM_FONTS` in `crates/text`) or a
  file given with `--font`. If no font is found, text is drawn as bars.

### Accepted by decision: Zlib and ISC

The project chose to allow these permissive licenses. None are copyleft:

| Crate | License | Pulled in by |
|---|---|---|
| foldhash 0.1.5 | Zlib | fontdue (via hashbrown) |
| sdl2-sys 0.38.1 | MIT AND Zlib | minifb (via orbclient) |
| libloading 0.8.9 | ISC | minifb (via dlib) |

## Stage 5: networking

The `net` crate uses rustls with the ring provider, with certificates always checked.
Roots come from the operating system store (rustls-native-certs) on desktop. On Android,
the system CA files in /system/etc/security/cacerts are read directly. webpki-roots was
not used because its code is MPL-2.0, which is not on the allowed list.

Every crate in the TLS tree was checked: each has an MIT option except ring
(Apache-2.0 AND ISC), rustls-webpki (ISC), subtle (BSD-3-Clause) and untrusted (ISC).
Those four have no MIT option, so the rule allows them.

## Stage 6: images

Image decoding uses the png crate (MIT OR Apache-2.0, MIT option) and jpeg-decoder
(MIT OR Apache-2.0, MIT option), with the parallel feature off. Their deflate
dependencies are MIT OR Apache-2.0 or MIT OR Zlib, except zlib-rs, which is Zlib-only.
Zlib is allowed by the stage 3 decision. Decoded images are capped at 25 million pixels.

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
