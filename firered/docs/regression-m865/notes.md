# M865 — 把 `evolution_compare.py` 做快并挂进电池

日期：2026-09-21。范围：`scripts/evolution_compare.py`、`scripts/battery.sh`、
`docs/TEST_REGRESSION.md`、`crates/firered-app/src/game.rs`（dump 测试的输出
目录可配）、`docs/regression-m865/`（证据）。

## 0. 缺口（M864 自己记下的）

M864 的 notes §3 末尾：`evolution_compare.py` 一轮 **~22 分钟**，所以**没进
`battery.sh`**；而 M859 的教训正是"没人跑的闸门会烂"（`field_party` 系列红了
八个里程碑没人发现）。本轮把它压到 **12.7 秒**（`--skip-dump`；连 dump 整段
**42 秒**）并作为**门控阶段**挂进电池。

## 1. 热点在哪（先测，不猜）

旧实现的调用结构（`evolution_compare.py` 的 `best_match`）：外层 62 个 ROM 帧
（`ROM_SPIN_FIRST..LAST` 每 10 帧）× 内层 853 个候选端口帧（447..1300）
= **52,886 对**，每对做两件昂贵的事：

* `load_port()`：`Image.frombytes` + `convert("RGB")` + `point()`（量化）
  —— 同一个端口帧被反复解码 ~62 次；
* `diff()`：240×160 逐像素 `Image.getpixel`（带 skip 框）。

实测（本机、纯 Python 原型）：

| 函数 | 每对耗时 |
|---|---|
| 旧的逐像素 `diff`（getpixel，带 skip） | **24.1 ms** |
| 新的 big-int `diff` | **0.45 ms** |

52,886 × 24 ms ≈ 21 分钟 —— 与 M864 记的 ~22 分钟吻合；瓶颈就是**逐像素循环 +
每对一次的 Pillow 解码**，与外层/内层循环无关。

## 2. 优化手法与前后耗时

1. **帧只读一次、只量化一次**（`FrameCache`）：ROM 的 PNG 与端口的 RGBA 各自
   按文件名缓存成 big-int。Pillow 的 `point()`（5bit 量化）在 profile 里只剩
   **0.22 s / 1,293 帧**。
2. **像素差用一次 XOR + 位归约**，全程 C 速度：

   ```python
   x = a ^ b                    # 差异字节非零（a、b 是帧的整数）
   if mask: x &= mask           # 挖掉两形态精灵框（M864 的 MON_BOX）
   y = x | x>>1 | … | x>>7      # 每个字节塌到它的最低位
   w = y | y>>8 | y>>16         # 每像素的三个字节 OR 到一起
   return (w & ONE_PER_PIXEL).bit_count()
   ```

   `ONE_PER_PIXEL` 只在每个像素首个字节的最低位上放一个 1，`bit_count()` 数的
   就是**差异像素数** —— 与逐像素走的结果逐项相同（§3）。
3. **整数也缓存**：第一版只缓存字节串，profile 显示 `int.from_bytes` 吃掉
   **18.5 / 26 秒**（每对两次转换）——改成缓存整数后降到 0.16 s。

前后：

| 版本 | 耗时（`--skip-dump`） |
|---|---|
| M864 归档那一版 | **~22 分钟** |
| 帧缓存 + big-int diff（字节串缓存） | 25.9 s |
| 再缓存整数（当前） | **12.7 s** |

profile（当前版，`python3 -m cProfile -s tottime`）：`diff` 10.9 s / 55,270 次
（55,270 = 52,886 候选 + 其它段），`bit_count` 0.37 s，Pillow 0.22 s，路径
stat 0.5 s —— 剩下的全是 big-int 的 11 次移位/OR，没有别的热点。

门控口径、输出结构（JSON 的段名与字段）、哪几段门控/哪几段只报**都没有动**。

## 3. 等价性怎么验

1. **逐对抽样**：用同一批端口帧（700/884/919/1018/1300/1574）随机 40 对，
   `diff_old(带 skip 框)` 与 `diff_new(掩码)` 的**两个数字都相同**（0 处不一致；
   见 M865 的开发记录，脚本里的 `skip_mask` 就是那时定的）。
2. **整份报告逐字节**：新脚本的输出与 M864 归档的
   `docs/regression-m864/compare_report.txt` **完全相同**
   （`docs/regression-m865/compare_report.txt`；`equivalence.txt` 记了这次比对）——
   包括 `entrance`（16 帧全 0 px、锚点帧 152、页 0 px）、`background`（62 帧的
   逐帧 `port_frame`/`diff`）、`flash`（第 1 帧 256 px、其余 0）、`closing`（0 px）
   与 `spin_report`（`frames 62 / exact_frames 3 / median 5733 / worst 12814`）。

## 4. 电池新阶段

`bash scripts/battery.sh` 的阶段表里加了 **`evolution`**（`--only evolution`，
`--quick` 会跳过它）：

| 项 | 值 |
|---|---|
| id | `evolution` |
| 命令 | `python3 scripts/evolution_compare.py --rom "$EVO_ROM" --out "$OUT/evolution"` |
| 预计 | `est_for` = **60 s** |
| 实测 | 电池里 **22 s**（dump 测试已编译）；冷构建下 42 s（含 `evolution_anim_frame_dump` 的 dump） |
| 门控 | 是（PASS/FAIL 取脚本自己的退出码：入口 16 帧 + 页面 + 白闪保持段 + 收尾页全 0 px） |
| 依赖 | M863/M864 探针的 ROM 帧目录 `--rom`，默认 `/tmp/m863-rom`，可用 `$EVO_ROM` 覆盖；**缺目录/缺帧时报错退出（exit 1/2），不会静默跳过** |
| 输出 | 阶段有自己的空子目录 `$OUT/evolution`（脚本把 dump 测试的 `EVOLUTION_DUMP_DIR` 指过去，见 `game.rs` 的 `evolution_anim_frame_dump`） |

`docs/TEST_REGRESSION.md` §0.5 的阶段清单表也加上了这一行（并把 oracle 那行的
"43 场景"更新为 44）。

## 5. 电池（全量）

`bash scripts/battery.sh --out /tmp/m865-battery --rom-sav /private/tmp/m851b/rom.sav`：

| 阶段 | 结果 | 耗时 |
|---|---|---|
| app_tests | PASS（1304 passed / 0 failed / 10 ignored） | 50s |
| data_tests | PASS（313 passed） | 2s |
| web_check | PASS | 3s |
| content | PASS（37/37） | 54s |
| oracle | PASS（全 44 场景，严格模式） | 254s |
| playthrough | PASS（13/13） | 520s |
| boot / title / menu | PASS | 24s / 70s / 39s |
| field_move / level_up / dex | PASS | 292s / 9s / 13s |
| **evolution（新）** | **PASS** | **22s** |
| coverage / coverage_calibrate | PASS | 1s / 7s |
| story_text / pokemon_data / trainers_data / field_moves_table / move_anim | PASS | 0s |
| blocking | REPORT（不当闸门） | 0s |
| **合计** | **exit 0** | **22 分 41 秒** |

## 6. 还欠的 / 不确定

* 旋转段与火花的**相位差**没变（M864 的缺口：真机的叫声 + SE 两段比端口模型长
  ~13 帧）；本轮只把它的**测量**做快并挂上了闸门，`spin_report` 的数字与
  M864 完全一致。
* 阶段的 ROM 帧依赖 `/tmp/m863-rom`：这是磁盘上的探针产物（重抓一次约 15 分钟，
  见脚本 docstring 的命令）。换机器/清 `/tmp` 之后要重跑探针，否则阶段会以
  "缺帧"退出——这是**故意**的（宁可红也不要静默跳过）。
* `diff` 仍占 10.9 s（55,270 次 big-int 归约）。要再快可以：减少候选（先粗筛
  再精确，但需要严格的上下界证明）、或把 `ONE_PER_PIXEL` 的归约改成一次乘法
  技巧——当前 12.7 s 已在预算内，没有继续压。
