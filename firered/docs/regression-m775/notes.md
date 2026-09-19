# M775 — 最后两支鱼竿回语料：OLD ROD 与 GOOD ROD

M774 把 Route 12 的 SUPER ROD 交给了语料，但他上面还有两位师父是纯手写分支：枯叶的钓竿老人
（OLD ROD）和浅红的那位弟弟（GOOD ROD）。手写版**直接塞竿**——不问 YES/NO、不查背包格、说话
重复用的是地图上那行通用文本。这一轮两支都改成先走语料。

## 一、原作执行层（照抄用）

- `VermilionCity_House1_EventScript_FishingGuru`（data/maps/VermilionCity_House1/scripts.inc:3-16）：
  `goto_if_set FLAG_GOT_OLD_ROD → AlreadyGotOldRod`（"How are the fish biting?"）→ 否则
  `msgbox ImFishingGuruDoYouLikeToFish, MSGBOX_YESNO` → `goto_if_eq VAR_RESULT, YES → GiveOldRod`，
  NO 走 `OhThatsSoDisappointing`。
- `…_GiveOldRod`：`checkitemspace ITEM_OLD_ROD` → FALSE 走 `NoRoomForOldRod` →
  `additem` → `msgbox TakeThisAndFish` → **`msgreceiveditem ReceivedOldRodFromFishingGuru`**
  （扇子音 + "收到了"那行）→ `setflag FLAG_GOT_OLD_ROD` → `msgbox FishingIsAWayOfLife`。
- `FuchsiaCity_House2_EventScript_FishingGurusBrother`（:3-31）同一形状，`FLAG_GOT_GOOD_ROD`，
  奖励那条是 `giveitem_msg` 宏 = `additem` + `msgreceiveditem`（asm/macros/event.inc:1818-1822）。
- 三支竿因此都走同一套机制：旗标闸 → YES/NO → `checkitemspace` → `additem` → 收物提示 →
  `setflag`。**注意 `setflag` 排在收物提示之后**，所以对话不翻完，旗标还没写。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| 枯叶钓竿老人（A 键分支） | 手写：无竿就塞、有竿就念地图文本 | 先 `start_object_script`（语料），不成就回手写 |
| 浅红钓竿弟弟（A 键分支） | 同上 | 同上 |
| `FLAG_GOT_OLD_ROD` / `FLAG_GOT_GOOD_ROD` | 没同步 | `set_flag` 里各加一条同步到小写拼法 `rod_old` / `rod_good`（M774 那个循环里加两行） |
| 测试 | `fishing_rods_and_bite` 按"一按就有竿"写 | 改成答 YES/NO：先答 NO 检查"钓竿不给 + 失望那行"，再答 YES 翻完对话检查入包、`rod_old` 与 `FLAG_GOT_OLD_ROD`；浅红弟弟同样；再加一段**背包 KEY ITEMS 满**（30 格）的用例，验证语料里的 `checkitemspace` 分支与"no room"那行 |
| 抽取器 | — | 这两条本来就是 `runnable`，本轮不动；object scripts 仍 **1233**、gap 仍 **17** 条 |

新增的测试助手 `page_out(g, frames)`（`close_dialogue` 旁边）：一直按 A 翻箱、脚本空转就等一帧，
直到脚本跑完——给"旗标落在最后几条语句上"的场景用。

## 三、留着的差距

1. **两位师父的"地图文本"分支**：手写兜底里那句"有竿之后说什么"用的是对象自带文本，语料是
   `AlreadyGotOldRod` 的 `HowAreTheFishBiting`；改成语料后走的是后者。
2. 手写兜底保留（与 M768-M774 同一政策）。
3. 竿子本身的行为（`Fishing` 状态机、点阵窗口、去率检验）是 M766 的成果，本轮不动。

## 四、电池

- `cargo test -p firered-app --lib`：**1219 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**306 passed**
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts **1233 runnable**、
  gap 列表 **17** 条、校准 4/4
