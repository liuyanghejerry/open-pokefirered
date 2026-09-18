# M688 — 脚本层的两个「能跑但被自己挡着」：call_if_lt 的标记与两条 BGM 淡出命令

M565 的执行器有一个**开关**：`scripts/extract_object_scripts.py` 的 `SUPPORTED`
（= 执行器真正实现的命令集合）决定每条脚本编译出来的 `runnable` 标记，而运行时
（`game.rs` 的 `run_map_script_now` / `is_map_label_runnable`）**只跑 runnable 的
脚本**，其余落回手写路径。所以「运行时支持了、抽取器的表没跟上」这种偏差，会让
一条本来能跑的脚本继续走手写重建 —— 这一轮就是照这张表抓出来的两个。

## 一、`call_if_lt` / `call_if_gt`：运行时支持，标记表漏了

运行时早就实现了（`game.rs` 的条件宏表：`"goto_if_lt" | "call_if_lt" => var < token`），
但 `SUPPORTED` 里只有 `call_if_le`/`call_if_ge`，没有 `call_if_lt`/`call_if_gt`。
于是一整批用它的表被标成不可跑：

| 脚本 | 内容 |
|---|---|
| `PalletTown_RivalsHouse_OnTransition` | `call_if_lt VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE, 2, …MoveDaisyToTable` —— **Daisy 的站位**（家门口前期的必经 NPC） |
| `OneIsland_PokemonCenter_1F_OnFrame` | Celio 的见面场景 |
| `SeafoamIslands_B3F_OnFrame` | 掉洞进入（`map_script_2 VAR_TEMP_1, 1, …EnterByFalling`） |

补进 `SUPPORTED` 后重生成三张表：object 1217 → **1218** runnable，map 175 →
**178**，trigger 463（不变）。

## 二、`fadeoutbgm` / `fadeinbgm`：两条命令 + 淡出模型

`PewterCity_PokemonCenter_1F_EventScript_Jigglypuff`（宝可梦中心的胖丁）此前跑的
是手写路径；它的脚本本身只有一条没实现的命令：

```
lock / faceplayer / fadeoutbgm 0 / playbgm MUS_JIGGLYPUFF, 0
message … / waitmessage / delay 455 / playbgm MUS_POKE_CENTER, 1 / release / end
```

原作这两条命令（src/scrcmd.c:956-981）：

- `fadeoutbgm speed` → `FadeOutBGMTemporarily(4 * speed)`（speed 为 0 时按 1），
  并且**阻塞**：`SetupNativeScript(ctx, IsBGMPausedOrStopped)`（src/sound.c:293-300），
  脚本等到 BGM 真的停下来才继续。
- `fadeinbgm speed` → `FadeInBGM(4 * speed)`，不阻塞。

淡出本身的模型（src/m4a.c:207-217 + `FadeOutBody` :694-748）：64 单位的音量
**每步走 4**，每步间隔 `fadeOI` 帧 —— 也就是 **16 步 × (4 × speed) 帧 = 64 × speed
帧**。端口原来把音量按「四分之一步」（16 单位 × 4 步）走，时长只有原作的 1/4；这轮
一并改回原作的 16 步 × 4，并修掉 tick 的 off-by-one（原作是在每个间隔的**第
`fadeOI` 帧**上落步，`if (--fadeOC != 0) return;`，端口原来晚一帧）。执行器里
`fadeoutbgm` 就按 `run.delay = 64 * speed` 阻塞（与 `delay` 同一条等待通道），
`fadeinbgm` 直接返回。

## 三、新跑起来的脚本会盖住手写路径 —— 一处收进白名单

`OneIsland_PokemonCenter_1F` 的 on_frame 现在能跑了，但它盖住了端口手写的 Celio
场景（Ruby → Rainbow Pass），三个既有测试立刻翻红。按 M586 已有的机制收进
`MAP_SCRIPTS_HAND_WRITTEN` 并写明原因（数据路径还缺 `ShowFieldMessageStringVar4`
一族 special）。**这是「能跑 ≠ 该跑」的判定点**：白名单里的地图继续用手写场景，
不在此列的新脚本则真的从数据跑了（Rivals' House 的 Daisy 站位、Seafoam 的掉洞、
胖丁的歌都是）。

## 四、测试

- 新增 `game::tests::fadeoutbgm_blocks_the_script_for_the_whole_fade`：胖丁脚本起
  手就是 64 帧的淡出（`run.delay`），第 60 帧时对话框还没起来，淡出结束后
  `MUS_JIGGLYPUFF` 上了总线。
- `audio::tests::music_fades_walk_the_volume_in_sixteen_steps`（原
  `…_in_quarter_steps`）：速度 4 的淡出要走满 **64 帧**（16 步 × 4 帧）才掉声部，
  淡入同样 16 步爬回满音量。

电池：`firered-app --lib` **1152 通过**（+1）、`--features audio` **1162 通过**、
`firered-data` 285、视觉 oracle 41/41（strict）、content regression 23/23、
playthrough 11/11。覆盖率审计（`verify_script_coverage.py`）：object 1218 / map 178 /
trigger 463，支持命令 135 → 139。

## 五、下一块（同一张表指出的）

按「一条命令解锁多少早期内容」排，接下来最值钱的是执行器缺的几个 `special`
（它们挡着的都是**手写重建**，补上就能换成原作的脚本）：

| special | 挡着的脚本 |
|---|---|
| `GetPartyMonSpecies` / `DaisyMassageServices` / `BufferMonNickname` / `GetLeadMonFriendship` | `PalletTown_RivalsHouse_EventScript_Daisy`（前期必经 NPC） |
| `ListMenu` / `RemoveBerryPowderVendorMenu` | 华蓝市几户人家 |
| `EnableNationalPokedex` | Oak 实验室的全国图鉴过场 |
| `ForcePlayerOntoBike` | 16/18 号道路的自行车道 |
| `multichoicedefault`（命令，不是 special） | 百货大楼/火箭队基地/西尔佛公司的电梯 |
