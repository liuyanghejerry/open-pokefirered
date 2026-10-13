# Native mobile hosts

The native Android, HarmonyOS and iOS hosts use dotzuki **v0.10.0** touch controls
(commit `c68c501ed8100b660ca40ce0ececa648897a36dc`). The Rust workspace and lockfile
pin the same release. All hosts call the existing `firered-mobile` C ABI and draw
its 240×160 RGBA framebuffer with its aspect ratio preserved.

## Controls and upstream source

`controls/` copies `workspace/crates/dotzuki-mobile/controls` from that release,
with its MIT/Apache licenses. The shared C++ controller and UIKit package are
unmodified. Android's `GamepadView.kt` and Harmony's control rendering/settings
come from the release's `dotzuki-cli/templates` hosts. The Android adaptation
changes the package, retains API 23 locale compatibility and adds a host game
picker inside settings, with the overlay invalidated on the next frame after
layout/inset changes; game transport,
rendering and save storage remain FireRed's own implementations.

The gear opens persistent size, opacity, position, mirrored/floating pad and
optional haptic settings. Gameplay pauses while settings or a game picker owns
input. Switching games, losing focus, going into the background, canceling a
pointer or resizing releases held controls. Each frame samples pending presses
as well as held state, so a tap shorter than one frame is preserved. Pointer IDs
retain ownership across multi-touch releases. Android and Harmony put the FireRed/Johto picker inside the gear panel, keeping
the playfield clear. iOS currently uses a host game-picker button.

All touch coordinates use dp/vp/pt and account for system/cutout insets. Both
landscape directions are supported; the controller disables itself below a
320×220 logical safe area. Rendering fills the window without stretching the
game. The native controller does not change the browser host's input path.

## Android and HarmonyOS

From `firered/`, with the SDK environments described in
[mobile-build.md](../docs/mobile-build.md):

```sh
scripts/build-android-app.sh arm64-v8a x86_64
scripts/build-harmony-app.sh
```

Android uses the built-in Kotlin support in AGP 9.4 and a C++17 JNI bridge. Its
C++ runtime is linked statically. Harmony uses a C++17 N-API bridge and ArkUI
Canvas. Haptics are off by default; Harmony declares `ohos.permission.VIBRATE`.

## iOS

On macOS with Xcode, Rust >= 1.88 and the appropriate Rust targets installed:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
open mobile/ios/FireRed.xcodeproj
```

Select the **FireRed** scheme and a device or simulator. For a device, set your
own signing team in Xcode. The project links `../controls` as a local Swift
package and runs `scripts/build-ios-library.sh` to build the Rust static archive
for the selected SDK/architecture before linking. No binary archive is checked
in. iOS 15 is the minimum version; Xcode's requested architectures are built and
combined with `lipo` when a universal simulator archive is needed.
A command-line simulator build can be run from `firered/`:

```sh
xcodebuild -project mobile/ios/FireRed.xcodeproj -scheme FireRed \
  -destination 'generic/platform=iOS Simulator' CODE_SIGNING_ALLOWED=NO build
```

`GameViewController` uses `DTZTouchOverlay.consumeInput()` once per display tick,
pauses for settings and application inactivity, and releases input before
switching games or destroying the Rust handle. Save files live in the app's
Application Support directory. iOS compilation and simulator/device behavior
still require verification on macOS; Linux source checks are not an iOS build.

## Validation

Run the shared upstream controller suite and FireRed mobile ABI test:

```sh
mobile/controls/tests/run.sh
cargo test --locked -p firered-mobile --lib
cargo check --locked --workspace
cargo check --locked -p firered-web --target wasm32-unknown-unknown
```

The shared test suite covers short taps, multi-touch ownership, direction
changes, cancellation, safe areas, compact/mirrored/floating layouts and the
settings target. In ptrace sandboxes, LeakSanitizer cannot run; use
`ASAN_OPTIONS=detect_leaks=0 mobile/controls/tests/run.sh` there. Address and
undefined-behavior sanitizers remain enabled.

After building the Android APK, build and run the native-view instrumentation
and the title/background smoke checks on an explicitly named emulator:

```sh
source ~/.local/share/firered-mobile/android-env.sh
gradle -p mobile/android --no-daemon :app:assembleDebugAndroidTest
python3 scripts/test_android_mobile.py --serial emulator-5554
```

`TouchInstrumentation` adapts the upstream pointer-routing regression to the
FireRed host and checks the actual JNI-held mask, a sub-frame START tap reaching
the game menu, settings pause/resume, preference persistence, game switching and
both landscape orientations. Screenshot assertions also check that controls are
visible after cold launch and background/resume. The Python smoke runner retains screenshots and process logs under
`target/mobile-tests` and checks background/resume. It requires both the app and
test APKs and refuses non-emulator serials.

Further native acceptance on physical devices should cover: movement with A/B,
a brief tap between frames, settings pause/resume, rotation in both directions,
background/focus changes, game switching and persistent settings. Earlier device
results in `docs/mobile-build.md` used the old controls and do not validate this
integration.
