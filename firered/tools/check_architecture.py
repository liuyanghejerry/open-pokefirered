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
FACADE_LIMITS = {"game.rs": 600, "battle.rs": 900, "double_battle.rs": 600}
# Pre-split compatibility exceptions have all been retired once split in tree;
# kept as an empty mapping so fault-injection tests can still exercise the guard.
LEGACY_FACADES: dict[str, str] = {}
EXTERNAL_RS_MOUNT_RE = re.compile(
    r'(?:#\[path\s*=\s*"([^"]+\.rs)"\]|\binclude!\s*\(\s*"([^"]+\.rs)"\s*\)'
    r'|\binclude!\s*\(\s*concat!\s*\(\s*env!\("CARGO_MANIFEST_DIR"\)\s*,\s*"([^"]+\.rs)"\s*\)\s*\))'
)
DEPENDENCY_KINDS = ("dependencies", "build-dependencies", "dev-dependencies")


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
            if child in manifests and child not in ALLOWED_DEPENDENCIES.get(name, set()):
                errors.append(f"{name} -> {child} ({kind}, {alias}): forbidden workspace dependency")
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
