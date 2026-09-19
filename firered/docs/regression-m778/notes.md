# M778 — 深灰博物馆向导、灯火山芙蓉、金黄超能力先生回语料

三条都是"手写场景 vs 原作脚本"的差额：向导的带路是端口自己拼的 `CutsceneStep` 序列，另两位
是直接塞道具的手写分支。这一轮三条都改成先走语料。

## 一、原作执行层（照抄用）

- **博物馆向导**（`data/maps/PewterCity/scripts.inc:63-100`）：
  `msgbox DidYouCheckOutMuseum, MSGBOX_YESNO` → YES 走 `CheckedOutMuseum`（一句化石）；
  NO → `ReallyYouHaveToGo` → `closemessage` → `delay 10` → `playbgm MUS_FOLLOW_ME, 0`
  → `call_if_eq VAR_FACING, DIR_*/…LeadToMuseum*`（四向各一对 `applymovement`
  + `waitmovement 0`）→ `msgbox ThisIsTheMuseum` → `closemessage` → `delay 10`
  → `applymovement …MuseumGuideExit` + `waitmovement 0` → `fadedefaultbgm`
  → `removeobject LOCALID_PEWTER_MUSEUM_GUIDE` → **`clearflag FLAG_HIDE_PEWTER_MUSEUM_GUIDE`**。
- **芙蓉**（`data/maps/LavenderTown_VolunteerPokemonHouse/scripts.inc`）：
  `FLAG_GOT_POKE_FLUTE` 闸 → 一次性的 `checkitemspace` + `setflag` + `giveitem_msg`
  （`MUS_OBTAIN_KEY_ITEM`）→ 解释睡着的宝可梦会醒。
- **超能力先生**（`data/maps/SaffronCity_MrPsychicsHouse/scripts.inc:4-19`）：
  `FLAG_GOT_TM29_FROM_MR_PSYCHIC` 闸 → `checkitemspace` → `giveitem_msg` →
  解释 TM29。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| 博物馆向导（A 键分支） | 手写：`pending_choice` + `CutsceneStep` 自拼走位 | 先 `start_object_script`（语料），不成就回手写 |
| 芙蓉（A 键分支） | 手写：直接塞笛子 | 先走语料 |
| 超能力先生（A 键分支） | 手写：直接塞 TM29 | 先走语料 |
| `set_flag` | — | 补两条同步：`FLAG_GOT_POKE_FLUTE → poke_flute`、`FLAG_GOT_TM29_FROM_MR_PSYCHIC → got_tm29` |

## 三、机制笔记（测试里踩出来的事）

1. **`removeobject` 会设对象旗标，脚本紧接着 `clearflag` 把它清掉**：
   `RemoveObjectEventByLocalIdAndMap` 先 `FlagSet(objectEvent->flagId)` 再移除
   （src/event_object_movement.c:1520-1528），所以向导的脚本走完是"本次进屋、旗标为清"。
   端口的旧手写分支把他**永久隐藏**（推 `hidden:FLAG_HIDE_…`）——那是偏差；改走语料后
   行为回到原作：本次他不在场，**下次进入地图他又站在原处**。测试现在同时断言这两件事。
2. 多页/成串的 msgbox 之后才落道具，这类"先翻箱再断言"的用例统一用 `page_out(g, frames)`
   （它返回翻过的每一箱文本）。
3. 向导那条的 `delay 10` 让走位晚 10 帧起跑，测试改成"等 movement 出现"而不是等固定帧数。

## 四、留着的差距

1. 手写兜底保留（与 M768-M777 同一政策）。
2. 向导的 `PewterCity_EventScript_CheckedOutMuseum`（YES 那行的第一次/之后）在端口只有一条；
   原作里 YES 与"看完博物馆之后再问"共用同一句，此处一致。
3. Route 24 金珠桥的火箭队员（`Route24_EventScript_Rocket`，含
   `trainerbattle_no_intro` + 战后继续跑脚本）留到下一轮——它需要把"战斗结束后脚本继续"
   这条链在语料里走通。

## 五、电池

- `cargo test -p firered-app --lib`：**1220 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**306 passed**
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts **1233 runnable**、
  gap 列表 **17** 条、校准 4/4
