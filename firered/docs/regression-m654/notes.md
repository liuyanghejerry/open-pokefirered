# M654 — PC 存储屏的 54 帧开机（淡出 16 + 黑场 28 + CRT 扫描 10）

M653 把玩家按下"POKéMON STORAGE"之后那 54 帧量清楚了（`docs/regression-m653/notes.md`
§1）。端口此前是**瞬切**：A 一按，箱子页立刻上屏。这轮照帧表把这段接上。

## 一、真机帧表（M653 量，本轮照抄）

| 段 | 帧数 | 依据 |
|---|---|---|
| 淡出（`Task_PCMainMenu` → `FadeScreen(FADE_TO_BLACK, 0)`） | 16 | y = 0,2,4,…,16，每 2 帧一级（BG/OBJ 错帧） |
| 黑场（`Task_InitPokeStorage` 的 states 0..10：`ResetForPokeStorage`、窗口/图块/箱子/AT 装载、`BlendPalettes(PALETTES_ALL, 16, RGB_BLACK)`） | 28 | 全黑 28 帧 |
| CRT 开机（`Task_PCScreenEffect_TurnOn`） | 10 | 前 5 帧一条 ±20 px/帧 横向张开的亮线；第 6 帧黑（调色板换）；后 4 帧窗口按 ±20 行/帧 张开：41 → 81 → 121 → 160 行 |

按下 A 到箱子页稳定 = **54 帧**；箱子页与它的光标**同一帧**出现（最后那帧）。

## 二、端口实现（`game.rs` 的 `PcMenu`）

- 新增 `PcEnter { FadeOut(n), Load(n), Crt(k) }`：`update` 最前面自己走状态机，
  整段吃掉输入（原作那几个 task 在装载期间本来就不收键），落地时才把
  `page` 切到 1（存储页）——与原作"调色板在 CRT 第 6 帧换"一致。
- 绘制：`pc_menu` 画完后再叠一层——`FadeOut` 用 `apply_black_fade`（y = 2*(n/2)，
  与真机阶梯逐帧同形）、`Load` 直接 `clear(BLACK)`、`Crt` 用
  `pc_crt_window(fb, k)` 把窗口外的像素涂黑（前 5 帧画那条亮线，第 6 帧全黑，
  之后按 41/81/121/160 行保留内容）。
- 新单测 `the_pc_storage_screen_turns_on_over_fifty_four_frames`：断言
  16 + 28 + 10 = 54 帧、三段各自的帧号序列、期间按 B 无效、落地后 page == 1，
  以及窗口几何（41/81/121/160、第 6 帧全黑、第 1 帧两行亮线）。
- 既有 5 个开存储页的用例补了新夹具 `pump_pc_entry`（等开机走完），没有关掉输入门。

## 三、电池

- `cargo test -p firered-app` **1126 通过**（+1 新单测）。
- oracle **34 场景**（三个既有 needs_review 不变；PC 屏不在 oracle 场景里，这轮靠单测钉）。
- playthrough **11/11**（553 场战斗、10 次全灭）。

## 四、留给下一轮的

1. **退场**（M653 §2 量的 87 帧）：B → YES/NO（**YES = 继续、NO = 退出**，与直觉相反）
   → 竖直收缩 4 帧 → 水平收缩 7 帧 → 全黑 26 帧 → 淡入回到 **PC 根菜单**（不是场地），
   真机中段还有 35 帧的停滞（报告建议不要复刻）。端口现在 B 直接关掉，没有这条链。
2. **重进路径的 `deltaY` 3**：`pokemon_storage_system_tasks.c:631` 的
   `BeginNormalPaletteFade(PALETTES_ALL, -1, 0x10, 0, RGB_BLACK)` 是 3/级（delay -1），
   与首进的 2/级不同——端口目前每次都是首进那套。
3. CRT 那层的 **BLDY 加亮**只按"亮线"近似（真机是 BLdy 加亮带），逐像素还没核。


## 五、追加：退场那条链（本轮第二段）

M653 §2 量的退场也接上了（`Task_OnBPressed` → `CB2_ExitPokeStorage`）：

- **B 先问**「Continue BOX?」——**YES 留在箱子页、NO 才退出**（与直觉相反）。端口原来
  B 直接瞬切回根菜单，现在 `leaving: Option<usize>` 起这个提示，YES/NO 窗按原作
  画在 (168, 72)（`DisplayYesNoMenuDefaultYes` 的那扇窗）。
- NO → `SE_PC_OFF` + `PcExit` 状态机：竖直收缩 4 帧（可见 121/81/41/1 行，每帧每边
  20 行）→ 水平收缩 7 帧（亮线每帧每边 20 px：100→0，最后两帧已经无亮线）→ 黑场 26 帧
  （`CB2_ExitPokeStorage` 重载）→ 淡入 16 帧（y 16→0）。
- **落点是 PC 根菜单**（`FieldTask_ReturnToPcMenu`），不是场地；根菜单的光标回到
  存储那一行（原作的 `sPreviousBoxOption`）。真机 87 帧里有 35 帧的停滞，M653 明确
  建议不要复刻——端口这段是 53 帧（4+7+26+16），已在注释里写明差异。
- 新单测 `leaving_the_pc_storage_runs_the_turn_off`：YES/NO 两条分支、四段帧数
  4/7/26/16、期间按 B 无效、落点 `page==0` 且光标在 0，以及两条扫描的几何
  （121/81/41/1 行；亮线 400→80→0 px）。既有两个用例改成走 `leave_pc_storage` 夹具。
