## 改动说明

<!-- 简述本 PR 解决的问题、影响范围与设计思路 -->

## 关联 Issue

<!-- 例如：Closes #123 -->

## 合规与检查清单

- [ ] 未提交官方 ROM、受版权保护的游戏资产、签名密钥或本机绝对路径配置
- [ ] 未提交 `tmp/` 临时截图、日志或无关构建产物
- [ ] 修改符合模块边界（见 `firered/docs/ARCHITECTURE.md`），未向兼容入口堆积业务逻辑
- [ ] 已保留原作帧阶段、RNG 调用顺序与 `.sav` 存档兼容性（如不适用请说明）

## 验证方式

<!-- 贴出实际运行过的命令与结果，例如： -->
- `python3 -B firered/tools/check_architecture.py`:
- `cargo test --locked --manifest-path firered/Cargo.toml ...`:
- 其他回归 / 实玩说明：
