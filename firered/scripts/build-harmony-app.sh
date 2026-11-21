#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ -z ${COMMANDLINE_TOOL_DIR:-} ]]; then
    source "${FIRERED_MOBILE_HOME:-$HOME/.local/share/firered-mobile}/harmony-env.sh"
else
    tools="$COMMANDLINE_TOOL_DIR/command-line-tools"
    export DEVECO_SDK_HOME="$tools/sdk" NODE_HOME="$tools/tool/node"
    export HVIGOR_HOME="$tools/hvigor" OHPM_HOME="$tools/ohpm"
    export PATH="$NODE_HOME/bin:$HVIGOR_HOME/bin:$OHPM_HOME/bin:$DEVECO_SDK_HOME/default/openharmony/toolchains:$PATH"
fi
case "${1:-}" in
    "") mode=debug ;;
    --release) mode=release ;;
    *) echo "Usage: $0 [--release]" >&2; exit 2 ;;
esac
export OHOS_NATIVE_HOME="$DEVECO_SDK_HOME/default/openharmony/native"
export CC_aarch64_unknown_linux_ohos="$PWD/scripts/ohos-clang.sh"
export CXX_aarch64_unknown_linux_ohos="$PWD/scripts/ohos-clang.sh"
export AR_aarch64_unknown_linux_ohos="$OHOS_NATIVE_HOME/llvm/bin/llvm-ar"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_OHOS_LINKER="$PWD/scripts/ohos-clang.sh"
cargo build --locked -j 4 -p firered-mobile --profile mobile --target aarch64-unknown-linux-ohos --target-dir target/harmony-app
mkdir -p mobile/harmony/entry/libs/arm64-v8a
cp target/harmony-app/aarch64-unknown-linux-ohos/mobile/libfirered_mobile.so mobile/harmony/entry/libs/arm64-v8a/
cd mobile/harmony
ohpm install --all
hvigorw --mode module -p product=default -p module=entry@default -p "buildMode=$mode" assembleHap --no-daemon
