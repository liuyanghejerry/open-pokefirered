# Changelog

All notable changes to `open-pokefirered` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and version tags follow `vMAJOR.MINOR.PATCH` aligned across desktop, web,
mobile, and GBA manifests via `python3 firered/scripts/release.py check-version`.

## [0.1.0] - 2026-12-26

Initial public open-source release of **open-pokefirered** — a playable,
moddable, frame-verifiable `#![no_std] + alloc` Rust recreation of *Pokémon
FireRed* (US **BPRE v1.0**).

### Highlights

- **Single Deterministic `#![no_std] + alloc` Core Across 8 Targets**:
  - Shared `firered-data` and `firered-app` crates drive **Web (Browser WASM)**,
    **Linux (`x86_64`)**, **Windows (`x64` MSVC)**, **macOS (`Apple Silicon arm64`)**,
    **Android (`arm64-v8a`, `x86_64`)**, **iOS (`arm64` device & simulator, iOS 15+)**,
    **HarmonyOS (`arm64`, 5.1 / API 18+)**, and **Bare-Metal GBA (`thumbv4t-none-eabi`)**
    without forked gameplay logic.
  - Preserves retail `CB1/CB2` frame phases, early-return semantics, input-lock
    snapshots, and deterministic LCG RNG call ordering.
- **Complete Kanto, Sevii Islands & Post-Game Playthrough**:
  - Full Kanto campaign (Pallet Town through all 8 Gyms, Team Rocket Hideout,
    Silph Co., Elite Four, Champion, and Hall of Fame).
  - Sevii Islands One–Seven Island storylines, Ruby & Sapphire Network Machine
    arc, upgraded Round-2 Pokémon League, and post-game wild encounters.
  - Single & double battles, Abilities, held items, evolution, Day Care,
    National Pokédex, PC Box storage, Poké Marts, Celadon Game Corner, Fuchsia
    Safari Zone, Trainer Tower, Move Tutors, and local multi-instance Link /
    Mystery Gift flows.
- **Bidirectional `128 KiB` GBA `.sav` Interoperability**:
  - Native `80 B` `BoxPokemon` layout and `FLASH1M_V103` `128 KiB` save sector
    codec enable lossless round-trips between Browser WASM, Desktop
    (`--import-sav` / `--export-sav`), Mobile, `mGBA`, physical GBA flashcarts,
    and retail *Pokémon FireRed* (BPRE v1.0).
- **Bare-Metal GBA Hardware Execution (`firered-gba`)**:
  - Fits inside a `31.98 MiB` cartridge ROM (`<= 32.00 MiB` limit) running on a
    `16.78 MHz` ARM7TDMI within `256 KiB` EWRAM (`0` OOM) and `32 KiB` IWRAM,
    combining hardware `Mode 0` PPU rendering, `Mode 3` dirty-band `DMA3`,
    `13,379 Hz` `.iwram` SWAR DirectSound FIFO + 4-channel PSG audio, and
    `FLASH1M_V103` saves at `30.2–59.8 FPS`.
- **Native Mobile Touch Hosts**:
  - Thin `firered-mobile` C ABI backed by native Kotlin/JNI (Android),
    Swift/UIKit (iOS), and ArkTS/N-API (HarmonyOS) hosts with sub-frame tap
    latching, customizable gamepad overlay, cutout safe areas, and optional
    haptics.
- **FireRed Studio Workbench & Reproducible Asset Pipeline**:
  - Browser-based authoring suite (`/studio/`) for maps, semantic cave rock
    terraces, NPCs/warps, species, moves, trainers, items, encounters, and
    live-debugged event scripts.
  - Reproducible `firered/scripts/sync_assets.py` pipeline generating required
    assets locally from pinned `pret/pokefirered` (`037335f4c725d7c9aecdac87066f2002b4bd7e14`),
    paired with `GPL-3.0-or-later` source licensing and explicit commercial IP
    exclusion (`LICENSE`, `NOTICE`).
- **Automated Verification Gates**:
  - Validated in CI across 299 end-to-end scenario suites, 5,376+ unit tests,
    3,992 field & event checkpoints, 51 playthrough milestones, Playwright
    WASM E2E, and `.sav` round-trip regressions.
