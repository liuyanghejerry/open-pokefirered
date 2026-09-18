# M742 — 训练家卡资料：常磐中心那位女士的语料脚本真的跑起来了

M741 把她记成 known-gap（"需要 `special ShowEasyChatScreen` 和资料字段"）。这一轮
把她**收掉**：`MysteryEventClub_EventScript_Woman` 现在整条由语料执行，前期范围里
不再有任何 known-gap。

顺带修掉一个把这件事藏了两轮的抽取器 bug，并把"文本标签缺失"从静默变成有记录。

## 一、原作流程（`data/scripts/mystery_event_club.inc`）

```
MysteryEventClub_EventScript_Woman:      lock / faceplayer
  goto_if_eq GAVE_PROFILE(VAR_TEMP_1), TRUE -> EventScript_AlreadyGaveProfile
  goto_if_set FLAG_SYS_SET_TRAINER_CARD_PROFILE -> EventScript_GivenProfileBefore
  msgbox Text_IdLoveToHearYourProfile -> EventScript_AskForProfile
EventScript_AskForProfile:               message/waitmessage + multichoice 18,6,
                                         MULTICHOICE_YES_NO_INFO_2,FALSE
  VAR_RESULT 0 -> EventScript_AcceptGiveProfile   (msgbox Text_WhatsYourProfile)
  …1 -> decline / 2 -> EventScript_ProfileInfo (Text_ExplainProfile)
EventScript_GiveProfile:                 setvar VAR_0x8004, EASY_CHAT_TYPE_PROFILE
  call Common_ShowEasyChatScreen         fadescreen / special ShowEasyChatScreen /
                                         fadescreen / return
  goto_if_eq VAR_0x8004, 0 -> EventScript_GaveSpecialProfile
  goto_if_eq VAR_RESULT, FALSE -> EventScript_CancelGiveProfile
  goto_if_eq VAR_RESULT, TRUE  -> EventScript_GaveProfile
EventScript_GaveProfile:                 setvar VAR_TEMP_1, TRUE; setvar VAR_0x8004, 0
  special ShowEasyChatMessage; waitmessage; delay 80;
  msgbox Text_ProfileSaysSomethingAboutYou; release; end
```

### 三个必须照抄的语义

- **字段数是四，不是六。** 资料模板是 `sEasyChatScreenTemplates` 的
  `EASY_CHAT_TYPE_PROFILE` 行（`src/easy_chat_2.c:310-320`）：`numColumns 2 ×
  numRows 2`，`numWords = numColumns * numRows`（`:429`），与
  `TRAINER_CARD_PROFILE_LENGTH`（`include/constants/trainer_card.h:4`）一致，
  游戏自己的说明也是 "A profile is written using four words or phrases"。
  六是 **battle start/won/lost** 的三行模板。（M741 的笔记里写成"六段词"，已更正。）
- **`VAR_RESULT` 是 `WasEasyChatSaved`**：确认时 `Confirm_HandleYesNoMenu` 写
  `gSpecialVar_Result = HasECMessageChanged()`（改了才写，没改不算写），取消时
  `Cancel_HandleYesNoMenu` 写 0。端口原来的 `wrote = message_changed()` 正好是这个
  语义。
- **`VAR_0x8004` 与旗标在"界面拆除"时写**，不在 `ShowEasyChatMessage` 里
  （`Task_RunEasyChat` 的最后一态，`src/easy_chat_2.c:191-198`）：

  ```c
  if (data[EZCHAT_TASK_TYPE] == EASY_CHAT_TYPE_PROFILE) {
      FlagSet(FLAG_SYS_SET_TRAINER_CARD_PROFILE);
      CompareProfileResponseWithPassphrase();   // VAR_0x8004 = 与口令是否不同
  }
  ```

  口令是 `MYSTERY EVENT IS EXCITING`（`sECPhrase_MysteryEventIsExciting`），比较的
  是**玩家当时界面里的四个词**（`ecWordBuffer`），保存与否都写；相同 → `VAR_0x8004=0`
  → 脚本走 `EventScript_GaveSpecialProfile`（"Oh, I've heard that before…"）。
  这一轮之前，端口把这段比较塞在 `special ShowEasyChatMessage` 里，用**已保存**的
  资料比较 —— 都是偏差，已按原作改正。

- **`ShowEasyChatMessage` 只排版**：`ConvertEasyChatWordsToString(dest, words,
  columns, rows)`（`src/easy_chat.c:188`）一行一 screen 行、行内以空格相连，未定义的
  词既不出字也不出空格；资料是 2×2，所以读回来是 `"W1 W2\nW3 W4"`。端口原来只是
  `words.join(" ")`。

## 二、抽取器 bug：单冒号标签

`data/scripts/*.inc` 里的文本标签用**单冒号**（`Text_IdLoveToHearYourProfile:`，
`mystery_event_club.inc:111`），而 `scripts/extract_texts.py` 只认 `::`。于是这位
女士的 13 条台词一条都没进 `assets/text/lines.json`，她的脚本在第一条 `msgbox` 就
走到"文本缺失 → 结束"的兜底分支：没有对白、没有报错，`script_run` 直接变 `None`。
（脚本侧抽取器早已修成 `:{1,2}`，文本侧漏了。）

- `extract_texts.py`：标签识别改成 `::` 或"单独成行的 `Name:`"，`.string` 片段照收，
  末尾的 `if v` 过滤仍然把"没有文本的脚本标签"排除。**+13 条**，语料 5565 → 5577。
  `--check` 通过。

## 三、把"静默"改成"有记录"

`msgbox`/`message` 的标签不在语料里时，执行器仍然是"结束这条脚本"（`ScriptFlow::Done`
就是原作的空箱），但现在会：

- 记进 `FireRedGame::script_text_gaps`（每个标签一次，测试可断言）；
- debug 构建下往 stderr 打印 `script text gap: `X` is not in the corpus`。

审计那边（`verify_script_coverage.py`）本来就会对 runnable 脚本报
`text label missing from the corpus` —— 这一轮之前也没跑出来，因为她的脚本当时还
不是 runnable。两条路互补：审计管"能不能跑"，运行时的记录管"跑到了却发现没词"。

## 四、审计收口

- `verify_script_coverage.py`：`EARLY_KNOWN_GAPS` 清空（机制保留，等下一个），
  现在报 **`early-game scripts: none missing (34 maps in scope, 8 hand-written)`**
  与 **`story_text rows reproducible from the corpus: 191 (0 problems)`**；
  `--calibrate` **4/4**。
- `object scripts: 1250 seen, 1250 compiled, 1225 runnable`。

## 五、测试

新增三个、改两个：

- `the_profile_woman_records_the_trainer_card_profile`：从 (13,3) 面对她按 A，
  走到 `multichoice` 取 YES，进资料界面（`count == 4`），B 取消 → `VAR_RESULT 0`、
  旗标置位、`VAR_0x8004 == 1`、资料仍为空，随后 `EventScript_CancelGiveProfile` 的
  原句出现；再谈一次则走 `goto_if_set` 的"又见面了"分支。
- `the_profile_woman_writes_the_profile_through`：四个字段各填同一个词（A 开组表 /
  A 开词表 / A 落词，光标 Down→Right→Up 走 2×2），START→YES 保存 → `VAR_RESULT 1`、
  资料四条、`ShowEasyChatMessage` 读回 `"BAG BAG\nBAG BAG"`、结尾
  `Text_ProfileSaysSomethingAboutYou`。
- `a_msgbox_with_a_label_the_corpus_lacks_is_recorded`：缺失标签被具名。
- 新增测试助手 `talk_to_profile_woman` / `fill_profile_field` / `until_multichoice`。

## 六、电池

app **1200** / data **305** / content 23/23 / playthrough 11/11；审计三件套与
`--calibrate` 如上。

## 七、没做（明确的下一步候选）

1. **训练家卡页面显示这四条资料**：`src/trainer_card.c` 的 profile 页
   （`TRAINER_CARD_PROFILE_LENGTH` 条、13 字符一行）还没画；`FLAG_SYS_SET_TRAINER_CARD_PROFILE`
   现在有了置位点，卡片那边接着用。
2. `message` + `waitmessage` 的等待语义：端口把 `message` 当 `msgbox`（等按键），
   原作 `message` 只开打印机、`waitmessage` 等打印完 —— 这一轮没动它。
3. 音频 ADPCM（2–4 kHz 的 8 首提到 8 kHz+）；Elite Four / Champion 的 mugshot。
