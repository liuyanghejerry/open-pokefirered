#!/usr/bin/env bash
# firered-gba build: compile the bare-metal .gba cartridge ROM (and optionally launch mGBA).
#
# Usage:
#   ./build.sh              # shipping release build -> target/thumbv4t-none-eabi/release/firered-gba.gba
#   ./build.sh e2e-verify   # release build with --features e2e-verify
#   ./build.sh debug        # dev build
#   ./build.sh logs         # release build + run headless mGBA ~12s capturing agb::println logs
set -euo pipefail
cd "$(dirname "$0")"

MODE="${1:-release}"
PROFILE=release
EXTRA_ARGS=()
if [[ "$MODE" == "debug" ]]; then
  PROFILE=dev
elif [[ "$MODE" == "e2e-verify" ]]; then
  EXTRA_ARGS=(--features e2e-verify)
fi

GBA_TOOLCHAIN="${GBA_TOOLCHAIN:-nightly-2025-12-07}"
GBAFIX_BIN="${GBAFIX_BIN:-$(command -v agb-gbafix || true)}"
MGBA_BIN="${MGBA_BIN:-$(command -v mgba || true)}"
BUDGET_CHECK="../../tools/checks/check_gba_rom_budget.py"

CARGO_NET_ARGS=(--offline)
if [[ "${CI:-}" == "true" || "${GBA_ONLINE:-0}" == "1" ]]; then
  CARGO_NET_ARGS=(--locked)
fi

cargo "+$GBA_TOOLCHAIN" build "${CARGO_NET_ARGS[@]}" "--$PROFILE" "${EXTRA_ARGS[@]}"
OUT_DIR="target/thumbv4t-none-eabi/$PROFILE"
[[ "$PROFILE" == "dev" ]] && OUT_DIR="target/thumbv4t-none-eabi/debug"
ELF="$OUT_DIR/firered-gba"
ROM="$ELF.gba"
if [[ -n "$GBAFIX_BIN" ]]; then
  "$GBAFIX_BIN" -t "POKEMON FIRE" -c BPRE -m 01 -r 0 "$ELF" -o "$ROM"
else
  python3 -B "$BUDGET_CHECK" --elf "$ELF" --emit-rom "$ROM" >/dev/null
fi
echo "ROM: $ROM ($(stat -c%s "$ROM") bytes, $(du -h "$ROM" | cut -f1))"

if [[ "$PROFILE" == "release" && "${SKIP_GBA_BUDGET_CHECK:-0}" != "1" ]]; then
  python3 -B "$BUDGET_CHECK" --elf "$ELF" --rom "$ROM"
fi

if [[ "$MODE" == "logs" ]]; then
  if [[ -z "$MGBA_BIN" ]]; then
    echo "error: mgba not found in PATH (set MGBA_BIN=/path/to/mgba)" >&2
    exit 1
  fi
  SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy timeout --signal=TERM 12s stdbuf -oL -eL \
    "$MGBA_BIN" -C audioSync=0 -C videoSync=0 -C fpsTarget=0 -C logToStdout=1 -C logLevel.gba.debug=127 "$ROM" || true
fi
