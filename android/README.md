# Android app

A NativeActivity that draws the bundled example page once, using the engine in `crates/engine`.

## Build (needs the Android NDK, Rust targets, cargo-ndk, JDK 17 and Gradle)

```
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-ndk --locked
cargo ndk -t arm64-v8a -t x86_64 -o android/app/src/main/jniLibs build -p ferrowse-android --release
gradle -p android assembleDebug
```

The APK is `android/app/build/outputs/apk/debug/app-debug.apk`. Install it on a device or
an emulator, then open ferrowse. The app logs `drew WIDTHxHEIGHT` under the tag `ferrowse`.

## Notes

- Drag with one finger to scroll the page. It draws when the window is created and on each scroll.
- Text uses `/system/fonts/Roboto-Regular.ttf`, which is on every Android device.
- Build environment for emulator tests: see `.github/workflows/ci.yml`, job `android-emulator`.
