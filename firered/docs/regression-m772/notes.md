# M772 — 把「哪些 special 自写 gSpecialVar_Result」变成数据

M771 修掉那条 plain `special` 丢掉返回值的语义错时，名单是手写的三个名字。这轮把它变成
从原作源码扫出来的数据，并让运行期直接读它——将来任何脚本用到新的这类 special，端口不再
需要改代码。

## 一、做法

1. **抽取**（`scripts/extract_object_scripts.py`）：扫 `src/*.c`，收集所有出现
   `gSpecialVar_Result =` 的函数名，写成 `assets/scripts/specials.json`（本轮 **110** 个），
   并纳入既有的 `--check` 新鲜度校验。
2. **数据层**（`firered-data/src/object_scripts.rs`）：`special_writes_result(name)` 读这张表
   （`OnceLock` 惰性加载，形状与其它脚本资产一致）。
3. **运行期**（`game.rs` 的 plain `special` 兜底分支）：`value_special` 的返回值只在
   `special_writes_result(name)` 为真时写进 `VAR_RESULT`——M771 那三个手写名字随之删掉。
   注意 `ScrCmd_special` 自己不存任何 var（src/scrcmd.c:1350-1360），存哪儿是每个 special
   函数自己的事，所以"自写 `gSpecialVar_Result`"正好就是这张表。

## 二、审计与测试

- `verify_script_coverage.py` 多打一行：`specials that write gSpecialVar_Result: 110`——
  资产在那里、数字跟着走。
- `firered-data` 新增一条表测试：三个"脚本读 VAR_RESULT"的（`IsMonOTIDNotPlayers` /
  `IsSelectedMonEgg` / `GetNumMovesSelectedMonHas`）必须在表里；七个"只写字符串或别的
  var"的（`BufferMonNickname`、`GetDaycareCost`、`GetDaycareMonNicknames`、
  `MoveDeleterForgetMove`、`BufferMoveDeleterNicknameAndMove`、`GiveEggFromDaycare`、
   `ForcePlayerOntoBike`）必须不在——这条钉住的是"别把不该写的写进去"（M771 的笔记里
   解释过：姓名鉴定师脚本 `specialvar VAR_RESULT, IsMonOTNameNotPlayers` 之后紧跟
   `special BufferMonNickname` + `goto_if_eq VAR_RESULT, TRUE`，写了就破）。
- M770/M771 的 5 条真按键用例原样通过（数据化后行为不变）。

## 三、试过但没做的：VAR_RESULT 数据流审计

想把"读 VAR_RESULT 但上一次写它的是个不写 `gSpecialVar_Result` 的 plain special"这种
形状自动找出来（M771 的 bug 就是从这儿冒出来的）。原型跑了两版：

- 只看"同一标签内读之前没有写过"→ **269 处**，全是假阳性；
- 看"整张表里没有任何写"→ **65 处**，同样假阳性。

原因：VAR_RESULT 的绝大多数写入来自**宏**——`msgbox …, MSGBOX_YESNO` 的选择、
`trainerbattle_*` 的战果、`multichoice`、`checkitem` 之类，抽取器把它们展开成语句时并不
标记"写 VAR_RESULT"。要做这条审计，得先让抽取器给这些宏标上写集（`written_vars`），
那是另一轮的量。**留作跟进项**，本轮不做（避免给出一条全是噪声的审计）。

## 四、电池

- `cargo test -p firered-app --lib`：**1219 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**306 passed**（+1 条表测试）
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date（新资产在内）、校准 4/4、
  object scripts 1230 runnable 不变
