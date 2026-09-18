# M750 — 手写分支的阴影面：先把"谁排在执行器前面"列出来，再收掉化石那一对

M749 那条"手写捷径遮住语料脚本"的形状值得系统扫一遍。这一轮先把**面**量出来，
再收掉确认的一条。

## 一、面有多大

交互分支（A 键对人那段）从入口到执行器兜底是 **1739 行、214 个字符串字面量**，
里面 **约 110 个分支**。判别方法：分支体里有没有 `start_object_script` /
`say_branch_line` / `story_text` —— 有就是"让语料接手（手写只作兜底）"，没有就是
纯手写。列出来之后按前期名册（173 个前期 NPC 脚本，全部 runnable）对照，
前期会被拦下的分支是这些：

| 分支 | 前期相关 | 处置 |
|---|---|---|
| 果粉/球/道具类（`item.clone()`） | 全部地面球 | M749 已让执行器接手 |
| 训练家（`trainer_id`） | 全部训练家 | **已**：脚本带 `trainerbattle_*` 事件脚本时执行器优先（M588） |
| 化石那对（`DomeFossil`/`HelixFossil`） | 月见山 | **这一轮收掉** |
| Oak 的四个助手（`OAKS_AIDES`） | 2 号道路 | 待核（脚本可跑，另有 `goto_if_lt` 用例） |
| 跑鞋助手 / 教学老人 / 妈妈 / 比尔 / 24 号道路火箭队 / 博物馆向导 / 琥珀学者 | 前期 | 待逐个核 |

## 二、收掉的这条：月见山的化石

端口原来有一对 `mtmoon_fossil_ask` / `mtmoon_fossil_answer`（手写问答 + 给道具 +
另一只消失）。可原作这两个脚本（`MtMoon_B2F_EventScript_DomeFossil`/`…HelixFossil`，
data/maps/MtMoon_B2F/scripts.inc:53-93）**整条都能跑**，而且比手写版更全：

```
lock / faceplayer / msgbox …YouWantDomeFossil, MSGBOX_YESNO
goto_if_eq VAR_RESULT, NO, …DontTakeFossil
removeobject LOCALID_DOME_FOSSIL
giveitem_msg …ObtainedDomeFossil, ITEM_DOME_FOSSIL, 1, MUS_OBTAIN_KEY_ITEM
closemessage / special QuestLog_CutRecording / delay 10
applymovement LOCALID_MIGUEL, MtMoon_B2F_Movement_MiguelToHelixFossil
waitmovement 0 / copyobjectxytoperm LOCALID_MIGUEL
textcolor / playfanfare MUS_OBTAIN_KEY_ITEM
message …ThenThisFossilIsMine / waitmessage / waitfanfare
removeobject LOCALID_HELIX_FOSSIL
setflag FLAG_GOT_DOME_FOSSIL / setflag FLAG_GOT_FOSSIL_FROM_MT_MOON
release / end
```

其中**米格尔走位那两条序列**正是 M746 补进动作资产的东西（在那之前就算让语料接手
也走不动）。改成先 `start_object_script`，手写那对留作兜底。

测试 `mt_moon_fossil_is_one_of_two` 跟着改成"把场景驱动完"（新增助手
`drive_scene` 现在会**收集它看到的每一个框**），断言的台词也换成原作自己的
"All right. Then this fossil is mine!"。

## 三、电池

app **1204** / data **305** / content 24/24 / playthrough 11/11；审计三件套与
`--calibrate` 4/4 不变。

## 四、下一步（按顺序）

1. 继续按上面那张表逐个核：Oak 助手、跑鞋助手、教学老人、妈妈、比尔、24 号道路的
   火箭队、博物馆向导、琥珀学者 —— 判据是"执行器能不能整条跑 + 手写版有没有少做
   原作的事"。
2. 音频中间档（5–6 bit 自适应差分 + 2.7–3.2 倍率）。
3. Elite Four / Champion 的 mugshot。
