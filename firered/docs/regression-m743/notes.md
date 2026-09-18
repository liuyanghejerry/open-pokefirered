# M743 — 对话框的"生命"照原作：`message` 不再等按键，`waitmessage` 等的是打印机

M742 收掉最后一条 known-gap 之后，这一轮换到**执行层**：语料里 249 条 `message`
和 408 条 `closemessage` 之前都是"半执行"的，M565 的执行器把 `message` 当成了
`msgbox`。照原作拆开后，前期最常碰到的一类差别（商店、YES/NO 提问、送礼动画）
跟着对齐。

## 一、原作怎么说

- `ScrCmd_message`（src/scrcmd.c:1264-1272）只 `ShowFieldMessage(msg)` **就返回**：
  框子开出来，脚本继续往下跑，框子还留在屏幕上。
- `ScrCmd_waitmessage`（:1301-1305）等的不是按键，而是
  `IsFieldMessageBoxHidden`（src/field_message_box.c:128-135）——这个旗标是**框子
  自己的绘制任务**在 `RunTextPrinters_CheckPrinter0Active()` 变 FALSE 的那一帧置上的
  （`Task_DrawFieldMessageBox` case 2，:46-53）。也就是说：**打印完 = hidden**，
  停在下箭头等按键的那一帧仍然是 NORMAL。
- `ScrCmd_closemessage`（:1307-1311）`HideFieldMessageBox()`；
  `ScrCmd_release` / `releaseall`（:1235-1252）第一件事也是它。
- `msgbox text, type` 不是一条命令，是 `loadword 0, text` + `callstd type`
  （asm/macros/event.inc:1778-1781），而 `Std_MsgboxDefault` =
  `message` + `waitmessage` + `waitbuttonpress`（data/scripts/std_msgbox.inc:3-23）
  —— 所以 `msgbox` 等按键是对的，`message` 不等。

### 端口上的后果（改之前）

| 语料里的写法 | 原作 | 改之前 | 现在 |
|---|---|---|---|
| `message X` / `waitmessage` / `pokemart` | 问候语留在屏幕上，商店菜单当场开 | 先按一次 A 关框，商店才开 | 一致 |
| `message` / `waitmessage` / `multichoice` | 问题文字与选项同屏 | 先按键关框，再出选项 | 一致 |
| `message` / `waitmessage` / `playfanfare` | 送礼号角在刚出现的文字上响 | 先按键 | 一致 |
| `closemessage` | 关框 | 空操作 | 关框 |
| `release` / `releaseall` | 关框 | 只有解锁 | 关框 |
| 只有 `message`，没 `waitmessage` | 框留着，后面的命令照跑 | 等按键 | 一致 |

## 二、顺带修掉一个帧序问题：菜单的第一次输入要等下一帧

`message` 不再等按键之后，5 个测试立刻暴露了同一件事：脚本在**同一帧**里
`special ListMenu`（蓝华市民宅徽章讲解员、地鼠洞口的旗帜男、售票员的目的地列表、
莓粉商人的兑换表…）开出的菜单，被**这一帧的同一个 A** 选中了第一行。

原作不是这样：一帧的顺序是 `ReadKeys()` → `RunTasks()`（菜单任务在这里跑）→
主回调（脚本上下文在这里跑，src/main.c 的 AgbMain 循环）。所以脚本这一帧开的菜单，
**下一帧**才第一次读输入；而这一帧结束菜单（`ScriptContext_Enable`）时，脚本能在
同一帧接着跑。端口的 `update()` 原来把 overlay 的输入处理放在脚本 tick **之后**，
两件事都反了。

现在 `tick_script_overlay` 挪到 `tick_script_run` 之前（game.rs 的 `update`），
两条性质都对齐了，那 5 个测试不用改一行就过。

## 三、测试

- 新增 `a_message_does_not_wait_and_waitmessage_waits_for_the_printer`：拿
  `PalletTown_EventScript_FatMan`（两条语句：`msgbox … , end`）当靶子，用
  `stub_stmt` 把第一条换成 `message` —— 框子开出来之后**同一次 tick 就把 `end` 跑完**，
  `script_run` 变 `None`，这正是"`message` 不等"的直接证据；再把 `waitmessage` 单独
  停上去，等它自己（没有按键）放开；最后验 `closemessage` 和 `release` 都会关框。
- 改了三个测试助手/用例：`until_multichoice` 每次按键后给一帧空帧（不然菜单在
  "按下的那一帧"被下一次按键吃掉，测试永远看不到它）；商店那条用例改成"问候语
  留在屏幕上、菜单自己开"；取消分支的排空循环改成"按一下 + 空一帧"，避免脚本结束的
  那一帧被同一次按键重新触发对话。

## 四、顺手确认的一件"不需要做"

M742 笔记里"没做"的第 1 条（训练家卡页面显示资料）**其实不用做**：
`PrintProfilePhraseOnCard`（src/trainer_card.c:1236-1251）整段包在
`if (sTrainerCardDataPtr->isLink)` 里，`isLink` 只有连线卡（`GetCardType` 之外的
`SetPlayerCardData(..., isLink)` 路径，:1856-1869）才为真 —— 单机的训练家卡**不印**
资料。单机端口没有连线卡，这条从"没做"变成"不适用"。

## 五、电池

app **1201** / data **305** / content 23/23 / playthrough 11/11。

## 六、下一步（按顺序）

1. **背包满的整条路**：`ScrCmd_checkitemspace`（src/scrcmd.c:482-489，
   `CheckBagHasSpace`，两个参数都走 `VarGet`）在端口里还是"永远有地方"，而
   `Bag::can_add` 早就实现了容量；`giveitem` 也没走 `Std_ObtainItem` 的
   `VAR_0x8007` 分支与 `EventScript_NoRoomForItem`。前期用到它的地方不少
   （道馆 TM、博物馆琥珀、超级钓竿、SS 船票）。
2. `callstd` + `Std_*` 那十条（`data/event_scripts.s` 的 `gStdScripts`）：整条闭包
   38 个标签只差 `bufferitemnameplural`、`checkitemtype`、`yesnobox` 三条命令，
   补上之后 `giveitem`/`finditem`/`msgbox` 的提示与号角都能交回语料。
3. 音频 ADPCM（2–4 kHz 的 8 首提到 8 kHz+）；Elite Four / Champion 的 mugshot。
