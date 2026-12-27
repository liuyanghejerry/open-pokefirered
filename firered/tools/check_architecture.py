#!/usr/bin/env python3
"""Small, offline architecture guard. See docs/ARCHITECTURE.md; Python 3.11+."""
from __future__ import annotations

import argparse
import hashlib
from pathlib import Path
import re
import tomllib

# Only workspace edges are listed; third-party libraries keep their own graph.
ALLOWED_DEPENDENCIES = {
    "firered-data": set(),
    "firered-app": {"firered-data"},
    "firered-web": {"firered-app", "firered-data"},
    "firered-mobile": {"firered-app"},
    "firered-gba": {"firered-app", "firered-data"},
    "map_probe": {"firered-data"},
}
FORBIDDEN_PLATFORM_CRATES = {"web-sys", "wasm-bindgen", "js-sys", "winit"}
PLATFORM_AGNOSTIC_CRATES = {"firered-data", "firered-app"}
FORBIDDEN_GBA_DEPENDENCY_FEATURES = {
    "std",
    "studio",
    "studio-preview",
    "debug-server",
    "debug-state",
    "pcm-assets",
    "audio-mixer",
    "desktop",
    "audio",
}
FACADE_LIMITS = {"game.rs": 550, "battle.rs": 820, "double_battle.rs": 550}
STRUCT_FIELD_LIMITS = (
    ("crates/firered-app/src/game/state.rs", "FireRedGame", 465),
    ("crates/firered-app/src/battle/state.rs", "Battle", 432),
    ("crates/firered-app/src/double_battle/state.rs", "DoubleBattle", 160),
)
TOOLS_TOP_LEVEL_FILE_LIMIT = 20
# Pre-split compatibility exceptions have all been retired once split in tree;
# kept as an empty mapping so fault-injection tests can still exercise the guard.
LEGACY_FACADES: dict[str, str] = {}
EXTERNAL_RS_MOUNT_RE = re.compile(
    r'(?:#\[path\s*=\s*"([^"]+\.rs)"\]|\binclude!\s*\(\s*"([^"]+\.rs)"\s*\)'
    r'|\binclude!\s*\(\s*concat!\s*\(\s*env!\("CARGO_MANIFEST_DIR"\)\s*,\s*"([^"]+\.rs)"\s*\)\s*\))'
)
FACADE_MOD_PATH_RE = re.compile(
    r'((?:#\[cfg\([^\]]*\)\]\s*)*)#\[path\s*=\s*"([^"]+)"\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z0-9_]+)\s*;'
)
GBA_PPU_GLOBAL_STATE_RE = re.compile(
    r'\bstatic\s+(?:mut\b|[^;=\n]*\b(?:Mutex|RwLock|OnceLock|LazyLock|Atomic[A-Za-z0-9_]*)\b)'
)
STRUCT_FIELD_RE = re.compile(
    r'(?:^|,)\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?([a-z_][a-z0-9_]*)\s*:'
)
DEPENDENCY_KINDS = ("dependencies", "build-dependencies", "dev-dependencies")


def count_struct_fields(text: str, struct_name: str) -> int | None:
    match = re.search(rf'\bpub(?:\([^)]*\))?\s+struct\s+{re.escape(struct_name)}\s*\{{', text)
    if match is None:
        return None
    depth = 1
    index = match.end()
    start = index
    while index < len(text) and depth > 0:
        if text[index] == "{":
            depth += 1
        elif text[index] == "}":
            depth -= 1
        index += 1
    fields = 0
    for line in text[start:index - 1].splitlines():
        stripped = line.strip()
        if not stripped or stripped.startswith("//") or stripped.startswith("#["):
            continue
        fields += sum(1 for _ in STRUCT_FIELD_RE.finditer(stripped))
    return fields


def read_manifest(path: Path) -> dict:
    with path.open("rb") as stream:
        return tomllib.load(stream)


def dependency_records(manifest: dict, workspace: dict, directory: Path, root: Path):
    """Include renamed/inherited and target-specific dependencies, even dev ones."""
    tables = [manifest, *manifest.get("target", {}).values()]
    for table in tables:
        for kind in DEPENDENCY_KINDS:
            for alias, value in table.get(kind, {}).items():
                spec = value.copy() if isinstance(value, dict) else {}
                origin = directory
                if spec.get("workspace"):
                    base = workspace.get("dependencies", {})[alias]
                    base = base.copy() if isinstance(base, dict) else {}
                    features = base.get("features", []) + spec.get("features", [])
                    spec = base | spec | {"features": features}
                    origin = root
                yield kind, alias, spec, origin


def default_click_features(manifests: dict, dependencies: dict) -> set[str]:
    """Expand local features and local dependency forwarding to a fixed point.

    Consider all target declarations so a platform cannot silently default to
    pointer controls. External dependency internals are deliberately not loaded.
    Dev dependencies do not affect ordinary default game builds.
    """
    enabled = {name: {"default"} for name in manifests}
    active = {name: set() for name in manifests}
    violations = set()
    changed = True
    while changed:
        changed = False
        for name, manifest in manifests.items():
            before = (len(enabled[name]), len(active[name]))
            records = [r for r in dependencies[name] if r[0] != "dev-dependencies"]
            aliases = {alias for _, alias, _, _ in records}
            for _, alias, spec, _ in records:
                if not spec.get("optional", False):
                    active[name].add(alias)
            forwarded = []
            for feature in tuple(enabled[name]):
                if feature == "click-navigation":
                    violations.add(name)
                values = manifest.get("features", {}).get(feature, [])
                if feature in aliases and feature not in manifest.get("features", {}):
                    active[name].add(feature)  # Cargo's implicit optional feature.
                for value in values:
                    if value.startswith("dep:"):
                        active[name].add(value[4:])
                    elif "/" in value:
                        alias, child_feature = value.split("/", 1)
                        weak = alias.endswith("?")
                        alias = alias.removesuffix("?")
                        if not weak:
                            active[name].add(alias)
                        forwarded.append((alias, child_feature))
                    else:
                        enabled[name].add(value)
            for _, alias, spec, child in records:
                if alias not in active[name]:
                    continue
                features = set(spec.get("features", []))
                features.update(feature for key, feature in forwarded if key == alias)
                if spec.get("default-features", True):
                    features.add("default")
                if "click-navigation" in features:
                    violations.add(f"{name} -> {alias}")
                if child in enabled:
                    old_count = len(enabled[child])
                    enabled[child].update(features)
                    changed |= len(enabled[child]) != old_count
            changed |= before != (len(enabled[name]), len(active[name]))
    return violations


def check(root: Path, *, notes: list[str] | None = None) -> list[str]:
    root = root.resolve()
    root_manifest = read_manifest(root / "Cargo.toml")
    workspace = root_manifest["workspace"]
    manifests, directories = {}, {}
    errors = []
    for directory in root.glob("third_party/dotzuki-*"):
        if (directory / "Cargo.toml").is_file():
            errors.append(f"{directory.relative_to(root)}: move shared engine changes to dotzuki")
    for overrides in root_manifest.get("patch", {}).values():
        for alias, spec in overrides.items():
            if spec.get("package", alias).startswith("dotzuki-") and "path" in spec:
                errors.append(f"{alias}: local engine patch must be upstreamed before committing")
    engine_revisions = set()
    for member in workspace["members"]:
        matches = sorted(root.glob(member))
        if not matches:
            errors.append(f"workspace member is missing: {member}")
        for directory in matches:
            manifest = read_manifest(directory / "Cargo.toml")
            name = manifest["package"]["name"]
            manifests[name] = manifest
            directories[name] = directory.resolve()
            if name not in ALLOWED_DEPENDENCIES:
                errors.append(f"{name}: declare its responsibility and allowed dependencies first")
    for excluded in workspace.get("exclude", []):
        for directory in sorted(root.glob(excluded)):
            cargo_toml = directory / "Cargo.toml"
            if not cargo_toml.is_file():
                continue
            manifest = read_manifest(cargo_toml)
            name = manifest["package"]["name"]
            manifests[name] = manifest
            directories[name] = directory.resolve()
            if name not in ALLOWED_DEPENDENCIES:
                errors.append(f"{name}: declare its responsibility and allowed dependencies first")
    by_directory = {directory: name for name, directory in directories.items()}
    dependencies = {}
    for name, manifest in manifests.items():
        records = []
        for kind, alias, spec, origin in dependency_records(
            manifest, workspace, directories[name], root
        ):
            child = spec.get("package", alias)
            if child.startswith("dotzuki-"):
                if "path" in spec:
                    errors.append(f"{name} -> {child}: use a pinned upstream engine dependency")
                if "git" in spec:
                    revision = spec.get("rev", "")
                    if len(revision) != 40 or any(c not in "0123456789abcdef" for c in revision):
                        errors.append(f"{name} -> {child}: pin the engine to a full commit hash")
                    engine_revisions.add((spec["git"], revision))
            if "path" in spec:
                child = by_directory.get((origin / spec["path"]).resolve(), child)
            records.append((kind, alias, spec, child))
            if name in PLATFORM_AGNOSTIC_CRATES and child in FORBIDDEN_PLATFORM_CRATES:
                errors.append(
                    f"{name} -> {child} ({kind}, {alias}): browser/window dependency belongs in platform shell"
                )
            if child in manifests and child not in ALLOWED_DEPENDENCIES.get(name, set()):
                errors.append(f"{name} -> {child} ({kind}, {alias}): forbidden workspace dependency")
            if name == "firered-gba" and child in PLATFORM_AGNOSTIC_CRATES:
                if spec.get("default-features", True):
                    errors.append(
                        f"firered-gba -> {child}: must set default-features = false to exclude host std/PCM/Studio bloat"
                    )
                bad_gba_feats = sorted(set(spec.get("features", [])) & FORBIDDEN_GBA_DEPENDENCY_FEATURES)
                if bad_gba_feats:
                    errors.append(
                        f"firered-gba -> {child}: forbidden host/Studio features enabled on bare-metal target: {', '.join(bad_gba_feats)}"
                    )
        dependencies[name] = records
    if len(engine_revisions) > 1:
        errors.append("dotzuki dependencies must share one upstream revision")
    for feature in sorted(default_click_features(manifests, dependencies)):
        errors.append(f"{feature}: default build enables click-navigation")
    for filename, limit in FACADE_LIMITS.items():
        path = root / "crates/firered-app/src" / filename
        if not path.is_file():
            errors.append(f"missing compatibility facade: {path.relative_to(root)}")
            continue
        content = path.read_bytes()
        lines = len(content.splitlines())
        if lines > limit:
            if hashlib.sha256(content).hexdigest() == LEGACY_FACADES.get(filename):
                if notes is not None:
                    notes.append(f"{filename}: unchanged pre-split baseline; split not yet in this tree")
            else:
                errors.append(f"{filename}: {lines} lines exceeds {limit}; move implementation to its owner")
        facade_text = content.decode("utf-8", errors="replace")
        stem = Path(filename).stem
        for match in FACADE_MOD_PATH_RE.finditer(facade_text):
            cfg, rel, mod_name = match.group(1), match.group(2), match.group(3)
            if "test" not in cfg:
                errors.append(
                    f"{filename}: non-test #[path = \"{rel}\"] on mod {mod_name}; "
                    f"place production module at {stem}/{mod_name}.rs"
                )
    gba_ppu_path = root / "crates/firered-app/src/gba_ppu.rs"
    if gba_ppu_path.is_file():
        ppu_text = gba_ppu_path.read_text(encoding="utf-8", errors="replace")
        if GBA_PPU_GLOBAL_STATE_RE.search(ppu_text):
            errors.append(
                "gba_ppu.rs: global mutable/synchronized static state is forbidden; "
                "keep PPU dirty tracking instance-owned"
            )
    for rel_path, struct_name, limit in STRUCT_FIELD_LIMITS:
        state_path = root / rel_path
        if not state_path.is_file():
            continue
        count = count_struct_fields(state_path.read_text(encoding="utf-8", errors="replace"), struct_name)
        if count is not None and count > limit:
            errors.append(
                f"{rel_path}: {struct_name} has {count} top-level fields (limit {limit}); "
                "group cohesive domain state into owned subsystems"
            )
    tools_dir = root / "tools"
    if tools_dir.is_dir():
        flat_tools = [p.name for p in tools_dir.iterdir() if p.is_file() and not p.name.startswith(".")]
        if len(flat_tools) > TOOLS_TOP_LEVEL_FILE_LIMIT:
            errors.append(
                f"tools/: {len(flat_tools)} top-level files exceeds {TOOLS_TOP_LEVEL_FILE_LIMIT}; "
                "place internal modules/checks/tests under tools/{{studio,checks,tests}}/"
            )
    for crate_name, crate_dir in sorted(directories.items()):
        src_dir = crate_dir / "src"
        if not src_dir.is_dir():
            continue
        for rs_file in sorted(src_dir.rglob("*.rs")):
            text = rs_file.read_text(encoding="utf-8", errors="replace")
            for match in EXTERNAL_RS_MOUNT_RE.finditer(text):
                rel = match.group(1) or match.group(2)
                if rel is not None:
                    resolved = (rs_file.parent / rel).resolve()
                else:
                    resolved = (crate_dir / match.group(3).lstrip("/")).resolve()
                if not resolved.is_relative_to(crate_dir):
                    errors.append(
                        f"{rs_file.relative_to(root)}: mounts external Rust source ({match.group(0)}); "
                        f"move implementation/tests into {crate_name}/src/"
                    )
    return errors


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1],
                        help="firered workspace directory (defaults to this checkout)")
    args = parser.parse_args()
    notes = []
    try:
        errors = check(args.root, notes=notes)
    except (OSError, KeyError, ValueError) as error:
        errors = [f"cannot inspect workspace: {error}"]
    if errors:
        for error in errors:
            print(f"FAIL: {error}")
        return 1
    for note in notes:
        print(f"NOTE: {note}")
    print("PASS: workspace/engine dependencies, default controls, facade limits / frozen predecessors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
