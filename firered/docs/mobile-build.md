# 移动平台构建检查

2026-10-11，在 Linux x86_64、Rust 1.99.0 上检查，基于提交
`4a02c76c`，工作分支 `build/mobile-platforms`。
检查不包含原工作树中尚未提交的 Studio 改动。2026-10-12 继续接入并测试原生移动端。

## dotzuki v0.10.0 控制器接入（2026-10-13）

当前工作树已将 Rust 依赖统一到 v0.10.0，并让 Android / HarmonyOS 使用官方
共享控制器的布局、多指归属、短按采样和持久化设置。新增 `mobile/ios/FireRed.xcodeproj`，
通过本地 `DotzukiTouch` Swift package 和 `firered-mobile` 静态库接入 iOS。
三端均在设置、后台及失焦时暂停/释放输入，保留 240×160 画面比例。
构建入口、上游来源和 iOS 使用步骤见 [mobile/README.md](../mobile/README.md)。

权限调整后，本次已通过完整共享控制器 ASan / UBSan / LeakSanitizer 测试、
Rust 移动端 ABI 测试、workspace 与 WebAssembly 编译检查。
Android ARM64 + x86_64 debug APK 构建、签名和动态库依赖检查通过；
HarmonyOS ARM64 的 Rust、N-API、ArkTS 和 HAP 打包及依赖检查通过（HAP 未签名）。
Android API 36 x86_64 只读模拟器已通过：原生库加载、标题画面、多指按键归属、
同帧短按 START 打开城都菜单、失焦/取消/尺寸变化释放、设置暂停与恢复、布局设置保存、
游戏切换、两个横屏方向及后台返回，并增加冷启动/返回截图中的控制器可见性断言。
模拟器多轮截图采样为 28–60 FPS，不作为性能基准。
原生 instrumentation 和截图保存在 `target/mobile-tests/`；测试脚本已适配新版 Canvas 控制器。
横屏截图检查发现并修正了宿主游戏切换按钮遮挡问题，Android 的 FireRed / Johto 入口移入齿轮设置；布局/安全区变化后安排下一帧重绘触控层。
最终包的 SHA-256 与验证范围见 `target/mobile-tests/controller-v0.10.0-validation.json`。

本机没有连接的鸿蒙设备，因此新版控制器尚未完成鸿蒙设备验收。
Linux 无 Xcode / Apple SDK，按用户选择，iOS 原生编译及设备验证留待 macOS 环境。

以下是旧控制器的历史构建和设备记录，不能作为本次升级的设备验收结果。

## 历史结果（2026-10-12）

原生移动端工程已加入 `mobile/android` 和 `mobile/harmony`。
两端通过 JNI / N-API 调用 `firered-mobile` 的同一份 Rust 游戏逻辑，
以原生 Bitmap / Canvas 显示 240×160 RGBA 帧缓冲；没有使用 WebView。

| 平台 | 构建 / 包检查 | 运行验证 |
| --- | --- | --- |
| Android ARM64 + x86_64，min API 23 | debug APK 成功；签名检查通过；ARM64 ELF 16KB 页对齐 | API 36 x86_64 模拟器通过；ARM64 真机未验证 |
| HarmonyOS 5.1 / API 18，ARM64 | Rust、C++ N-API、ArkTS 编译和 HAP 打包通过；动态库依赖检查通过 | 已签名安装；TLR-AL00 / API 23 真机通过标题、新游戏引导、城都、菜单、移动及后台返回检查 |
| OpenHarmony API 20 | 先前命令行 ELF 编译链接通过 | 未将 HarmonyOS HAP 结果视作 OpenHarmony 设备验证 |
| iOS ARM64 | 先前仍阻塞于 Xcode / Apple SDK | 本轮未继续 iOS |

### USB 真机连接与安装尝试（2026-10-12）

用户开启 USB 调试并授予本机 USB 接口访问权限后，HDC 状态为 `Connected`。
设备型号 `TLR-AL00`，架构 `aarch64`；系统参数返回
`OpenHarmony-6.1.0.115`，API 23。这些参数不等同于系统设置中展示的商业版本号。
最初未签名包安装被拒绝（`9568320 / no signature file`）。随后用户提供
华为调试证书和 Profile，已校验证书公钥匹配本地 CSR、Profile 包名为
`dev.firered.mobile` 且包含连接设备 UDID。使用 SDK 的 hap-sign-tool 完成
签名及代码签名，生成 `entry-default-signed.hap`，HDC 安装成功。

真机运行检查通过：标题渲染、START/A 进入新游戏控制说明、切换城都地图、
START 打开菜单、B 关闭、长按方向键移动、HOME 后返回。
后台返回前后 PID 均为 32309，画面保留移动后位置；截图显示约 56–57 FPS，
仅为检查点采样，不是性能基准。截图和进程日志在 `target/mobile-tests/harmony-*`。
未观察到 Rust panic、未捕获异常或游戏原生库加载失败；日志存在系统
`libtransform_interaction_ext.z.so` 缺失及主题资源警告，本轮未观察到影响上述功能。
尚未验证长期稳定性、音频、完整剧情和实际存档重启恢复。

签名材料统一保存到仓库外 `~/.local/share/firered-mobile/signing/dev.firered.mobile/`：
`debug.p12`、`debug.csr`、`debug.cer`、`debug.p7b` 及本地密码文件。
目录权限 0700，文件权限 0600；下载目录原件已按用户要求移入该目录。
密钥别名为 `firered-debug`，签名算法 `SHA256withECDSA`，最低兼容 API 18。
签名包仅供 Profile 授权设备调试使用。

### 复现应用构建与测试

在 `firered/` 下运行：

```bash
scripts/build-android-app.sh arm64-v8a x86_64
scripts/build-harmony-app.sh
source ~/.local/share/firered-mobile/android-env.sh
gradle -p mobile/android --no-daemon :app:assembleDebugAndroidTest
python3 scripts/test_android_mobile.py --serial emulator-5554
python3 scripts/audit_mobile_packages.py
```

测试脚本不负责启动模拟器；本机可先运行
`$ANDROID_HOME/emulator/emulator -avd firered-native-test -no-window -no-audio -no-snapshot -gpu swiftshader_indirect`。
首次构建前安装相应 Rust 目标；Android 无参数时只构建 ARM64，传入的 ABI
会加入 `jniLibs`，已构建的其他 ABI 不会自动删除。模拟器测试只操作显式指定的
`emulator-*`，安装包名为 `dev.firered.mobile`。测试用 AVD 是
`firered-native-test`（API 36 Google APIs x86_64，软件 GPU）。

产物：

- `mobile/android/app/build/outputs/apk/debug/app-debug.apk`：约 19 MB，开发用 debug 签名。
- `mobile/harmony/entry/build/default/outputs/default/entry-default-unsigned.hap`：约 58 MB，未签名。
- `target/mobile-tests/`：标题、城都、菜单、移动、恢复截图；`android-smoke.log`、
  `android-logcat.txt`、`package-audit.json`。

Android 自动化检查通过：原生库加载、标题、新游戏流程、切换城都、START 菜单、
方向键移动、HOME 后返回；前后台切换保持同一应用进程，最终进程日志没有
`FATAL EXCEPTION`、`UnsatisfiedLinkError` 或 Rust panic。
检查点采样为 55–60 FPS，软件渲染截图过程中也观察到短暂 40 FPS，尚非性能基准。
截图已目视检查，主角移动、菜单和画面比例正常。

包检查验证 Rust ABI 导出、同 ABI 所需库均入包、没有本机绝对路径写入
`DT_NEEDED`，也没有残留未解析的 `android_main`。
包检查只验证结构和依赖；HarmonyOS 实际加载结果另见上述真机测试。

共享原生接口测试 1 项、存档测试 2 项通过；默认桌面入口（含 debug-server）
和 Web wasm32 的 `cargo check` 通过。原有编译警告仍存在。

### 鸿蒙触控布局调整

根据真机反馈，将混排按键改为左侧十字方向键、右侧错位 A/B、底部 SELECT/START。
已重新构建、签名并覆盖安装到 TLR-AL00，检查方向键移动、START 菜单与 B 关闭；
最终截图为 `target/mobile-tests/harmony-controls-final.png`，SELECT 文字无裁切。
此次布局调整仅应用于鸿蒙端。

### 本轮修复

- 新增 `desktop` 特性（默认开启）隔离窗口后端；移动库关闭它，彻底去除
  Winit/NativeActivity 和 X11/Wayland。首次模拟器启动实际捕获到了
  `android_main` 缺失，修复后通过原生加载测试。
- Rust 游戏在独立 16 MB 栈线程执行，平台层负责计时、画面、触摸按键、
  前后台暂停与资源释放，短按输入锁存至下一游戏帧。
- 存档使用各应用 files 目录，线程局部路径不会改变进程 cwd；新增隔离测试。
- HarmonyOS 补齐清单、ArkTS 构建配置及 N-API 模块，修复 CMake 导入无 SONAME
  的 Rust 库时将本机路径写进 HAP 的问题。

### 仍未验证 / 未实现

- HarmonyOS 实际存档重启恢复、长时间运行和多点触控专项测试。
- Android ARM64 真机、完整剧情回归、移动端游戏内存档重启恢复、横屏与多点触控专项测试。
- 两端暂不接入音频。FireRed / Johto 顶部切换按钮会重建当前游戏；未保存进度会丢失。
- 这是可复现的原生测试入口，未做商店发布、正式签名或图形界面体验打磨。

## 已安装的依赖

- Rust 目标：`aarch64-linux-android`、`aarch64-unknown-linux-ohos`、`aarch64-apple-ios`。
- 使用已有的 `cargo-ndk 3.1.2`。
- Android NDK r30 / `30.0.16248370`，安装于
  `~/.local/share/firered-mobile/android-ndk-r30`。
- OpenHarmony 6.0 Release 下载包中的 native SDK `6.0.0.47` / API 20，安装于
  `~/.local/share/firered-mobile/ohos/linux/native`。
  该发布包内的 native 元数据标记为 `Beta1`，这里保留原始元数据。

NDK 来自 [Android 官方下载页](https://developer.android.com/ndk/downloads)，
下载文件 `android-ndk-r30-linux.zip` 的 SHA1 已核对为
`5107f898313790e449e87eee2183d9a20602dee9`。
OHOS 来自 [OpenHarmony 6.0 Release 下载说明](https://github.com/openharmony/docs/blob/master/en/release-notes/OpenHarmony-v6.0-release.md)
中的 `ohos-sdk-windows_linux-public.tar.gz`，已与同目录发布的 `.sha256` 校验一致。
首次检查时只解压了 Linux native SDK；当时未安装 ArkTS/Hvigor、Java/Gradle、Android 平台 SDK。
后续开发环境安装见下节。下载包保留于
`~/.local/share/firered-mobile/downloads/`。

## 后续安装：Android / 鸿蒙命令行开发环境

所有工具均安装于 `~/.local/share/firered-mobile/`，没有修改系统包、
shell 启动文件或现有 Node 24 安装。使用下面的脚本在当前终端启用所需环境：

```bash
# Android：JDK 21、Gradle、SDK、NDK、ADB、CMake
source ~/.local/share/firered-mobile/android-env.sh

# HarmonyOS 5.1 / API 18：JDK 17、配套 Node、Hvigor、ohpm、SDK、HDC
source ~/.local/share/firered-mobile/harmony-env.sh

# OpenHarmony 6.0 / API 20：另行选择 OpenHarmony SDK
source ~/.local/share/firered-mobile/ohos-env.sh
```

建议使用独立终端加载不同平台环境。`ohos-env.sh` 先加载 Hvigor/ohpm 等工具，
再将 `OHOS_SDK_HOME` 和 HDC 切换至 OpenHarmony SDK；尚未验证该工具版本与
OpenHarmony API 20 的完整 HAP 构建组合，项目接入时需检查匹配性。

已安装并验证：

| 环境 | 组件 |
| --- | --- |
| Android | Temurin JDK 21.0.12.1、Gradle 9.6.0、Command-line Tools 15859902、SDK API 36、Build Tools 36.0.0、Platform Tools 37.0.1、CMake 3.22.1、NDK r30 |
| HarmonyOS | Command Line Tools 5.1.0.840、SDK 5.1.0.125 / API 18、Temurin JDK 17.0.20.1、Node 18.20.1、Hvigor 5.18.5、ohpm 5.1.3、HDC 3.1.0e |
| OpenHarmony | SDK 6.0.0.47 / API 20 的 ets、js、native、toolchains、previewer 组件；HDC 3.2.0b、Restool 6.0.0.001、CMake 3.28.2 |

Android SDK 位于 `android-sdk/`，NDK 还以符号链接注册在
`android-sdk/ndk/30.0.16248370`。HarmonyOS 工具位于
`harmony-5.1/command-line-tools/`，OpenHarmony SDK 的版本目录为
`ohos-sdk/20`（指向原 `ohos/linux`，未复制或替换原 native SDK）。

来源与完整性：

- [Android 官方工具下载](https://developer.android.com/studio)：命令行工具 ZIP 已核对官方 SHA256。
- [Adoptium API](https://api.adoptium.net/)：JDK 17/21 下载包已核对 API 提供的 SHA256。
- [Gradle 官方分发](https://services.gradle.org/distributions/)：9.6.0 ZIP 已核对官方 SHA256。
- [华为云官方分发](https://repo.huaweicloud.com/harmonyos/ohpm/5.1.0/)：5.1.0.840 ZIP 已核对同目录 SHA256。
  华为新版下载接口要求登录，因此此次安装的是该公开分发版本，未声称为最新版。

验证结果：

- `java`、`gradle`、`sdkmanager`、`adb`、`aapt2`、`apksigner` 命令可运行。
- 独立 Android 空工程使用 AGP 9.4.0 / Gradle 9.6.0 完成 `assembleRelease`，
  42 个任务成功，生成未签名 APK；`aapt2 dump badging` 确认 compile/target SDK 36、min SDK 23。
  工程和产物在 `~/.local/share/firered-mobile/smoke/android/`，不属于游戏工程。
- `node`、`ohpm`、`hvigorw`、两套 `hdc`、OpenHarmony `restool` 和 CMake 版本检查通过。
- `ohpm ping` 成功连接官方依赖仓库。未创建签名身份，也未连接设备或运行模拟器。
- 安装阶段只验证了工具；后续原生 HAP 构建结果见本文顶部。

Android 安装、APK 验证日志位于 `downloads/android-sdk-install.log` 和
`downloads/android-smoke.log`。未安装 Android Studio / DevEco Studio 图形 IDE。后续原生测试另行安装了 Android 模拟器和 API 36 x86_64 镜像。

## 复现

```bash
rustup target add aarch64-linux-android aarch64-unknown-linux-ohos aarch64-apple-ios
# 没有 cargo-ndk 时安装：cargo install cargo-ndk --version 3.1.2 --locked
cd firered
scripts/mobile-build.sh android check
scripts/mobile-build.sh android build
scripts/mobile-build.sh ohos check
scripts/mobile-build.sh ohos build
# 以下在安装完整 Xcode 并选择开发者目录的 macOS 上运行：
scripts/mobile-build.sh ios check
scripts/mobile-build.sh ios build
```

可用 `ANDROID_NDK_HOME` 和 `OHOS_NATIVE_HOME` 覆盖 SDK 路径。
脚本不下载依赖工具、不修改全局 Cargo 配置；依赖版本由 `Cargo.lock` 锁定。
OHOS Clang wrapper 依据 [Rust 官方交叉编译说明](https://doc.rust-lang.org/rustc/platform-support/openharmony.html)
设置 target、sysroot 和 `__MUSL__`。

此次详细日志位于 `target/mobile-logs/`（构建产物，不入库）：
`android-check.log`、`android-build.log`、`ohos-build.log`、`ohos-relink.log`、
`ios-check.log`。直接尝试 iOS `cargo check` 时，即使提供 Clang，
`objc_exception` 的 C 构建仍报 `failed to find tool "xcrun"`。
单独检查 `firered-data` 也受其 GPU 渲染依赖影响，不能绕开 Apple SDK。

## 工作树与范围

改动留在 `/home/jerry/develop/open-pokefirered-mobile` 的
`build/mobile-platforms` 分支，尚未提交。原工作树的在途改动未带入、未修改。
没有部署网页、修改仓库存档或创建鸿蒙签名身份。
