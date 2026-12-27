#!/usr/bin/env python3
"""Build downloadable FireRed release packages, manage release versions, and generate release notes."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import struct
import subprocess
import sys
import tarfile
import tempfile
import tomllib
from zipfile import ZIP_DEFLATED, ZipFile


GAME = Path(__file__).resolve().parents[1]
REPO = GAME.parent
TMP = REPO / "tmp"
SEMVER_RE = re.compile(r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-[0-9A-Za-z.-]+)?$")
ASSETS = {
    "linux": ("firered-linux-x64.tar.gz",),
    "windows": ("firered-windows-x64.zip",),
    "macos": ("firered-macos-arm64.zip",),
    "web": ("firered-web.zip",),
    "android": ("firered-android-debug.apk", "firered-android-unsigned.aab"),
    "harmonyos": ("firered-harmonyos-arm64-unsigned.hap",),
    "ios": ("firered-ios-arm64-unsigned.ipa", "firered-ios-simulator-arm64.zip"),
}
HOSTS = {
    "linux": "x86_64-unknown-linux-gnu",
    "windows": "x86_64-pc-windows-msvc",
    "macos": "aarch64-apple-darwin",
}


def run(*args, cwd=GAME):
    subprocess.run(args, cwd=cwd, check=True)


def normalize_tag(tag):
    raw = tag.strip()
    if raw.startswith("refs/tags/"):
        raw = raw[len("refs/tags/"):]
    if not raw.startswith("v"):
        raise ValueError(f"Release tag must start with 'v' (got {tag!r})")
    version = raw[1:]
    if not SEMVER_RE.match(version):
        raise ValueError(f"Release tag {raw!r} does not contain a valid semantic version")
    return raw, version


def manifest_paths(repo_root=REPO):
    firered = repo_root / "firered"
    return {
        "workspace_cargo": firered / "Cargo.toml",
        "gba_cargo": firered / "crates/firered-gba/Cargo.toml",
        "android_gradle": firered / "mobile/android/app/build.gradle",
        "harmony_app": firered / "mobile/harmony/AppScope/app.json5",
        "ios_plist": firered / "mobile/ios/FireRed/Info.plist",
        "changelog": repo_root / "CHANGELOG.md",
    }


def read_manifest_versions(repo_root=REPO):
    paths = manifest_paths(repo_root)
    ws_version = tomllib.loads(paths["workspace_cargo"].read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    gba_version = tomllib.loads(paths["gba_cargo"].read_text(encoding="utf-8"))["package"]["version"]

    gradle = paths["android_gradle"].read_text(encoding="utf-8")
    m_gradle_ver = re.search(r"\bversionName\s+['\"]([^'\"]+)['\"]", gradle)
    m_gradle_code = re.search(r"\bversionCode\s+(\d+)\b", gradle)
    if not m_gradle_ver or not m_gradle_code:
        raise ValueError(f"Could not parse versionName/versionCode in {paths['android_gradle']}")

    harmony = json.loads(paths["harmony_app"].read_text(encoding="utf-8"))["app"]
    harmony_ver = str(harmony["versionName"])
    harmony_code = int(harmony["versionCode"])

    with paths["ios_plist"].open("rb") as fp:
        plist = plistlib.load(fp)
    ios_ver = str(plist["CFBundleShortVersionString"])
    ios_code = int(plist["CFBundleVersion"])

    return {
        "versions": {
            "firered/Cargo.toml": ws_version,
            "firered/crates/firered-gba/Cargo.toml": gba_version,
            "firered/mobile/android/app/build.gradle": m_gradle_ver.group(1),
            "firered/mobile/harmony/AppScope/app.json5": harmony_ver,
            "firered/mobile/ios/FireRed/Info.plist": ios_ver,
        },
        "codes": {
            "firered/mobile/android/app/build.gradle": int(m_gradle_code.group(1)),
            "firered/mobile/harmony/AppScope/app.json5": harmony_code,
            "firered/mobile/ios/FireRed/Info.plist": ios_code,
        },
    }


def extract_changelog_section(changelog_text, version):
    pattern = re.compile(
        rf"^## \[{re.escape(version)}\](?:\s*-\s*[^\n]+)?\s*\n(.*?)(?=^## \[|\Z)",
        re.MULTILINE | re.DOTALL,
    )
    match = pattern.search(changelog_text)
    if not match:
        raise ValueError(f"CHANGELOG.md has no '## [{version}]' section")
    body = match.group(1).strip()
    if not body:
        raise ValueError(f"CHANGELOG.md section '## [{version}]' is empty")
    return body


def check_version_alignment(repo_root=REPO, tag=None):
    state = read_manifest_versions(repo_root)
    versions = state["versions"]
    unique_versions = set(versions.values())
    if len(unique_versions) != 1:
        details = ", ".join(f"{k}={v}" for k, v in sorted(versions.items()))
        raise ValueError(f"Version mismatch across manifests: {details}")
    version = next(iter(unique_versions))
    if not SEMVER_RE.match(version):
        raise ValueError(f"Manifest version {version!r} is not valid semver")

    codes = state["codes"]
    unique_codes = set(codes.values())
    if len(unique_codes) != 1:
        details = ", ".join(f"{k}={v}" for k, v in sorted(codes.items()))
        raise ValueError(f"Mobile build code mismatch across manifests: {details}")
    code = next(iter(unique_codes))
    if code < 1:
        raise ValueError(f"Mobile build code must be >= 1 (got {code})")

    if tag is not None:
        normalized_tag, tag_version = normalize_tag(tag)
        if tag_version != version:
            raise ValueError(
                f"Tag {normalized_tag!r} ({tag_version}) does not match manifest version {version!r}"
            )
        changelog_path = manifest_paths(repo_root)["changelog"]
        if not changelog_path.is_file():
            raise ValueError(f"Missing {changelog_path}")
        extract_changelog_section(changelog_path.read_text(encoding="utf-8"), version)
    return version, code


def bump_version(repo_root, new_version, new_code=None):
    if not SEMVER_RE.match(new_version):
        raise ValueError(f"Invalid semantic version: {new_version!r}")
    state = read_manifest_versions(repo_root)
    current_codes = set(state["codes"].values())
    default_next_code = max(current_codes) + 1
    code = int(new_code) if new_code is not None else default_next_code
    if code < 1:
        raise ValueError(f"Build code must be >= 1 (got {code})")

    paths = manifest_paths(repo_root)

    for key, section_header in (
        ("workspace_cargo", r"\[workspace\.package\]"),
        ("gba_cargo", r"\[package\]"),
    ):
        text = paths[key].read_text(encoding="utf-8")
        updated, count = re.subn(
            rf"({section_header}[\s\S]*?\nversion\s*=\s*\")([^\"]+)(\")",
            rf"\g<1>{new_version}\3",
            text,
            count=1,
        )
        if count != 1:
            raise ValueError(f"Failed to update version in {paths[key]}")
        paths[key].write_text(updated, encoding="utf-8")

    gradle = paths["android_gradle"].read_text(encoding="utf-8")
    gradle, c1 = re.subn(r"(\bversionCode\s+)\d+\b", rf"\g<1>{code}", gradle, count=1)
    gradle, c2 = re.subn(
        r"(\bversionName\s+['\"])([^'\"]+)(['\"])",
        rf"\g<1>{new_version}\3",
        gradle,
        count=1,
    )
    if c1 != 1 or c2 != 1:
        raise ValueError(f"Failed to update version in {paths['android_gradle']}")
    paths["android_gradle"].write_text(gradle, encoding="utf-8")

    harmony_data = json.loads(paths["harmony_app"].read_text(encoding="utf-8"))
    harmony_data["app"]["versionCode"] = code
    harmony_data["app"]["versionName"] = new_version
    paths["harmony_app"].write_text(json.dumps(harmony_data, indent=2) + "\n", encoding="utf-8")

    with paths["ios_plist"].open("rb") as fp:
        plist = plistlib.load(fp)
    plist["CFBundleShortVersionString"] = new_version
    plist["CFBundleVersion"] = str(code)
    with paths["ios_plist"].open("wb") as fp:
        plistlib.dump(plist, fp, sort_keys=False)

    return check_version_alignment(repo_root)


def extract_release_notes(repo_root=REPO, tag=None):
    if tag is None:
        version, _ = check_version_alignment(repo_root)
        normalized_tag = f"v{version}"
    else:
        normalized_tag, version = normalize_tag(tag)
        check_version_alignment(repo_root, normalized_tag)

    changelog_text = manifest_paths(repo_root)["changelog"].read_text(encoding="utf-8")
    body = extract_changelog_section(changelog_text, version)
    footer = f"""

---

### Downloadable Release Packages ({normalized_tag})

| Platform | Package(s) | Usage & Signing Notes |
| --- | --- | --- |
| **Linux (`x86_64`)** | `firered-linux-x64.tar.gz` | Extract and run `./firered-app` (built on Ubuntu 24.04 with native audio enabled) |
| **Windows (`x64`)** | `firered-windows-x64.zip` | Extract and run `firered-app.exe` |
| **macOS (`Apple Silicon`)** | `firered-macos-arm64.zip` | Extract `FireRed.app` (`arm64`, ad-hoc signed, not notarized) |
| **Web (Static WASM SPA)** | `firered-web.zip` | Serve over any static HTTP server and open `index.html`, or play live at <https://liuyanghejerry.github.io/open-pokefirered/> |
| **Android (`arm64-v8a`, `x86_64`)** | `firered-android-debug.apk`, `firered-android-unsigned.aab` | Debug-signed APK installs directly for testing; AAB is unsigned for custom release keystore signing |
| **iOS (`arm64` Device & Sim)** | `firered-ios-arm64-unsigned.ipa`, `firered-ios-simulator-arm64.zip` | Device IPA requires your signing certificate/profile; Simulator app installs via `xcrun simctl install booted FireRed.app` |
| **HarmonyOS (`arm64`)** | `firered-harmonyos-arm64-unsigned.hap` | Native HAP for HarmonyOS 5.1 / API 18+, requires signing before device installation |

> **Bare-Metal GBA Cartridge (`thumbv4t-none-eabi`)**: Build `firered-gba.gba` (`31.98 MiB`) locally from this tag via `./firered/crates/firered-gba/build.sh release` (see [`GBA_HARDWARE_FEASIBILITY.md`](https://github.com/liuyanghejerry/open-pokefirered/blob/{normalized_tag}/firered/docs/GBA_HARDWARE_FEASIBILITY.md)).

### Checksum Verification

Download `SHA256SUMS` alongside any release archive(s) and verify integrity:

```sh
sha256sum --ignore-missing --check SHA256SUMS
```

### License & Notice

Original source code and tooling are licensed under **GPL-3.0-or-later** (`LICENSE`). Pokémon and all associated trademarks, names, characters, music, and game data remain the property of Nintendo, GAME FREAK, Creatures Inc., and The Pokémon Company (`NOTICE`).
"""
    return body + footer


def smoke_desktop(binary, work):
    for scene, options in [
        ("title", ["--title", "--frames", "480"]),
        ("pallet", ["--map", "PalletTown", "--hold", "right", "--frames", "60"]),
    ]:
        screenshot = work / f"{scene}.png"
        run(binary, *options, "--screenshot", screenshot, cwd=work)
        data = screenshot.read_bytes()
        if data[:8] != b"\x89PNG\r\n\x1a\n" or struct.unpack(">II", data[16:24]) != (240, 160):
            raise ValueError(f"Invalid {scene} screenshot")


def apple_zip(source, destination):
    run("ditto", "-c", "-k", "--keepParent", source, destination)


def desktop(platform, work, stage):
    target = HOSTS[platform]
    rust = subprocess.check_output(["rustc", "-vV"], text=True).splitlines()
    if f"host: {target}" not in rust:
        raise ValueError(f"The {platform} release requires a native {target} Rust toolchain")
    run("cargo", "build", "--locked", "--release", "-p", "firered-app", "--bin", "firered-app",
        "--features", "audio", "--target", target, "--target-dir", "target")
    binary = GAME / "target" / target / "release" / ("firered-app.exe" if platform == "windows" else "firered-app")
    smoke_desktop(binary, work)
    archive = stage / ASSETS[platform][0]
    if platform == "linux":
        with tarfile.open(archive, "w:gz") as tar:
            tar.add(binary, arcname=binary.name)
    elif platform == "windows":
        with ZipFile(archive, "w", ZIP_DEFLATED) as packed:
            packed.write(binary, binary.name)
    else:
        app = work / "FireRed.app"
        executable = app / "Contents/MacOS" / binary.name
        executable.parent.mkdir(parents=True)
        shutil.copy2(binary, executable)
        version = tomllib.loads((GAME / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
        with (app / "Contents/Info.plist").open("wb") as info:
            plistlib.dump({"CFBundleName": "FireRed", "CFBundleExecutable": binary.name,
                           "CFBundleIdentifier": "dev.firered.desktop", "CFBundlePackageType": "APPL",
                           "CFBundleVersion": version, "CFBundleShortVersionString": version,
                           "CFBundleInfoDictionaryVersion": "6.0", "NSHighResolutionCapable": True}, info)
        run("codesign", "--force", "--sign", "-", "--timestamp=none", app)
        run("codesign", "--verify", "--strict", app)
        apple_zip(app, archive)


def ios(work, stage):
    for sdk, destination, filename in zip(("iphoneos", "iphonesimulator"),
                                          ("iOS", "iOS Simulator"), ASSETS["ios"]):
        derived = work / sdk
        signing = ["CODE_SIGNING_ALLOWED=NO"] if sdk == "iphoneos" else ["CODE_SIGN_IDENTITY=-"]
        run("xcodebuild", "-project", "mobile/ios/FireRed.xcodeproj", "-scheme", "FireRed",
            "-configuration", "Release", "-destination", f"generic/platform={destination}",
            "-derivedDataPath", derived, "ARCHS=arm64", "ONLY_ACTIVE_ARCH=YES", *signing, "build")
        app = derived / f"Build/Products/Release-{sdk}/FireRed.app"
        with (app / "Info.plist").open("rb") as info:
            bundle = plistlib.load(info)
        if bundle["CFBundleIdentifier"] != "dev.firered.mobile" or bundle["DTPlatformName"] != sdk:
            raise ValueError(f"Unexpected iOS bundle in {app}")
        run("xcrun", "lipo", app / bundle["CFBundleExecutable"], "-verify_arch", "arm64")
        if sdk == "iphoneos":
            payload = work / "Payload"
            payload.mkdir()
            run("ditto", app, payload / app.name)
            apple_zip(payload, stage / filename)
        else:
            apple_zip(app, stage / filename)


def audit(*packages):
    run(sys.executable, GAME / "scripts/audit_mobile_packages.py", *packages)


def android(stage):
    abis = ("arm64-v8a", "x86_64")
    run("bash", "scripts/build-android-app.sh", "--release", *abis)
    outputs = GAME / "mobile/android/app/build/outputs"
    apk, aab = outputs / "apk/debug/app-debug.apk", outputs / "bundle/release/app-release.aab"
    for package, prefix, manifest in [(apk, "lib", "AndroidManifest.xml"),
                                      (aab, "base/lib", "base/manifest/AndroidManifest.xml")]:
        with ZipFile(package) as packed:
            for name in [manifest, *(f"{prefix}/{abi}/lib{lib}.so"
                                     for abi in abis for lib in ("firered_mobile", "firered_jni"))]:
                if not packed.getinfo(name).file_size:
                    raise ValueError(f"Empty {name} in {package}")
    audit(apk, aab)
    for source, name in zip((apk, aab), ASSETS["android"]):
        shutil.copyfile(source, stage / name)


def harmonyos(stage):
    run("bash", "scripts/build-harmony-app.sh", "--release")
    hap = GAME / "mobile/harmony/entry/build/default/outputs/default/entry-default-unsigned.hap"
    with ZipFile(hap) as packed:
        app = json.loads(packed.read("module.json"))["app"]
        if app["buildMode"] != "release" or app["bundleName"] != "dev.firered.mobile":
            raise ValueError(f"Unexpected HarmonyOS application: {app}")
        for name in ("ets/modules.abc", "libs/arm64-v8a/libfirered.so", "libs/arm64-v8a/libfirered_mobile.so"):
            if not packed.getinfo(name).file_size:
                raise ValueError(f"Empty {name} in {hap}")
    audit(hap)
    shutil.copyfile(hap, stage / ASSETS["harmonyos"][0])


def web(stage):
    crate = GAME / "crates/firered-web"
    run("make", "deploy-check", cwd=crate)
    pkg = crate / "web/pkg"
    with ZipFile(stage / ASSETS["web"][0], "w", ZIP_DEFLATED) as packed:
        for path in sorted(pkg.rglob("*")):
            # Studio alone uses the raw module. The standalone game loads
            # the gzip copy and all of its local resources.
            if path.is_file() and path != pkg / "firered_web_bg.wasm":
                packed.write(path, path.relative_to(pkg))


def checksums(directory):
    expected = {name for names in ASSETS.values() for name in names}
    actual = {path.name for path in directory.iterdir()} - {"SHA256SUMS"}
    if actual != expected:
        raise ValueError(f"Missing {sorted(expected - actual)}, unexpected {sorted(actual - expected)}")
    lines = []
    for name in sorted(expected):
        asset = directory / name
        if not asset.is_file() or not asset.stat().st_size:
            raise ValueError(f"Empty or invalid asset: {name}")
        with asset.open("rb") as data:
            lines.append(f"{hashlib.file_digest(data, 'sha256').hexdigest()}  {name}\n")
    (directory / "SHA256SUMS").write_bytes("".join(lines).encode("ascii"))


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    choices = [*ASSETS, "checksums", "check-version", "bump", "notes"]
    parser.add_argument("action", choices=choices)
    parser.add_argument("value", nargs="?", help="target semantic version for 'bump' (e.g. 0.2.0)")
    parser.add_argument("--tag", help="release tag to validate or render notes for (e.g. v0.1.0)")
    parser.add_argument("--code", type=int, help="explicit integer build code for 'bump'")
    parser.add_argument("--output", type=Path, help="package directory, checksum directory, or notes output file")
    args = parser.parse_args(argv)

    if args.action == "check-version":
        version, code = check_version_alignment(REPO, args.tag)
        suffix = f" (tag {normalize_tag(args.tag)[0]} + CHANGELOG verified)" if args.tag else ""
        print(f"OK: version={version} build_code={code}{suffix}")
        return

    if args.action == "bump":
        if not args.value:
            parser.error("'bump' requires a semantic version argument (e.g. release.py bump 0.2.0)")
        version, code = bump_version(REPO, args.value, args.code)
        print(f"Updated all release manifests to version={version} build_code={code}")
        return

    if args.action == "notes":
        notes = extract_release_notes(REPO, args.tag)
        if args.output:
            args.output.parent.mkdir(parents=True, exist_ok=True)
            args.output.write_text(notes, encoding="utf-8")
            print(f"Wrote release notes -> {args.output}")
        else:
            sys.stdout.write(notes)
        return

    output = (args.output or TMP / "release").resolve()
    if args.action == "checksums":
        checksums(output)
        return

    check_version_alignment(REPO, args.tag)
    platform = args.action
    TMP.mkdir(exist_ok=True)
    output.mkdir(parents=True, exist_ok=True)
    with (tempfile.TemporaryDirectory(prefix=f"release-{platform}-", dir=TMP) as scratch,
          tempfile.TemporaryDirectory(prefix=".packages-", dir=output) as staging):
        work = Path(scratch)
        os.environ.update(TMPDIR=scratch, TMP=scratch, TEMP=scratch)
        # JVM-based packaging tools use java.io.tmpdir independently of TMPDIR.
        if platform in ("android", "harmonyos"):
            os.environ["JAVA_TOOL_OPTIONS"] = os.environ.get("JAVA_TOOL_OPTIONS", "") + f' "-Djava.io.tmpdir={scratch}"'
        stage = Path(staging)
        if platform in HOSTS:
            desktop(platform, work, stage)
        elif platform == "ios":
            ios(work, stage)
        else:
            {"android": android, "harmonyos": harmonyos, "web": web}[platform](stage)
        for name in ASSETS[platform]:
            (stage / name).replace(output / name)
            print(output / name)


if __name__ == "__main__":
    main()
