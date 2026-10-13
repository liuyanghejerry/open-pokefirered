#!/usr/bin/env bash
set -euo pipefail
: "${OHOS_NATIVE_HOME:?Set OHOS_NATIVE_HOME to the SDK native directory}"
# Clang selects C/C++ from the source extension for build-script inputs.
exec "$OHOS_NATIVE_HOME/llvm/bin/clang" \
    --target=aarch64-linux-ohos \
    --sysroot="$OHOS_NATIVE_HOME/sysroot" -D__MUSL__ "$@"
