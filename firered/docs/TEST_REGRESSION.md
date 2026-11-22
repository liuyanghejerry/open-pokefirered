# 火红回归测试

在 `firered/` 运行下列命令。输出目录使用仓库根目录下的 `tmp/`。实玩和原版比对使用存档副本，静音运行。内容与实玩驱动需要新的输出目录。[调试协议](DEBUG_PROTOCOL.md) · [关都与七岛用例](playthrough-cases/README.md)

```bash
mkdir -p ../tmp
export SDL_AUDIODRIVER=dummy
export TMPDIR="$(cd ../tmp && pwd)"
work=$(mktemp -d "$TMPDIR/firered-regression.XXXXXXXX")
cargo build --locked --release -p firered-app --features debug-server
python3 -B tools/check_architecture.py
python3 -B scripts/content_regression.py --list
python3 -B scripts/content_regression.py --output "$work/content"
python3 -B scripts/playthrough_parallel.py --jobs 8 --plan scripts/playthrough-plan.json --output "$work/playthrough"
```

| 验证内容 | 入口与判定 |
| --- | --- |
| 游戏与数据 | `RUST_MIN_STACK=33554432 cargo test --locked --release -p firered-app --lib --features debug-server,studio-preview` 及 `cargo test --locked --release -p firered-data --lib --features studio-preview`。忽略项和失败项单独计数。 |
| 内容与实玩 | 内容驱动经 TCP 提交手柄输入，核对画面和游戏状态。用 `--only` 可复跑一个场景，`--calibrate` 故意改变预期以检验断言。连续路线用 `playthrough_frlg.py`，分段重放从检查点清单选择起点。 |
| 场地与战斗画面 | `python3 -B scripts/visual_oracle.py --rom "../assets/Pokemon - Fire Red.GBA" --scenes bedroom,map_banner --output "$work/visual"` 用 mGBA 和原版 ROM 对照 240×160 画面。需要已安装的无头驱动及游戏引用的零售 ROM。对滑动、淡变或音效等待另记录逐帧输入、任务和 VBlank，稳定帧只检验当帧。 |
| 数据与覆盖 | `scripts/verify_script_coverage.py`、`verify_trainers_data.py`、`verify_pokemon_data.py`、`verify_field_moves_table.py` 从数据和固定的原作源码交叉核对。 |
| 常规组合 | `bash scripts/battery.sh --quick --out "$work/battery"` 运行快速组合。去掉 `--quick` 运行常规组合，`--only` 选择阶段。原版画面阶段需要对应的 ROM、参考存档或已采样帧。 |

主线分段的依赖和地图操作见[游玩计划](../scripts/playthrough-plan.json)。逐用例结果见[执行报告](playthrough-cases/audit-2026-11-21.md)，尚需验证的行为见[复刻回归待办](RECREATION_TEST_TODO.md)。
