# Debug 协议 v1（M264）— 脚本回放 / JSONL 轨迹 / 1:1 对比

确定性回放基建：同一脚本两次运行必须产出**字节级一致**的轨迹；
`--diff` 对比两条轨迹并定位**首个分歧**（记录号 + 帧号 + 字段路径）。
三个用途：

1. **回放确定性** — 同版本两次运行 diff，证明场景可复现（无墙钟/RNG 漂移）。
2. **A/B 回归** — 跨 commit 对比轨迹，找出行为（乃至渲染，`--diff-fb`）
   改变的准确帧与字段。
3. **1:1 对比** — mGBA Lua 适配器（M265）从参考 ROM 按同一 `st` 形状
   产出轨迹，`--diff` 定位本引擎与原版的首个行为分歧。

## 命令

```bash
# 运行脚本并打印 JSONL 轨迹（--map 选出生图）
firered-app --script run.txt --map PalletTown

# 写入文件；脚本从 stdin 读
firered-app --script run.txt --trace run.jsonl
echo 'tap START' | firered-app --script -

# 比对（默认只比 st 状态；--diff-fb 追加渲染指纹，同引擎渲染回归用）
firered-app --diff a.jsonl b.jsonl [--diff-fb]
```

## 脚本语言（`#` 注释，空行忽略；按钮 A/B/START/SELECT/UP/DOWN/LEFT/RIGHT）

| 命令 | 语义 |
|---|---|
| `tap BTN` | 按下 1 帧、释放 1 帧，出 1 条记录（终态） |
| `press BTN` / `release BTN` | 开始/停止持续按住（不步进、不出记录） |
| `hold BTN N` | 按住走 N 帧，每帧 1 条记录 |
| `wait N` | 当前按住状态步进 N 帧，不出记录 |
| `step N` | 步进 N 帧，每帧 1 条记录 |
| `state` | 不步进，出 1 条当前状态记录 |
| `shot PATH` | 当前帧缓冲存 PNG |
| `teleport X,Y` | 放置玩家（调试定位） |
| `seed N` | 重置遇敌 LCG 种子 |
| `newgame` | 进入开场过场（Oak 演讲链） |
| `load PATH` | 换入存档 |
| `note TEXT` | 分节标记（仅 ev，无状态） |

## 轨迹格式（JSON Lines，每行一条记录）

```json
{"i":32,"f":65,"ev":"hold down 32","fb":"33fb42…","st":{…}}
```

- `i` 记录序号、`f` 引擎帧号（update+draw 一次为一帧，与窗口循环一致）、
  `ev` 触发命令原文、`fb` 帧缓冲 FNV-1a 64 指纹。
- `st` 状态快照（`FireRedGame::debug_state`）：
  `map` `x` `y`（瓦片）`px` `py`（像素，0.1 精度）`dir` `moving`
  `mode`（intro|battle|name|pc|elevator|shop|menu|dialog|overworld）
  `money` `coins` `party[{sp,lv,hp,max}]` `bag["POTIONx3",…]`
  `flags`(排序 story_flags) `trainers` `picked` `dex[seen,caught]`
  `rng`(LCG 裸状态) `npcs[{x,y,d}]`；
  条件子对象：`dlg{page,pages,shown}`、`battle{foe,foe_lv,foe_hp,foe_max,hp,max,trainer}`、
  `intro{page,shown,naming}`。

## 比对语义

- 记录按序两两配对，只比 `st`（`ev`/`fb` 忽略：跨引擎必不同）。
  `--diff-fb` 时把 `fb` 一并比较（同引擎渲染回归）。
- 首个不一致记录：打印记录号、帧号、递归字段路径
  （如 `st.party[0].hp`、`st.px`、`st.flags[2] <missing in b>`），封顶 20 条。
- 记录数不同报 `<record count>`；一致退出码 0，分歧退出码 1（可接 CI）。

## 注意

- 相机 `smooth_factor = 0`（瞬移锁定），帧级确定性成立；任何引入
  实时时（墙钟）的改动都会破坏 `replay_is_deterministic` 测试。
- `wait` 不出记录：纯时序推进；要逐帧证据用 `step`/`hold`。
- 一切快照字段增删都要同步 M265 的 mGBA 适配器字段表。
