<div align="center">

**English** · [**简体中文**](README.zh-CN.md)

# open-pokefirered

### One `#![no_std]` Rust Core — From 7 Modern Platforms Down to Bare-Metal `16.78 MHz` GBA Hardware.

**A playable, moddable, frame-verifiable open-source recreation of *Pokémon FireRed* (BPRE v1.0).**<br>
Zero-install Browser WASM · Desktop & 3 Native Touch Mobile Hosts · `31.98 MiB` Bare-Metal GBA Cartridge · Bidirectional `128 KiB .sav` Interop

[**Play Live in Browser**](https://liuyanghejerry.github.io/open-pokefirered/) ·
[**8-Target Matrix**](#one-core-across-7-modern-hosts-and-bare-metal-gba) ·
[**Run in 60 Seconds**](#run-in-60-seconds) ·
[**FireRed Studio**](#firered-studio-same-engine-authoring-workbench) ·
[**Releases**](https://github.com/liuyanghejerry/open-pokefirered/releases) ·
[**Documentation**](#documentation-map)

[![CI](https://github.com/liuyanghejerry/open-pokefirered/actions/workflows/ci.yml/badge.svg)](https://github.com/liuyanghejerry/open-pokefirered/actions/workflows/ci.yml)
[![License: GPL v3+](https://img.shields.io/badge/License-GPLv3%2B-blue.svg)](LICENSE)
[![Rust Core](https://img.shields.io/badge/Rust_2021-%23!%5Bno__std%5D_%2B_alloc-orange?logo=rust&logoColor=white)](firered/Cargo.toml)
[![8 Targets](https://img.shields.io/badge/Targets-Web_%C2%B7_Desktop_%C2%B7_Mobile_%C2%B7_GBA-2ea44f)](#8-target-platform-matrix)
[![GBA Bare-Metal](https://img.shields.io/badge/GBA_ROM-31.98_MiB_%C2%B7_30--60_FPS-5b3df5)](firered/docs/GBA_HARDWARE_FEASIBILITY.md)
[![Save Interop](https://img.shields.io/badge/Save-128_KiB_.sav_Interop-007ec6)](#bidirectional-128-kib-sav-continuity)

<br>

<img src="firered/docs/images/hero-showcase.png" width="900" alt="open-pokefirered real-engine captures: Charizard title screen, Cerulean City overworld, Pewter Gym battle, and 6-Pokémon party menu">

**8 Runtime Targets · 299 End-to-End Scenarios · 5,376+ Unit Tests · 3,992 Field & Event Checkpoints · 51 Mainline & Post-Game Milestones**

</div>

---

## Why `open-pokefirered`?

Most classic handheld projects have to pick a side: **either wrap an emulator around a retail ROM** (limiting native extensibility and authoring tooling), **or build a high-RAM desktop lookalike** (abandoning hardware frame phases, RNG determinism, and any hope of ever running on a real Game Boy Advance).

`open-pokefirered` refuses that trade-off. Using US **Pokémon FireRed (BPRE v1.0)** as its behavioral oracle, it implements the overworld, scripting, single & double battles, menus, Sappy/`m4a` synthesizer, and save architecture inside **one deterministic `#![no_std] + alloc` Rust core**:

- **Scales up to 7 modern platforms**: The exact same commit builds for **Browser WebAssembly**, **Linux, Windows, and macOS desktops**, plus **native Android, iOS, and HarmonyOS touch hosts**.
- **Fits right back onto bare-metal GBA silicon**: Without cutting gameplay rules, the same core compiles into a **`31.98 MiB` bare-metal GBA ROM** (`thumbv4t-none-eabi`) running on a **`16.78 MHz` ARM7TDMI** within **`256 KiB` EWRAM** and **`32 KiB` IWRAM**, driving hardware PPU layers, DirectSound DMA + PSG audio, and `128 KiB` Flash saves.
- **Backed by differential evidence**: Preserves retail `CB1/CB2` frame phases, early-return semantics, input-lock snapshots, and deterministic LCG RNG call ordering—verified continuously by headless playthroughs, frame traces, and bidirectional retail `.sav` round-trips.

> **Current Fidelity Status**: The full Kanto storyline, 8 Gyms, Elite Four & Champion, Sevii Islands arc, and post-game rematches are playable end-to-end with all 299 scenario suites passing in CI. Fine-grained move animation parity and edge-case audits are ongoing—see the [Fidelity Audit](firered/docs/FIDELITY_AUDIT.md) for exact boundaries.

---

## One Core Across 7 Modern Hosts and Bare-Metal GBA

Platform shells own **windowing, input sampling, audio output, and persistence media only**—never a forked copy of gameplay rules.

### 8-Target Platform Matrix

| Target Platform | Host Shell & Graphics / Audio Backend | Default Controls | Save Medium (`128 KiB .sav` Interop) | Quick Access & Docs |
| --- | --- | --- | --- | --- |
| **Web (Browser)** | `firered-web` · `wasm32-unknown-unknown` · Canvas/WebGL + WebAudio | Keyboard (optional `click-navigation` feature) | `localStorage` + one-click `.sav` Import/Export UI | [Play Live](https://liuyanghejerry.github.io/open-pokefirered/) · `firered-web.zip` |
| **Linux (`x86_64`)** | `firered-app` · `dotzuki-app` (`winit` + `wgpu`, optional `cpal` audio) | Keyboard | `save.json` + CLI `--import-sav` / `--export-sav` | `firered-linux-x64.tar.gz` · `cargo run` |
| **Windows (`x64` MSVC)** | `firered-app.exe` · `dotzuki-app` (`winit` + `wgpu` + native audio) | Keyboard | `save.json` + CLI `--import-sav` / `--export-sav` | `firered-windows-x64.zip` · [Release Docs](firered/docs/RELEASE.md) |
| **macOS (`Apple Silicon`)** | `FireRed.app` (`arm64`) · `dotzuki-app` (`winit` + Metal + native audio) | Keyboard | `save.json` + CLI `--import-sav` / `--export-sav` | `firered-macos-arm64.zip` · [Release Docs](firered/docs/RELEASE.md) |
| **Android (`arm64-v8a`, `x86_64`)** | Kotlin + C++17 JNI → `firered-mobile` C ABI | Adaptive touch gamepad overlay + optional haptics | App storage (128 KiB `.sav` model compatible) | `firered-android-debug.apk` · [Mobile Hosts](firered/mobile/README.md) |
| **iOS (`arm64` Device & Sim)** | Swift / UIKit (`iOS 15+`) → `firered-mobile` static archive | `DTZTouchOverlay` multi-touch controller | `Application Support` | `FireRed.xcodeproj` · [Mobile Hosts](firered/mobile/README.md) |
| **HarmonyOS (`arm64`)** | ArkTS / ArkUI Canvas (`5.1 / API 18+`) + C++17 N-API → `firered-mobile` | Adaptive touch gamepad overlay + optional haptics | App sandbox storage | `firered-harmonyos-arm64-unsigned.hap` · [Mobile Build](firered/docs/mobile-build.md) |
| **GBA Bare-Metal (`thumbv4t`)** | `firered-gba` · Hardware `Mode 0` PPU + `Mode 3` `DMA3` · DirectSound FIFO + PSG | Native GBA hardware buttons | Cartridge `128 KiB FLASH1M_V103` (`0x0E00_0000`) | `firered-gba.gba` · [GBA Hardware Docs](firered/docs/GBA_HARDWARE_FEASIBILITY.md) |

All 7 modern release bundles are built from the same commit by the GitHub Actions [Release Workflow](.github/workflows/release.yml) with `SHA256SUMS` verification; see [Release Notes & Packaging](firered/docs/RELEASE.md).

### Bare-Metal GBA Hardware Benchmarks (No Emulator Wrapper)

`firered-gba` compiles directly to a `thumbv4t-none-eabi` cartridge image playable in cycle-accurate **`mGBA`** and compatible **32 MiB GBA flashcarts**. Every hardware budget is verified via `readelf -S` and hardware cascaded `Timer 2 + Timer 3` profiling:

| Hardware Budget | Physical GBA Limit | `firered-gba` Release Measurement | Key Engineering Approach |
| --- | ---: | --- | --- |
| **Cartridge ROM** | `32.00 MiB` | **`31.98 MiB`** (`16,960 B` headroom) | Compile-time static tables + native 4bpp/8bpp packed tiles + Sappy MIDI sequence tracks (zero pre-baked WAV bloat) |
| **External EWRAM** | `256.00 KiB` | **`4.86 KiB`** static; **`10,336 B`** min contiguous free heap (**`0` OOM**) | Single permanent `150 KiB` `SHARED_MODE3_FB` arena time-multiplexed across Mode 3 framebuffer, OAM staging, and 32 KiB Flash sector streaming |
| **0-Wait IWRAM** | `32.00 KiB` | **`10.48 KiB`** `.iwram` 32-bit ARM hot routines; **`21.06 KiB`** peak stack | 32-bit ARM `.iwram` executes `2×i16` SWAR audio mixing, pixel blitting, and interrupt-masked JEDEC Flash sector writes |
| **Video Pipeline (VRAM)** | `96.00 KiB` | **`30.2 – 59.8 FPS`** (`>= 30.2 FPS` across 163/163 runtime windows) | Hardware **`Mode 0` PPU** (`BG0..BG3 + 1D OAM`) for intro `Scene2/3`, title, overworld, recap & single battles; dirty-band `DMA3` + `REG_BLDY` fades for `Mode 3` scenes |
| **Audio Hardware** | DirectSound + PSG | **`13,379 Hz`** `Timer 0 + DMA1` FIFO ring buffer, **`0 B/frame`** heap alloc | `.iwram` SWAR parallel mixer + direct hardware `SOUND1..4` CGB PSG register synthesis |

Full 13-scene hardware timer benchmarks and memory maps are documented in [GBA Hardware Architecture, Budgets & Frame-Rate Benchmarks](firered/docs/GBA_HARDWARE_FEASIBILITY.md).

### Native Mobile Touch Hosts (Android · iOS · HarmonyOS)

Rather than wrapping a WebView, Android, iOS, and HarmonyOS link directly against the `firered-mobile` C ABI:

- **Handheld-grade touch responsiveness**: Sub-frame tap latching ensures brief taps shorter than a single display tick are never dropped, with per-pointer multi-touch ownership and automatic input release on focus loss or backgrounding.
- **Persistent ergonomics**: An in-app gear overlay configures control scale, opacity, layout position, mirrored/floating D-Pad, cutout safe-area insets, bidirectional landscape rotation, and optional haptics.

### Bidirectional `128 KiB .sav` Continuity

```text
Browser WASM (Import / Export .sav)  ◀──▶  Desktop (save.json / --import-sav / --export-sav)
                ▲                                              ▲
                ▼                                              ▼
   Retail FireRed BPRE v1.0 ROM      ◀──▶      Bare-Metal GBA / mGBA (FLASH1M_V103 128 KiB)
```

Start a Gym challenge on your laptop or phone, export a standard **`128 KiB` GBA `.sav`**, load it on a physical GBA flashcart or `mGBA`, and import it right back into the browser for the Sevii Islands—preserving native `80 B` `BoxPokemon` structures, PC boxes, Pokédex flags, inventory, and story progress. Every CI run validates round-trip compatibility via `gba_sav_interop_regression.py`.

---

## From Pallet Town to the Post-Game: The Complete Kanto & Sevii Journey

- **Full Mainline Campaign**: Pallet Town starter choice, all 8 Kanto Gyms, Team Rocket Hideout, Silph Co., Indigo Plateau Elite Four, Champion battle, and Hall of Fame;
- **Sevii Islands & Post-Game**: One Island through Seven Island storylines, Ruby & Sapphire Network Machine quest, upgraded Round-2 Pokémon League, and post-game encounters;
- **Deep Battle & Progression Systems**: Wild encounters, single & double battles, Abilities, held items, catching, level-up move learning, evolution, Day Care, National Pokédex, and PC Storage;
- **Classic Facilities & Link Features**: Poké Marts, Celadon Game Corner, Fuchsia Safari Zone, Trainer Tower, Move Tutors, plus local multi-instance Link Cable trade/battle and Mystery Gift event scripts.

Looking for reproducible milestone checkpoints? Browse the [Kanto & Sevii Playthrough Cases](firered/docs/playthrough-cases/README.md).

---

## Run in 60 Seconds

### 1. Browser: Zero Install

Open **<https://liuyanghejerry.github.io/open-pokefirered/>**.

Audio unlocks on your first click or key press. Progress auto-saves to browser `localStorage`, and the top toolbar lets you import or export standard `128 KiB .sav` files anytime—no backend, no account, zero telemetry.

### 2. Desktop: Build from Source (Linux / macOS / Windows)

Official copyrighted game assets are **not** hosted in this Git repository. Before your first source build, generate the derived assets locally from a pinned [`pret/pokefirered`](https://github.com/pret/pokefirered) checkout in one command (requires Rust—pinned to `1.99.0` via [`rust-toolchain.toml`](rust-toolchain.toml)—and Python 3 with `Pillow`):

```bash
git clone https://github.com/liuyanghejerry/open-pokefirered.git
cd open-pokefirered
python3 -m pip install Pillow
python3 -B firered/scripts/sync_assets.py --clone --missing-only

# Launch desktop app (muted / no audio device claimed by default)
cargo run --locked --manifest-path firered/Cargo.toml -p firered-app

# Launch with native audio enabled (Linux requires pkg-config, libasound2-dev, libudev-dev)
cargo run --locked --manifest-path firered/Cargo.toml -p firered-app --features audio
```

> Already have a local `pret/pokefirered` checkout? Pass `--ref /path/to/pokefirered` or set `POKEFIRERED_DIR`. Desktop saves default to `save.json` in the working directory and convert losslessly via `--import-sav` / `--export-sav`.

### 3. Native Mobile: Android / iOS / HarmonyOS

After syncing assets with `sync_assets.py`, build your target host (see [Mobile Hosts](firered/mobile/README.md) and [Mobile SDK Setup](firered/docs/mobile-build.md)):

```bash
# Android APK (arm64-v8a + x86_64)
cd firered && scripts/build-android-app.sh arm64-v8a x86_64

# HarmonyOS HAP (HarmonyOS 5.1 / API 18+)
cd firered && scripts/build-harmony-app.sh

# iOS (on macOS with Xcode)
rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
open firered/mobile/ios/FireRed.xcodeproj
```

### 4. Local Web Dev Server & FireRed Studio

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version "=0.2.114" --locked
make -C firered/crates/firered-web serve
```

Visit **<http://127.0.0.1:8080>** to play the local WASM build, or **<http://127.0.0.1:8080/studio/>** to launch FireRed Studio locally.

### 5. Bare-Metal GBA Cartridge ROM

```bash
./firered/crates/firered-gba/build.sh release
```

Produces `firered/crates/firered-gba/target/thumbv4t-none-eabi/release/firered-gba.gba` (`<= 32.00 MiB`), ready for `mGBA` or a 32 MiB `FLASH1M_V103`-compatible GBA flashcart. See [GBA Build & Verification Commands](firered/docs/GBA_HARDWARE_FEASIBILITY.md#5-构建裸机验证与性能基准命令).

### Default Keyboard Controls

| GBA Button | Keyboard Mapping |
| --- | --- |
| D-Pad (Move / Navigate) | Arrow Keys or `WASD` |
| `A` (Confirm / Interact) | `Z` |
| `B` (Cancel / Back / Run) | `X` |
| `START` (Main Menu) | `Space` / `Enter` |
| `SELECT` (Registered Item / Reorder) | Right `Shift` / `Backspace` |
| `L` / `R` (Page Flip in Pokédex & Boxes) | `Q` / `E` |

Classic D-Pad + `A/B` controls are the default everywhere; point-and-click pathfinding (`click-navigation`) remains an opt-in compile-time feature.

---

## FireRed Studio: Same-Engine Authoring Workbench

Bundled directly in the repository, **FireRed Studio** lets you inspect and edit **maps, collision layers, semantic cave rock terraces, NPCs & warps, Pokémon species & growth tables, moves, trainer parties, items, wild encounters, and event scripts**, then hot-build an embedded playable preview powered by the exact same Rust core:

<p align="center">
  <img src="firered/docs/images/studio-play.png" width="900" alt="FireRed Studio editing Pallet Town with an embedded live FireRed WASM preview">
</p>

- **Zero rule drift**: Map previews, undo/redo drafts, schema validation, and the embedded playable build all share the canonical runtime data formats.
- **Local-only safety**: Edits and preview builds happen strictly inside your local workspace. Learn more in the [Web & Studio Guide](firered/crates/firered-web/README.md) and [FireRed Studio Documentation](firered/docs/firered-studio.md).

---

## Architecture Overview

```text
  Desktop (dotzuki-app)   Web (WASM/Canvas)   Mobile (Android/iOS/HarmonyOS)   GBA Bare-Metal (agb)
            │                     │                         │                           │
            └─────────────────────┴────────────┬────────────┴───────────────────────────┘
                                               ▼
                              firered-app  (#![no_std] + alloc)
                   CB1/CB2 Frame Phases · Field & Scripts · Single/Double Battle · UI
                                               │
                                               ▼
                              firered-data (#![no_std] + alloc)
                   Static Species/Move/Map Tables · Sappy Synth · 128 KiB .sav Codec
```

| Path | Responsibility |
| --- | --- |
| [`firered/crates/firered-data`](firered/crates/firered-data) | `#![no_std]` domain models, deterministic rules, map/script decoding, Sappy/`m4a` synthesizer, and `128 KiB` `.sav` codec (never depends on `app`) |
| [`firered/crates/firered-app`](firered/crates/firered-app) | `#![no_std]` shared runtime: boot chain, overworld navigation, scripting VM, battles, menus, and GBA `Mode 0`/`Mode 3` hardware views |
| [`firered/crates/firered-web`](firered/crates/firered-web) | WebAssembly bindings, Canvas presenter, WebAudio bridge, `localStorage`, and `.sav` import/export shell |
| [`firered/crates/firered-mobile`](firered/crates/firered-mobile) | Shared C ABI consumed by Android JNI, iOS UIKit, and HarmonyOS N-API native hosts |
| [`firered/crates/firered-gba`](firered/crates/firered-gba) | `thumbv4t-none-eabi` bare-metal entry point, PPU/DMA video driver, `.iwram` SWAR audio FIFO driver, and `FLASH1M_V103` save driver |
| [`firered/scripts`](firered/scripts) · [`firered/tools`](firered/tools) | `sync_assets.py` extraction pipeline, FireRed Studio server, architecture guards, BDD suites, and `mGBA` differential harnesses |

See [Architecture & Module Design](firered/docs/ARCHITECTURE.md) for crate boundaries, state ownership, and frame-order invariants.

---

## Guarding Every Frame with Layered Regression

"It compiles and boots" is only line zero. Every push runs through four automated CI gates:

- **Architecture, Coverage & Bundle Guards**: Enforces dependency direction, bundle size budgets, and asset invariants (`check_architecture.py`);
- **5,376+ Rust Crate & Mobile Tests**: Exercises `firered-data`, `firered-app`, `firered-mobile`, and the shared native touch controller suite;
- **299 Scenario Suites · 3,992 Field Checkpoints · 51 Playthrough Milestones**: Validates Kanto, Sevii Islands, special events, side facilities, and local multi-instance link sessions;
- **Browser WASM Playwright E2E & `128 KiB .sav` Interop**: Runs headless Chromium against the WASM bundle and verifies lossless GBA `.sav` round-trips.

```bash
# 1. Instant zero-build module & architecture boundary check
python3 firered/tools/check_architecture.py

# 2. Core Rust unit tests
cargo test --locked --manifest-path firered/Cargo.toml -p firered-data --lib
cargo test --locked --manifest-path firered/Cargo.toml -p firered-app --lib

# 3. End-to-end BDD scenario suite
python3 -B firered/scripts/bdd.py
```

See [Testing & Regression Guide](firered/docs/TEST_REGRESSION.md) for full suite selection and optional retail ROM / `mGBA` differential tracing.

---

## Documentation Map

- **Architecture & Code Navigation**: [Module Architecture](firered/docs/ARCHITECTURE.md) · [Field & Story Modules](firered/docs/GAME_MODULES.md) · [Battle Engine Modules](firered/docs/battle-modules.md)
- **Multi-Platform Builds & Releases**: [7-Platform Release Guide](firered/docs/RELEASE.md) · [GBA Bare-Metal Feasibility & Benchmarks](firered/docs/GBA_HARDWARE_FEASIBILITY.md) · [Native Mobile Hosts](firered/mobile/README.md) · [Mobile Toolchain Setup](firered/docs/mobile-build.md)
- **Web & Content Authoring**: [Web Preview & Deployment](firered/crates/firered-web/README.md) · [FireRed Studio Guide](firered/docs/firered-studio.md)
- **Fidelity & Verification**: [Fidelity Audit](firered/docs/FIDELITY_AUDIT.md) · [Test & Regression Overview](firered/docs/TEST_REGRESSION.md) · [Playthrough Cases](firered/docs/playthrough-cases/README.md)
- **Community & Governance**: [Contributing Guide](CONTRIBUTING.md) · [Code of Conduct](CODE_OF_CONDUCT.md) · [Security Policy](SECURITY.md)

---

## Contributing

Whether you want to fix a subtle script branch, calibrate a move animation frame, shave cycles off a GBA `.iwram` routine, or polish mobile touch ergonomics, contributions are welcome:

1. Pick an open item in [Issues](https://github.com/liuyanghejerry/open-pokefirered/issues) or file a Bug Report / Parity Discrepancy with reproducible steps.
2. Review [CONTRIBUTING.md](CONTRIBUTING.md) and [ARCHITECTURE.md](firered/docs/ARCHITECTURE.md) to locate the canonical module owner rather than adding platform-specific workarounds.
3. Back behavioral changes with unit tests, BDD coverage, or playthrough traces, then open a [Pull Request](https://github.com/liuyanghejerry/open-pokefirered/pulls).

**Even a minimal contribution—a `.sav` file reproducing an edge case, a frame comparison log, or a clear test recipe—helps push parity closer to retail hardware.**

---

## License & Legal Notice

All original Rust source code, build/extraction scripts, Studio tooling, and original documentation in this repository are licensed under the **GNU General Public License v3.0 or later ([GPL-3.0-or-later](LICENSE))**: you are free to study, modify, and redistribute the software, provided any modified or derivative works remain open-source under compatible copyleft terms.

- **Third-Party Open-Source Attribution**: The shared host engine [dotzuki](https://github.com/liuyanghejerry/dotzuki) is licensed under Apache-2.0 (compatible with `GPL-3.0-or-later`); the local asset extraction pipeline builds upon the community decompilation project [pret/pokefirered](https://github.com/pret/pokefirered). See [NOTICE](NOTICE) for full attribution.
- **Commercial IP Exclusion**: The `GPL-3.0-or-later` license **applies strictly to original code and original documentation in this repository**. It does **not** cover—and grants no rights to—any trademarks, character or Pokémon names, musical compositions, sound effects, story text, dialogue, sprites, tilesets, or derived game data owned by Nintendo, GAME FREAK, Creatures Inc., or The Pokémon Company.
- **Reproducible Local Asset Generation**: Copyrighted retail game assets are not hosted in Git history; source builds generate required assets locally on demand from a pinned `pret/pokefirered` checkout (`037335f4c725d7c9aecdac87066f2002b4bd7e14`) via [`firered/scripts/sync_assets.py`](firered/scripts/sync_assets.py), and optional differential ROM harnesses require your own legally obtained retail BPRE v1.0 ROM.

---

<div align="center">

**If this project brings back the feeling of stepping out of Pallet Town for the first time, consider leaving a Star—or writing the next frame with us.**

[Play Live](https://liuyanghejerry.github.io/open-pokefirered/) · [Report an Issue](https://github.com/liuyanghejerry/open-pokefirered/issues) · [GitHub Actions CI](https://github.com/liuyanghejerry/open-pokefirered/actions)

</div>

<sub>

This is an unofficial, non-commercial fan recreation and technical research project. It is not affiliated with, endorsed, sponsored, or approved by Nintendo, GAME FREAK, Creatures Inc., or The Pokémon Company. Pokémon and all associated names, characters, and assets are trademarks and copyrights of their respective owners. Please comply with applicable local laws and only use legally obtained retail cartridges/ROMs and reference materials.

</sub>
