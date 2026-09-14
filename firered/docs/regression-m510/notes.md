# M510 — 音效子系统的第一刀（SE 名表 + 事件总线，不出声）

这个端口到 M509 为止**没有任何音频**：`src/sound.c` 的 `PlaySE`/`PlayBGM`、m4a 的
voicegroup、SE 序列全都不存在。本轮做的是"听见声音之前必须先有的那层"：

1. **SE 名表**（`SE_*` id → 名字，含 id 号）抽成数据；
2. app 侧**事件总线** `crates/firered-app/src/sfx.rs`（`play(id)` / `frame_tick()`），
   按 decomp 的 `PlaySE(SE_*)` 把 55 个调用点接到已实现界面上；
3. 调试状态里可见（`debug_server_state()` 的 `sfx` 键）；
4. 测试断言"某个操作在该帧发出某个 SE"。

**仍然没有声音输出**（第二节说明为什么），本轮交付的是"谁在什么时候要哪个音"。

## 一、原作依据

- **id 表**：`include/constants/songs.h`（347 条：0..=255 是 SE bank，256+ 是音乐
  bank，`MUS_NONE` 0xFFFF 不是索引）+ `sound/song_table.inc`（`gSongTable`，同样的
  347 条，`song <label>, <music_player>, <unknown>`）。两份互为交叉校验：header 的
  注释列是被 FRLG 改名前的 RS 期名字（`SE_USE_ITEM` ← `SE_KAIFUKU`、
  `SE_BAG_CURSOR` ← `SE_BAG1`），`gSongTable` 的 label 则是 FRLG 常量的小写
  （`se_use_item`），player 字段对应 `gMPlayTable` 的 0 BGM / 1 SE1 / 2 SE2 / 3 SE3。
- **播放入口**：`PlaySE(songNum)` = `m4aSongNumStart(songNum)`（src/sound.c:577-581），
  带横向声像的变体在同文件 583-611。所以"id 是谁"与"何时播"在 C 侧是两件事，
  端口只搬了第一件 + 第二件的调用点。
- **本轮接的调用点**（每条都在代码里留了函数名 + 行号注释）：

| 界面 | 事件 | 原作 |
|---|---|---|
| 开始菜单 | 光标上/下、A 开页 | src/start_menu.c:410-432（`StartCB_HandleInput`） |
| 开始菜单 | 关闭 | src/start_menu.c:1003-1006（`CloseStartMenu`） |
| 存档 | 成功 SE_SAVE / 失败 SE_BOO | src/start_menu.c:817-822、837-842 |
| 对话框 | A/B 翻页、收框 | src/text.c:551-565（`TextPrinterWaitWithDownArrow`）、567-585（`TextPrinterWait`） |
| YES/NO | 光标上/下 | src/menu.c:374-394（`Menu_ProcessInputNoWrapAround`） |
| 背包列表 | 光标上/下 → **SE_BAG_CURSOR** | src/item_menu.c:678-683（`BagListMenuMoveCursorFunc`） |
| 背包 | L/R 换口袋 → **SE_BAG_POCKET** | src/item_menu.c:1130-1143（`GetLRKeysPressed`） |
| 背包 | A 开 A 菜单 / CANCEL / B | src/item_menu.c:1074-1086 |
| 背包 A 菜单 | 上下 + A + B | src/menu.c:374-394 |
| 队伍页 | 光标、A、动作窗 | src/party_menu.c:1238-1246、1289、3083-3097（`CursorCB_Summary` 等） |
| 摘要页 | L/R 翻页 | src/pokemon_summary_screen.c:1130-1140（`IsPageFlipInput`） |
| 摘要/学招替换页 | 招式光标 + A | src/pokemon_summary_screen.c:3511-3532、src/learn_move.c:665-675 |
| 浆果袋 | 光标 → **SE_BAG_CURSOR** | src/berry_pouch.c:703-708（`BerryPouchMoveCursorFunc`） |
| 浆果袋 | A/B、CLOSE 行 | src/berry_pouch.c:938-963 |
| 浆果袋 A 菜单 | 上下 + A + B | src/menu.c:374-394 |
| 门 | 进门 → **SE_DOOR** | src/field_fadetransition.c:743-753（`Task_DoorWarp` case 0）+ src/field_door.c:510-515（`GetDoorSoundEffect`） |
| 楼梯/箭头/梯子 | 上/下 → **SE_EXIT** | src/field_fadetransition.c:812（`Task_StairWarp`）、541（`DoWarp`） |
| 商店 | 成交 → **SE_SHOP** | src/shop.c:995-1000（`BuyMenuSubtractMoney`）、src/item_menu.c:1927-1933 |
| 电脑 | 光标/A/B | src/player_pc.c:288-316 |
| 电脑仓库 | 进 SE_PC_LOGIN / 出 SE_PC_OFF | src/pokemon_storage_system_tasks.c:611-617、1960-1968 |
| 电梯 | 楼层表 | src/menu.c:343-372（`Menu_ProcessInput`） |
| 兑换处 | 奖品行 | src/menu.c:343-372 |

（每处都写进代码里并标了行号；`grep -c 'sfx.play('` = game.rs 28 + battle.rs 27。）

## 二、总线设计（`crates/firered-app/src/sfx.rs`）

```rust
pub struct SfxEvent { frame: u32, id: u16, name: &'static str }
pub struct SfxBus  { frame, total, recent: VecDeque<SfxEvent> }   // 窗口 RECENT_CAP = 64
bus.frame_tick();                 // 每帧一次：GameLoop::update 最开头
bus.play(SE_SELECT);              // 就是 ROM 的 PlaySE(SE_SELECT)
bus.names_on(frame) -> Vec<&str>; // 测试用
bus.json()                        // debug_server_state 的 "sfx" 值
```

- **帧号**：`frame` 数 `update` 调用次数，从 0 起（第一帧是 1）。这与 debug 协议
  写进 trace 记录 `f` 字段的那个计数器**同一个时钟**（debug_proto.rs 的 tick），
  所以一条 trace 记录的 `f` 就是它那帧 SFX 事件上的 `frame`。
- **单一漏斗**：所有调用点只经过 `play()`，将来接音频后端时后端就挂在同一个
  函数上（`play` 的注释里写明了）；`total` 记全部、`recent` 留最近 64 条。
- **未建模的原作门槛**：`PlaySE` 自己带 `gDisableMapMusicChangeOnMapLoad` /
  quest-log 播放态两道判断（src/sound.c:577-581），端口没有对应状态，一律记事件。
- **调试可见**：`debug_server_state()` 顶层多一个 `sfx` 键，值就是最近事件本身
  （`[{frame,id,name}, …]`，按发生顺序、新的在末尾），旁边 `sfx_total` 是自开机以来的
  总数（窗口只有 64 条）。跨引擎 trace 里没有它们（`debug_state` 不动，保持
  trace 的既有 schema）。

## 三、数据与资产

- `convert.py::extract_song_names` → `assets/sfx/songs.json`（347 条：id、`name`
  FRLG 常量、`label` gSongTable 标签、`rs_name` RS 期名字、`player`）。写文件时
  **交叉校验**两处来源：header 行数与 `gSongTable` 条数一致、id 连续、label ==
  常量小写、两个 player 字段一致——任一条不符直接抛错。
  本轮只跑这一个抽取函数（`python3 -c` 直接调用它），没有重跑整条转换链，避免
  改动既有资产。
- `firered-data/src/sfx.rs`：`songs()` / `lookup(id)` / `lookup_name` / `name_of`
  / `id_of` / `is_se`，加上 19 个常量（`SE_SELECT = 5`、`SE_BAG_CURSOR = 245` …；
  未接调用点的几个留给后续）并有测试钉住它们与名表一致。

## 四、测试

- `firered-data`：`the_table_covers_every_id`（347 条、id 稠密、255/256 的 bank
  分界）、`ids_read_back_by_name`、`entries_carry_the_rom_labels_and_players`
  （`SE_USE_ITEM` → `SE_KAIFUKU`、`SE_BAG_CURSOR` → `SE_BAG1`、player 槽位）、
  `the_used_ids_match_the_table`。
- `firered-app/src/sfx.rs`：帧戳+命名、未登记 id、窗口上限/总数、json 形状。
- `firered-app/src/game.rs`：五条"某操作在该帧发出某 SE"的端到端用例——
  `start_menu_cursor_move_fires_se_select`（SE_SELECT）、
  `bag_list_and_pocket_fire_their_own_se`（SE_BAG_CURSOR / SE_BAG_POCKET /
  SE_SELECT）、`dialogue_page_turn_fires_se_select`（两次 A：先补完本页再翻页）、
  `door_and_stair_warps_fire_their_own_se`（门 → SE_DOOR）、
  `the_debug_server_state_carries_the_sfx_log`（`sfx` 列表里的 id/name/frame 与
  `sfx_total`）。

## 五、为什么暂时没有声音输出（第二步"未做"）

不是省事，是**这条路上现在没有可用的素材与播放器**：

1. **这份 decomp checkout 里没有 SE 采样**。SE 不是一段 PCM，而是一段 MIDI
   （`sound/songs/midi/se_select.mid` 107 字节、两轨）+ voicegroup 里的音色定义
   （`sound/voice_groups.inc`：`voice_square_1 …` / `voice_directsound` 指向
   `sound/direct_sound_samples/*.wav`、`sound/programmable_wave_samples/*.pcm`）。
   也就是说："抽一个光标音的采样"这件事无物可抽——抽出来的是**音符序列**，
   要出声还得有 m4a 那一层（音色→采样、包络、keysplit、SE1/SE2/SE3 三个 player）。
2. **端口和 vendored 引擎都没有音频后端**。`grep -rn "cpal\|rodio\|symphonia"`
   在 `crates/` 与 `third_party/dotzuki-engine/` 里一条都没有，`audio` 的命中全是
   "没有音频后端"这类注释（game.rs:232、ball_anim.rs:149、move_anim.rs:23 等）；
   引擎里仅有的音效钩子是
   `overworld/presentation.rs` 的 `TeleportSpinSfx`/`ElevatorShakeSfx`/
   `ShipDepartureSfx` 等类型化枚举（注释"the game maps them to its own audio ids"），
   而端口根本没有用那几个状态机（瞬移/电梯摇晃/船离港动画未实现），所以**连这层
   现成的钩子也没有调用者**。
3. **无头环境无法验证听感**，而"能出声"只能以听得见为准。硬做的话有两条路都
   不划算：引入 cpal/rodio（新依赖 + 设备，本机无头，只能声称"应该响了"）；
   或者自写方波合成器把 MIDI 渲染成 WAV（那音色是**我们编的**，不是 ROM 的，
   把它当 SE 播出去是失真的）。
   按里程碑"若风险大，宁可不做"的约定，这里选择**不做**，并把缺的东西写清楚。

要真做，缺口是这三样（按顺序）：① m4a voicegroup 渲染器（或预先离线渲染好的
`se_*.wav` 表）；② 一个 cpal 输出（feature 后面，保证默认构建/test 不发声）；
③ 把 `SfxBus::play` 的事件在下一帧前喂给 (2)。

## 六、证据

```text
cargo test -p firered-data -p firered-app
  → app 619 passed（610 + 新增 9：sfx.rs 4 + game.rs 5）/ data 184 passed（180 + 4）
python3 firered/scripts/content_regression.py --output /tmp/m510-content
  → 13/13 pass（report.json 见 content_report.json）
python3 firered/scripts/visual_oracle.py --output /tmp/m510-vo
  → 18 场景全 pass（十七个 0px + summary_flip 26px = 0.0677%），校准 3/3
    （rom_self 0px / ours_self 0px / 注入检测 64px）（report.json 见 visual_report.json）
```

视觉电池本来不必跑（本轮没动渲染路径，画面逐像素不变），跑了是为了确认新加的
55 处 `PlaySE` 没有顺带改变任何一帧的行为——结果一致，`summary_flip` 还是既有的
26px。

## 七、缺口 / 未做

- **没有任何声音**（上面）。
- 接了 55 个调用点，但只覆盖"已实现的界面"：战斗侧的 SFX 仍留在
  `Battle::sfx_log`（`BallSfx`）与 `MoveAnim::sfx_log`（招式动画的 `playsound`
  帧表）里，两处各有自己的日志，**没有汇进总线**（它们的 id 映射是下一步）。
- 野外步声/草丛（`SE_*` 的脚步声）、精灵球摇晃、战斗的命中/效果音、
  `PlaySE1/2WithPanning` 的声像、`PlaySE` 的两道门槛、BGM（`PlayBGM`/`MUS_*`
  表已抽但无调用点）都没接。
- 引擎那几个音效枚举（`TeleportSpinSfx` 等）依旧没有消费者——端口缺对应的
  过场（瞬移旋转、电梯摇晃、船离港），要做那几段动画时顺手接上。
- 名表里 `player` 字段（BGM/SE1/SE2/SE3）只是抽出来存着，没有行为。
