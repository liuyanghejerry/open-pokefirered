#!/usr/bin/env bash
# Cross-compile the existing Rust application. This does not package an app.
set -euo pipefail
cd "$(dirname "$0")/.."

platform=${1:-}
action=${2:-check}
if [[ $# -gt 2 || ! "$action" =~ ^(check|build)$ ]]; then
    echo "Usage: $0 android|ohos|ios [check|build]" >&2
    exit 2
fi
case "$platform" in
    android)
        target=aarch64-linux-android
        export ANDROID_NDK_HOME=${ANDROID_NDK_HOME:-$HOME/.local/share/firered-mobile/android-ndk-r30}
        if [[ ! -d "$ANDROID_NDK_HOME/toolchains" ]]; then
            echo "Set ANDROID_NDK_HOME to an extracted Android NDK." >&2
            exit 1
        fi
        command=(cargo ndk -t arm64-v8a -p 23 "$action")
        ;;
    ohos)
        target=aarch64-unknown-linux-ohos
        export OHOS_NATIVE_HOME=${OHOS_NATIVE_HOME:-$HOME/.local/share/firered-mobile/ohos/linux/native}
        if [[ ! -x "$OHOS_NATIVE_HOME/llvm/bin/clang" ]]; then
            echo "Set OHOS_NATIVE_HOME to the SDK native directory (containing llvm and sysroot)." >&2
            exit 1
        fi
        export CC_aarch64_unknown_linux_ohos="$PWD/scripts/ohos-clang.sh"
        export CXX_aarch64_unknown_linux_ohos="$PWD/scripts/ohos-clang.sh"
        export AR_aarch64_unknown_linux_ohos="$OHOS_NATIVE_HOME/llvm/bin/llvm-ar"
        export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_OHOS_LINKER="$PWD/scripts/ohos-clang.sh"
        command=(cargo "$action" --target "$target")
        ;;
    ios)
        target=aarch64-apple-ios
        if ! command -v xcrun >/dev/null; then
            echo "iOS application compilation requires Xcode and the iPhoneOS SDK on macOS (xcrun missing)." >&2
            exit 1
        fi
        xcrun --sdk iphoneos --show-sdk-path >/dev/null
        command=(cargo "$action" --target "$target")
        ;;
    *)
        echo "Usage: $0 android|ohos|ios [check|build]" >&2
        exit 2
        ;;
esac
exec "${command[@]}" --locked -p firered-app --target-dir "target/mobile/$target"
