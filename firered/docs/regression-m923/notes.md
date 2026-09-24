# M923 — 把「release 下静默回绕」那一类扫一遍：新增 `FRLG_PROFILE=checked` 档位

日期：2026-09-24。M922 修的是用户在 `cargo run` 里撞到的 `attempt to subtract with
overflow`：debug 下崩、**release 下静默回绕**（每帧 688 px 的错色），而电池跑的是
release，所以两条都照不到。这一片把这一类变成可重复的扫描，并先扫了一遍。

## 1. 做法：一个新档位 + 一个环境变量

* `Cargo.toml`：[`profile.checked`] 继承 release、打开 `overflow-checks`；
* `scripts/frlg.py`：`PROFILE = os.environ.get("FRLG_PROFILE", "release")`，
  `BIN = target/<PROFILE>/firered-app`，`ensure_binary()` 用
  `cargo build --profile <PROFILE> --features debug-server`；
* `scripts/move_animation_differential.py` 的审计二进制也跟着这个档位（它自己那份
  `cargo build --release` + `target/release/firered-app` 改成读 `frlg.PROFILE/BIN`）。

于是：

```bash
FRLG_PROFILE=checked bash scripts/battery.sh --out /tmp/checked
```

就是"整场电池 + 一次算术扫描"——70 场景的像素对照、13 里程碑通关（~600 战）、37 条内容
回归、野外招式/菜单/图鉴/进化这些全是逐帧或逐状态驱动，全部在带检查的二进制上再走一遍。
默认仍是 `release`（`FRLG_PROFILE` 不设时行为不变）。

## 2. 扫描结果：**全绿，没有第二条**

`FRLG_PROFILE=checked bash scripts/battery.sh --out /tmp/m923/battery`
→ **21 阶段全 PASS，40 分 20 秒**（证据 `/tmp/m923/battery/`），
`PASS: 全部阶段通过`。也就是说在当前覆盖面里，M922 那条是**孤例**。

## 3. 验证过的东西

| 事项 | 证据 |
|---|---|
| `checked` 档能编、能跑 | `Finished \`checked\` profile [optimized]`，`--scenes bedroom,field_dialogue` 两个场景 0 px |
| 整场电池在 checked 下全绿 | 见上（21 阶段 / 40:20） |
| 默认（release）路径没被改坏 | 见 §4 |

## 4. 门控（默认档）

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1391 passed / 0 failed / 10 ignored**（与 M922 同） |
| oracle 严格模式 | **70/70 场景 pass**（非零六张仍与 M920/M921/M922 逐项相同） |
| playthrough | **13/13 里程碑**，1077s |
| 电池 21 阶段（默认 release） | **全部 PASS**，39 分 27 秒（证据 `/tmp/m923/battery2/`） |

> 这一片不动游戏逻辑，只动 harness（`Cargo.toml` 加一个档位 + 两个脚本读它）与文档；
> 默认档的整场电池与 M922 那轮同形，checked 档那一场见 §2。
