# M776 — 宝可梦发烧友俱乐部回语料（5 个 NPC），BIKE VOUCHER 走原作那套

枯叶的 POKéMON 俱乐部里五个 NPC 一直是手写：会长自己拼 YES/NO、两个常客用 `vars` 里的
`FLAG_TEMP_2/3` 记"谁刚说过话"、皮卡丘和白海狮直接播叫声。原作是五段各自的脚本
（`data/maps/VermilionCity_PokemonFanClub/scripts.inc:7-111`），本轮全部接上。

## 一、原作执行层（照抄用）

- 会长（:7-35）：`goto_if_set FLAG_GOT_BIKE_VOUCHER → AlreadyHeardStory` → 否则
  `msgbox DidYouComeToHearAboutMyMons, MSGBOX_YESNO` → YES 走 `ChairmanStory`：
  `msgbox ChairmansStory` → `checkitemspace ITEM_BIKE_VOUCHER` → FALSE 走
  `NoRoomForBikeVoucher`（"Make room for this!"）→ `setflag FLAG_GOT_BIKE_VOUCHER` →
  `giveitem_msg ReceivedBikeVoucherFromChairman`（`MUS_OBTAIN_KEY_ITEM`）→
  `msgbox ExplainBikeVoucher`。NO 走 `ComeBackToHearStory`。
- 两个常客（:51-91）：`SPOKE_TO_WOMAN_LAST = FLAG_TEMP_2`、`SPOKE_TO_FAT_MAN_LAST =
  FLAG_TEMP_3`（文件头的 `.set`，抽取器已经折叠成 `FLAG_TEMP_*`）。说话顺序是
  `msgbox` 自己的夸耀 → `closemessage` → `applymovement LOCALID_…,
  Common_Movement_FaceOriginalDirection` → `waitmovement 0` → **`setflag` 在转身之后**
  （对方那条路则是 `clearflag`）。
- 皮卡丘/白海狮（:93-111）：`waitse` → `playmoncry SPECIES_X, CRY_MODE_NORMAL` →
  `msgbox` 那句 → `waitmoncry` → `release`。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| 会长（A 键分支） | 手写：自己拼 YES/NO，`ChoiceAction::FanClubChairman` 落券 | 先 `start_object_script`（语料），不成就回手写 |
| 两个常客 | 手写：把 `FLAG_TEMP_2/3` 当 `vars` 用 | 先走语料；原来的手写分支留作兜底（它读的仍是 `vars`） |
| 皮卡丘/白海狮 | 直接 `sfx.cry(...)` + 显示地图文本 | 先走语料（含 `waitse`/`waitmoncry`） |
| `FLAG_GOT_BIKE_VOUCHER` | 没同步 | `set_flag` 里同步到小写拼法 `got_bike_voucher`（M774/M775 那个循环） |
| 抽取器 | — | 这五条本来就是 `runnable`，本轮不动（object scripts 仍 **1233**、gap 仍 **17**） |

## 三、测试改动（4 条既有用例改真按键跑语料）

- `page_out(g, frames)` 现在**收集翻过的每一箱文本**并返回（`close_dialogue` 旁边），
  于是"旗标落在对话之后"的场景可以一边翻完一边断言文本。
- `fan_club_chairman_asks_then_hands_over_the_voucher`：改用 `until_choice` + `page_out`；
  NO/YES 两条都从语料走。
- `fan_club_regulars_trade_barbs_once_each`：`vars.get("FLAG_TEMP_2")` 改成
  `has_flag("FLAG_TEMP_2")`（语料用旗标位，不是变量），并且每次都要 `page_out` 等
  **转身 + `setflag`** 那两句跑完才能读旗标。
- `fan_club_mon_greet_with_a_cry`：`waitse` 会把 A 键那一下留下的 SE 等干净，叫声因此晚
  几帧；断言改成"叫声确实播过、模式 normal"，并且**等它的 `waitmoncry` 结束**再去找下一只
  ——脚本运行期间对着别的 NPC 按 A 是不会开新脚本的（原作的 script context 也是忙的）。
- `bike_voucher_to_mach_bike` / `the_chairman_needs_room_for_the_voucher`：YES 之后要
  翻完故事箱才轮到 `checkitemspace` 与落券。

## 四、留着的差距

1. 手写兜底保留（与 M768-M775 同一政策）；兜底里的常客状态仍走 `vars`，只有语料路径走旗标位。
2. 俱乐部二楼的截图机（`SaffronCity_PokemonTrainerFanClub` 那一套粉丝计数器）不在这轮范围内
   —— 那是地图脚本表里 `MAP_SCRIPTS_HAND_WRITTEN` 的那条。

## 五、电池

- `cargo test -p firered-app --lib`：**1219 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**306 passed**
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts **1233 runnable**、
  gap 列表 **17** 条、校准 4/4
