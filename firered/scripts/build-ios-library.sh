#!/usr/bin/env bash
# Invoked by Xcode before linking the UIKit host. Requires Rust and Xcode on macOS.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
command -v xcrun >/dev/null || { echo 'Xcode and the Apple SDK are required.' >&2; exit 1; }
ios_platform=${PLATFORM_NAME:-iphoneos}
ios_archs=${ARCHS:-${CURRENT_ARCH:-arm64}}
[[ "$ios_archs" != undefined_arch ]] || ios_archs=arm64
export SDKROOT=$(xcrun --sdk "$ios_platform" --show-sdk-path)
export IPHONEOS_DEPLOYMENT_TARGET=15.0
archives=()
for ios_arch in $ios_archs; do
    case "$ios_platform:$ios_arch" in
        iphoneos:arm64) target=aarch64-apple-ios ;;
        iphonesimulator:arm64) target=aarch64-apple-ios-sim ;;
        iphonesimulator:x86_64) target=x86_64-apple-ios ;;
        *) echo "Unsupported iOS SDK/architecture: $ios_platform:$ios_arch" >&2; exit 2 ;;
    esac
    cargo build --locked -p firered-mobile --lib --release --target "$target" --target-dir target/ios
    archives+=("$PWD/target/ios/$target/release/libfirered_mobile.a")
done
output_dir=${BUILT_PRODUCTS_DIR:-target/ios/lib}
mkdir -p "$output_dir"
if [[ ${#archives[@]} -eq 1 ]]; then
    cp "${archives[0]}" "$output_dir/libfirered_mobile.a"
else
    xcrun lipo -create "${archives[@]}" -output "$output_dir/libfirered_mobile.a"
fi
