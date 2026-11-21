#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ -z ${ANDROID_HOME:-} || -z ${ANDROID_NDK_HOME:-} ]]; then
    source "${FIRERED_MOBILE_HOME:-$HOME/.local/share/firered-mobile}/android-env.sh"
fi
tasks=(:app:assembleDebug)
mode=${1:-}
if [[ $mode == --release ]]; then
    tasks+=(:app:bundleRelease)
    shift
fi
abis=("${@:-arm64-v8a}")
for abi in "${abis[@]}"; do
    case "$abi" in
        arm64-v8a) target=aarch64-linux-android; cc=aarch64-linux-android23-clang ;;
        x86_64) target=x86_64-linux-android; cc=x86_64-linux-android23-clang ;;
        *) echo "Unsupported ABI: $abi" >&2; exit 2 ;;
    esac
    out="$PWD/mobile/android/app/src/main/jniLibs/$abi"
    mkdir -p "$out"
    cargo ndk -t "$abi" -p 23 build --locked -j 4 -p firered-mobile --profile mobile --target-dir target/mobile-app
    cp "target/mobile-app/$target/mobile/libfirered_mobile.so" "$out/"
    "$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/${cc}++" \
        -shared -fPIC -O2 -std=c++17 -static-libstdc++ -Wall -Wextra -Werror -Wl,-z,max-page-size=16384 \
        -Wl,-soname,libfirered_jni.so mobile/android/jni.cpp -L"$out" -lfirered_mobile -o "$out/libfirered_jni.so"
done
gradle -p mobile/android --no-daemon --console=plain "${tasks[@]}"
if [[ $mode == --release ]]; then
    "$ANDROID_HOME/build-tools/36.0.0/apksigner" verify mobile/android/app/build/outputs/apk/debug/app-debug.apk
fi
