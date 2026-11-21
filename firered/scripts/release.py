#!/usr/bin/env python3
"""Build the downloadable FireRed packages, or verify a complete release directory."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import plistlib
import shutil
import struct
import subprocess
import sys
import tarfile
import tempfile
import tomllib
from zipfile import ZIP_DEFLATED, ZipFile


GAME = Path(__file__).resolve().parents[1]
TMP = GAME.parent / "tmp"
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
        version = tomllib.loads((GAME / "Cargo.toml").read_text())["workspace"]["package"]["version"]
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
            if path.is_file():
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("platform", choices=[*ASSETS, "checksums"])
    parser.add_argument("--output", type=Path, help="package output or directory to checksum")
    args = parser.parse_args()
    output = (args.output or TMP / "release").resolve()
    if args.platform == "checksums":
        checksums(output)
        return
    TMP.mkdir(exist_ok=True)
    output.mkdir(parents=True, exist_ok=True)
    with (tempfile.TemporaryDirectory(prefix=f"release-{args.platform}-", dir=TMP) as scratch,
          tempfile.TemporaryDirectory(prefix=".packages-", dir=output) as staging):
        work = Path(scratch)
        os.environ.update(TMPDIR=scratch, TMP=scratch, TEMP=scratch)
        # JVM-based packaging tools use java.io.tmpdir independently of TMPDIR.
        if args.platform in ("android", "harmonyos"):
            os.environ["JAVA_TOOL_OPTIONS"] = os.environ.get("JAVA_TOOL_OPTIONS", "") + f' "-Djava.io.tmpdir={scratch}"'
        stage = Path(staging)
        if args.platform in HOSTS:
            desktop(args.platform, work, stage)
        elif args.platform == "ios":
            ios(work, stage)
        else:
            {"android": android, "harmonyos": harmonyos, "web": web}[args.platform](stage)
        for name in ASSETS[args.platform]:
            (stage / name).replace(output / name)
            print(output / name)


if __name__ == "__main__":
    main()
