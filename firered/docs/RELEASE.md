# 游戏 Release

仓库的 [Release 工作流](../../.github/workflows/release.yml) 构建同一提交的七个平台。桌面版启用音频，构建时用无窗口模式分别运行标题画面和真新镇移动检查。

| 平台 | 可下载产物 | 使用方式 |
| --- | --- | --- |
| Linux x86_64 | `firered-linux-x64.tar.gz` | 解压并运行 `./firered-app`，构建环境为 Ubuntu 24.04 |
| Windows x64 | `firered-windows-x64.zip` | 解压并运行 `firered-app.exe` |
| macOS Apple Silicon | `firered-macos-arm64.zip` | 解压得到 `FireRed.app`，使用 ad hoc 签名，未公证 |
| Web | `firered-web.zip` | 解压到静态 HTTP 服务器根目录或子目录，打开 `index.html` |
| Android ARM64、x86_64 | `firered-android-debug.apk`、`firered-android-unsigned.aab` | APK 使用构建机的调试签名，可试装。发布 AAB 需要上传密钥签名 |
| iOS ARM64 | `firered-ios-arm64-unsigned.ipa`、`firered-ios-simulator-arm64.zip` | 真机 IPA 需要证书与描述文件。模拟器包解压后可用 `xcrun simctl install booted FireRed.app` 安装 |
| HarmonyOS ARM64 | `firered-harmonyos-arm64-unsigned.hap` | 原生 HAP，HarmonyOS 5.1 / API 18 起，安装前需签名 |

## 手动构建与正式发布

在 GitHub 的 **Actions → Release → Run workflow** 选择分支或标签即可验证打包。也可运行：

```sh
gh workflow run release.yml --ref main
```

七个平台都成功后，汇总任务检查九个文件并生成 `SHA256SUMS`。手动运行的产物在该次运行的 Artifacts 中保留三天。下载并解开各平台的 Actions 归档后，可在同一目录执行 `sha256sum -c SHA256SUMS`。

推送 `v` 开头的版本标签会发布 GitHub Release。工作流先上传到草稿，通过文件校验后公开该版本。上传中断时可重跑失败任务以补全草稿。如果该版本已经公开，工作流会检查原有附件是否齐全，缺件时报告文件名。网页包随版本提供下载，正式 Pages 站点沿用独立部署命令。

## 在本机构建单个平台

从仓库根目录运行，要求 Python 3.11 或更高版本。与 CI 一致的工具链版本和安装步骤见工作流，移动端工具环境也可使用[移动构建文档](mobile-build.md)中的本地配置。

```sh
python3 firered/scripts/release.py linux
python3 firered/scripts/release.py harmonyos
```

平台参数可选 `linux`、`windows`、`macos`、`web`、`android`、`ios`、`harmonyos`。Windows 使用 x64 MSVC，两个 Apple 平台使用带 Xcode 的 Apple Silicon Mac，其他任务使用 Linux x86_64。输出目录默认为仓库内的 `tmp/release/`，可用 `--output` 指定。在收齐七个平台的文件后，运行 `python3 firered/scripts/release.py checksums` 生成完整校验清单。
