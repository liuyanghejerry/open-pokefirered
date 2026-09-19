# M771 — 富希亚 MOVE DELETER 回语料，外加一条 plain `special` 的语义修正

富希亚 3 号民居的忘却爷爷此前也是手写一条龙（自造问候 / 自造"哪一只" / 自造确认框）。这轮
让他跑 `FuchsiaCity_House3_EventScript_MoveDeleter`。过程中撞到并修掉了一条**端口级**的
语义错：plain `special X` 以前把返回值丢掉。

## 一、原作执行层（照抄用）

- 脚本（data/maps/FuchsiaCity_House3/scripts.inc:4-56）：问候 YES/NO → `ChoosePartyMon`
  + `waitstate` → `IsSelectedMonEgg` → `GetNumMovesSelectedMonHas` → "哪一招?" →
  `fadescreen` + `SelectMoveDeleterMove` + `fadescreen` → `goto_if_eq VAR_0x8005,
  MAX_MON_MOVES`（退回就回队伍页）→ `BufferMoveDeleterNicknameAndMove` → 确认 YES →
  `MoveDeleterForgetMove` + `MUS_MOVE_DELETED` 的 fanfare。
- special 都在 src/party_menu_specials.c：`SelectMoveDeleterMove`（:44-49，
  `ShowSelectMovePokemonSummaryScreen(..., PSS_MODE_FORGET_MOVE)`；它**不跟 waitstate**——
  ROM 是把主回调换走，靠回场时重新使能脚本上下文）、`GetNumMovesSelectedMonHas`
  （:51-59，自己写 `gSpecialVar_Result`）、`BufferMoveDeleterNicknameAndMove`（:61-68，
  只写字符串）、`MoveDeleterForgetMove`（:92-100，`SetMonMoveSlot(MOVE_NONE)` +
  `RemoveMonPPBonus` + `ShiftMoveSlot` 逐个下移）、`IsSelectedMonEgg`（:102-108，自己写
  `gSpecialVar_Result`）。

## 二、撞到的那条语义错（这轮的重点）

端口的 plain `special X` 原来把 `value_special` 的返回值**丢掉**（注释写着 "the value is
just thrown away"）。但 ROM 里写 `gSpecialVar_Result` 的是**每个 special 函数自己**——
`IsSelectedMonEgg`、`IsMonOTIDNotPlayers`、`GetNumMovesSelectedMonHas` 都是这样，脚本紧跟
一条 `goto_if_eq VAR_RESULT, TRUE`。丢掉之后这些判断全部读的是**上一次**写的 VAR_RESULT。

于是：
- 忘却爷爷的"蛋不能忘招"检查永远为假（`VAR_RESULT` 还是上一步的物种号）——本轮的测试第一版
  就是这么暴露出来的；
- M770 的姓名鉴定师里那条 `IsMonOTIDNotPlayers`（plain）同样失效，只是那条测试当时用
  "OT 名不是玩家"的路径蒙对了。

修法：在 plain `special` 的兜底分支里，对**自己写 `gSpecialVar_Result` 的那几个**写一次
VAR_RESULT（名单：`IsMonOTIDNotPlayers` / `IsSelectedMonEgg` /
`GetNumMovesSelectedMonHas`）。其余不能写——`BufferMonNickname`、`GetDaycareCost` 这类只写
字符串或别的 var，写了反而会把脚本要读的 VAR_RESULT 冲掉（姓名鉴定师脚本里
`specialvar VAR_RESULT, IsMonOTNameNotPlayers` 之后紧跟 `special BufferMonNickname` +
`goto_if_eq VAR_RESULT, TRUE`，正是这个形状）。

**留一个跟进项**：还有多少脚本是"plain special + 紧跟读 VAR_RESULT"取决于那些 special 的
C 函数是否自写 `gSpecialVar_Result`——这值得给 `verify_script_coverage.py` 加一条数据流
检查（本轮没做）。

## 三、端口还改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| A 键分支 | 直接进手写 `move_deleter_interact` | 先试语料脚本，不成就回手写（与 M768-M770 同一政策） |
| special | 无 | 五个都落地；`SelectMoveDeleterMove` 开 `ScriptOverlay::DeleterSummary` 并**自己**让脚本 run 停下（脚本没有 `waitstate`） |
| 选招式屏的答案 | 手写的确认框 | `deleter_script_driven` 时写 `VAR_0x8005`（退回写 `MAX_MON_MOVES`=4）并清 overlay，脚本 `waitstate` 接着跑 |
| 一格输入门 | — | 摘要屏在 special 之后的**下一帧**才开（`pending_deleter_summary`）：关掉"哪一招?"框的那次 A 不能顺手把招式也选了（overlay 的 tick 跑在脚本前面，这个门在别处是自动的） |
| 常量表 | — | `token_value` 补 `MAX_MON_MOVES` = 4（否则 `goto_if_eq VAR_0x8005, MAX_MON_MOVES` 恒等于 0，退回分支永远不成立） |
| 抽取器 | — | `SPECIALS` +5，重生成：该 NPC 从 `runnable: false` 变 true（object scripts 1229 → **1230**，gap 列表 21 → **20** 条） |

## 四、留着的差距

1. 手写那条（`move_deleter_interact` 等 + `PartyPick::MoveDeleter` + 两个 `ChoiceAction`）
   按同一政策留作兜底。
2. 选招式屏的答案写法：端口用 `DeleteMovePick` 通道 + `deleter_script_driven` 分流，ROM 是
   `SelectMoveDeleterMove` 换回调；行为一致，接线不同。
3. 上面那条"plain special 自写 VAR_RESULT"的名单目前是手写的三个名字；将来应改成数据驱动
   或加审计。

## 五、电池

- `cargo test -p firered-app --lib`：**1219 passed / 0 failed / 5 ignored**（两条既有用例改成
  真按键跑语料；姓名鉴定师的拒绝用例改成"OT 名是玩家的、只有 id 是外人"以钉住上面那条修正）
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts 1230 runnable、
  gap 列表 21 → **20** 条、校准 4/4
