# Android project

Gradle project for the APK. The Kotlin code is a thin shell: all engine logic is in Rust
([`crates/wolf-android`](../crates/wolf-android), built into `libwolf_android.so`).

## Layout

| Path | What |
|---|---|
| `app/src/main/kotlin/.../launcher/MainActivity.kt` | Jetpack Compose launcher (game library; currently a single "start engine" screen) |
| `app/src/main/kotlin/.../player/WolfGameActivity.kt` | `GameActivity` subclass that loads `libwolf_android.so`; the Rust `android_main` runs the engine |
| `app/src/main/AndroidManifest.xml` | both activities; **no `INTERNET` permission** (the app never uses the network) |
| `app/build.gradle.kts` | SDK levels, version from `Cargo.toml`, the cargo-ndk task |
| `gradle/libs.versions.toml` | dependency versions |

## Building

Prerequisites and the basic commands are in the root [README.md](../README.md#building).
In short: Android SDK with NDK 30.0.16248370, `cargo` and `cargo-ndk` on `PATH`, JDK 17+, and the
SDK found through `ANDROID_HOME` or `local.properties` (never committed).

```sh
./gradlew assembleDebug                               # arm64-v8a only
./gradlew assembleDebug -Pwolf.abis=arm64-v8a,x86_64  # also x86_64, for the emulator
```

- Gradle runs `cargo ndk` itself for each variant (task `cargoNdkBuild<Variant>`) and packages
  the output as the variant's `jniLibs`; never commit a `jniLibs` folder. Release variants build
  Rust with `--release`.
- `minSdk` 26 (AAudio needs it; the Rust library links against the same API level), `targetSdk`
  36.
- `versionName` is the workspace version from the root `Cargo.toml`; `versionCode` is derived
  from it (formula in [docs/COMMITS_AND_VERSIONING.md](../docs/COMMITS_AND_VERSIONING.md)).
- Check the Rust side alone with `cargo ndk -t arm64-v8a -P 26 build -p wolf-android`.

## Running

- Engine logs: `adb logcat -s wolf:*`.
- On an x86_64 emulator, build the x86_64 library as above: the arm64 library under the
  emulator's ARM translation fails to attach to the JVM.
- Changes to lifecycle, input or audio must be run on a device or emulator, not only built.
