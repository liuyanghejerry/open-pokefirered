# M657 — `lock` 的另一半（冻住对象）+ 顺带修掉的游走死锁

M656 把"锁"的玩家那一半做精确了（只有 `lock`/`lockall` 才按住玩家），剩下的另一半
这轮补上：原作的 `lock` 还会冻住**脚本自己那个对象**、`lockall` 冻住**全场所有人**
（`LockObjectEvent` / `LockAllObjectEvents`，src/scrcmd.c:1207-1237）。

## 一、对象锁

- 新字段 `script_lock_owner: Option<usize>`（`lock` 记下 `run.owner`）与
  `script_lock_all: bool`（`lockall`）；`release` 清前者、`releaseall` 清后者。
- 门放在 `tick_npcs` 的**AI 那一半**：被锁的对象不再"冷却——决定方向——迈步"，
  但它**脚本驱动的 `applymovement` 照走**（那是脚本自己在推）。注释里写明了这条界线。
- 脚本跑完的兜底（M656 加的）现在三个字段一起清。
- 调试状态新增 `locked_all`。

## 二、顺带修掉的游走死锁（**真 bug**）

写这个单测时发现：端口的游走方向是
`k = (npc.cooldown + i * 37) % 4` —— 而**被拒绝的一步不会动 cooldown**，于是
NPC 一旦走到游走范围的边上、那个固定方向又出不去，它就会**永远卡在那里**
（900 帧不动）。原作是随机方向，不会这样。注释原本写的是"deterministic from home
coords + a frame counter"，代码却用了 cooldown —— 两者本来就不一致。

修法：方向里加入一个**一直在走的时钟**（`play_frames / 8`），保持确定性（测试可复现）
但会让方向轮换，不再死锁。golden 基线的差异证实了这条：PalletTown 的那个 NPC
从"一直往下走"变成"往上走"（其余字段只有新加的 `locked_all` 与渲染哈希）。

## 三、验证

- 新单测 `locked_objects_stop_wandering`：先让宝可梦中心大厅里那位游走 NPC 走上两步，
  然后 `lockall` 冻住 300 帧（原地不动），放开后重新开始走 —— 三条都断言。
- 新单测 `the_center_heal_lays_out_six_balls`（M652 的收尾）：满队时六颗球按
  `sPokeballCoordOffsets` 排布，逐颗断言各自左上角 + (3,1) 的像素是 `(156,24,24)`
  （球自己的图样，真机量过）——取在闪烁结束之后、球消失之前的窗口里。
- golden 基线重生成（逐字段比对：`st.locked_all`、`st.npcs`（上面那条游走方向）、
  `fb` 渲染哈希，无其它行为字段变化）。
- `cargo test -p firered-app` **1132 通过**；oracle **34 场景**（三个既有 needs_review
  不变）；playthrough **11/11**（553 战、10 全灭）。

## 四、记下的两条路标

1. **POKéDEX 页是占位实现**：端口现在画的是"POKéDEX / SEEN n / CAUGHT n + 已捕获
   列表"，而原作是 **TABLE OF CONTENTS**（POKéMON LIST: NUMERICAL MODE + 七个栖息地，
   POKéMON HABITATS 标题、右侧 Seen/Owned、球与 `#PICK/#OK`）。真机的这张画面留在
   `/tmp/refprobe/m653/dex/dx_0299.png`（`docs/regression-m653` 的探针产出）。
   要用真画面替换，需要从 `graphics/pokedex/` 取 `kanto_dex_bgtiles.png`（8x256 条）
   + 分类图标（`cat_icon_*.png`）+ 背景**图块表**——而图块表在原作里是嵌在
   `src/pokedex_screen.c` 的压缩数组（不是 PNG），端口现有的抽取器拿不到；
   可行的两条路：按真机帧反推图块表（每格 8x8 与条带做模板匹配），或解析原作源码里的数组。
   这是一个**多轮项目**，不是一刀的活。
2. TRAINER CARD 同样是简化面板（端口的 `MenuState::Player` 是文字徽章列表，原作是
   卡片画面 + 人物图），同样需要真机帧与素材才能替换。
