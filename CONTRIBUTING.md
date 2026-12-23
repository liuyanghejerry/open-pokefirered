# 参与贡献 / Contributing

感谢你对 **open-pokefirered** 的关注！无论是修复一个剧情分支、校准一帧动画、补充回归用例，还是改进跨平台体验，都非常欢迎。

## 许可证与知识产权说明

向本仓库提交贡献，即表示你同意你的原创代码与文档以 **[GPL-3.0-or-later](LICENSE)** 协议发布。

请**不要**向仓库提交以下内容：
- 官方 GBA ROM 文件或受版权保护的提取游戏资产（如 BGM、SFX、官方精灵图、图块等）；
- 个人签名证书、密码、API 密钥或本机绝对路径配置。

第三方署名与商业 IP 排除声明详见 [NOTICE](NOTICE)。

## 环境准备

- **Rust**：workspace 使用 `1.99.0`（见 [firered/rust-toolchain.toml](firered/rust-toolchain.toml)）
- **Python**：3.11+（需要 `Pillow`）
- **Linux 原生音频构建依赖**（可选）：`libasound2-dev`、`libudev-dev`、`pkg-config`

### 首次拉取官方衍生资源

仓库不托管已验证可从社区 `pret/pokefirered` 自动再生的官方资源。首次构建或运行测试前，请执行：

```bash
python3 -m pip install Pillow
python3 -B firered/scripts/sync_assets.py --clone --missing-only
```

如果你本机已有 `pret/pokefirered` checkout，可以传入 `--ref /path/to/pokefirered` 或设置环境变量 `POKEFIRERED_DIR`。

## 本地运行与常用检查

```bash
# 桌面版（默认静音，不打开音频设备）
cargo run --locked --manifest-path firered/Cargo.toml -p firered-app

# 架构边界检查（无需构建 Rust）
python3 -B firered/tools/check_architecture.py
python3 -B firered/tools/test_check_architecture.py

# 核心单元测试
cargo test --locked --manifest-path firered/Cargo.toml -p firered-data --lib
cargo test --locked --manifest-path firered/Cargo.toml -p firered-app --lib

# BDD 验收回归
python3 -B firered/scripts/bdd.py

# 本地 Web 预览（需要 wasm32-unknown-unknown 与 wasm-bindgen-cli 0.2.114）
make -C firered/crates/firered-web serve
```

更多测试入口与模块边界请阅读：
- [模块设计](firered/docs/ARCHITECTURE.md)
- [测试与回归导航](firered/docs/TEST_REGRESSION.md)
- [项目开发约定](AGENTS.md)

## 提交 Pull Request

1. 改动前先定位现有功能所有者，保持模块边界清晰，避免向 `game.rs` / `battle.rs` / `double_battle.rs` 兼容入口堆积新业务逻辑。
2. 保留原作帧阶段、输入锁快照、RNG 调用顺序与 `.sav` 存档兼容性。
3. 使用临时目录 `tmp/` 存放本地截图、日志与存档副本，不要提交临时产物。
4. 在 PR 描述中写明：问题原因、验证方式（实玩/测试命令与结果），以及是否影响存档或跨平台行为。
