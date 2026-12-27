# 游戏 Release

仓库的 [Release 工作流](../../.github/workflows/release.yml) 由 [release.py](../scripts/release.py) 驱动，统一校验五处平台清单版本号与 [CHANGELOG.md](../../CHANGELOG.md)，并从同一提交构建七个现代平台的九份安装包与 `SHA256SUMS` 校验清单。桌面版启用音频，构建时用无窗口模式分别运行标题画面和真新镇移动检查。

| 平台 | 可下载产物 | 使用方式与签名状态 |
| --- | --- | --- |
| Linux x86_64 | `firered-linux-x64.tar.gz` | 解压并运行 `./firered-app`，构建环境为 Ubuntu 24.04 |
| Windows x64 | `firered-windows-x64.zip` | 解压并运行 `firered-app.exe` |
| macOS Apple Silicon | `firered-macos-arm64.zip` | 解压得到 `FireRed.app`，使用 ad hoc 签名，未公证 |
| Web | `firered-web.zip` | 解压到静态 HTTP 服务器根目录或子目录，打开 `index.html` |
| Android ARM64、x86_64 | `firered-android-debug.apk`、`firered-android-unsigned.aab` | APK 使用构建机的调试签名，可试装；发布 AAB 需要上传密钥签名 |
| iOS ARM64 | `firered-ios-arm64-unsigned.ipa`、`firered-ios-simulator-arm64.zip` | 真机 IPA 需要证书与描述文件；模拟器包解压后可用 `xcrun simctl install booted FireRed.app` 安装 |
| HarmonyOS ARM64 | `firered-harmonyos-arm64-unsigned.hap` | 原生 HAP，HarmonyOS 5.1 / API 18 起，安装前需签名 |

> 裸机 GBA 卡带镜像（`firered-gba.gba`）可在检出对应标签后通过 `./firered/crates/firered-gba/build.sh release` 构建，详见 [GBA 真机运行说明](GBA_HARDWARE_FEASIBILITY.md)。

## 版本号单一对齐与发版流程

项目版本号同步维护在以下五处清单中，并由 CI 与发版工作流自动门禁校验：

- `firered/Cargo.toml`（`[workspace.package].version`）
- `firered/crates/firered-gba/Cargo.toml`（`[package].version`）
- `firered/mobile/android/app/build.gradle`（`versionName` / `versionCode`）
- `firered/mobile/harmony/AppScope/app.json5`（`versionName` / `versionCode`）
- `firered/mobile/ios/FireRed/Info.plist`（`CFBundleShortVersionString` / `CFBundleVersion`）

发布新版本（例如 `v0.2.0`）的标准步骤：

```sh
# 1. 一键同步更新五处版本号与移动端整数构建号（默认在当前 build code 上 +1）
python3 firered/scripts/release.py bump 0.2.0

# 2. 在根目录 CHANGELOG.md 增补 "## [0.2.0] - YYYY-MM-DD" 章节，随后本地自检标签与发布说明渲染
python3 firered/scripts/release.py check-version --tag v0.2.0
python3 firered/scripts/release.py notes --tag v0.2.0

# 3. 提交版本变更并推送到 main（可选：先跑一次 workflow_dispatch 预演打包）
git add CHANGELOG.md firered/Cargo.toml firered/crates/firered-gba/Cargo.toml \
  firered/mobile/android/app/build.gradle firered/mobile/harmony/AppScope/app.json5 \
  firered/mobile/ios/FireRed/Info.plist
git commit -m "chore(release): prepare v0.2.0"
git push origin main

# 4. 创建附注标签并推送，自动触发 GitHub Actions 七平台构建、SHA256 校验与正式 Release 发布
git tag -a v0.2.0 -m "open-pokefirered v0.2.0"
git push origin v0.2.0
```

## 手动预演与完整性校验

在 GitHub 的 **Actions → Release → Run workflow** 选择分支或运行以下命令，可在不创建公开 Release 的情况下预演全平台打包：

```sh
gh workflow run release.yml --ref main
```

七个平台都成功后，`verify` 任务校验九份产物并生成 `SHA256SUMS`。推送 `v*` 标签时，`publish` 任务先提取 `CHANGELOG.md` 中对应版本的说明建立草稿 Release，上传全部九份安装包与 `SHA256SUMS` 并完成校验后才公开版本；若中途网络中断，可重跑失败任务自动补全草稿。

用户下载任意平台的安装包与 `SHA256SUMS` 后，可在同一目录校验完整性：

```sh
sha256sum --ignore-missing --check SHA256SUMS
```

Web 下载包和 Pages 发布都要先通过[静音 Chromium 音频检查](../crates/firered-web/README.md#游戏声音)。
Web ZIP 包含压缩的 WASM 和全部按需加载的音乐文件。解压时保留子目录结构即可在本地静态服务器运行。
正式 GitHub Pages 在线试玩站点仍由 `make -C firered/crates/firered-web deploy` 独立管理。

## 在本机构建单个平台

从仓库根目录运行（要求 Python 3.11+，首次构建前先执行 `python3 -B firered/scripts/sync_assets.py --clone --missing-only` 同步资源；移动端 SDK 配置见[移动构建文档](mobile-build.md)）：

```sh
python3 firered/scripts/release.py linux
python3 firered/scripts/release.py harmonyos
```

平台参数可选 `linux`、`windows`、`macos`、`web`、`android`、`ios`、`harmonyos`。Windows 需在 x64 MSVC 环境运行，`macos` 与 `ios` 需在配备 Xcode 的 Apple Silicon Mac 上运行，其余目标可在 Linux x86_64 上构建。输出目录默认为 `tmp/release/`，可通过 `--output` 指定；收齐七个平台产物后执行 `python3 firered/scripts/release.py checksums` 生成完整校验清单。
