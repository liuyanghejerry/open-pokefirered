# 场地 TM CASE 与招式学习

2026-10-22。普通背包中的 TM CASE 现已接入 USE／GIVE／EXIT，注册道具的
SELECT 入口也使用同一原生列表。此批接通菜单和数据流程，完整教学动画尚未完成。

2026-10-23后续已接入PSA教学／遗忘场景，更新范围、原作对照及双端验证见
[教学动画接线](../regression-tm-learning-animation/README.md)。下文保留本批
当时的覆盖范围；完整GBA资源装载与ROM整帧对照仍未完成。

## 实现范围

- `party_bag_tm` 持有 Field 上下文菜单、输入优先级、无队伍和 HM 给予限制；
  `tm_context_render` 使用现有原作窗口、字体和边框资源绘制选中说明及操作菜单。
- `party_bag_field_tm` 保存原背包外壳，管理进入、选人、教学、重新打开 TM 列表
  和返回场地。普通打开返回原背包，注册打开返回场地；退出后保留列表位置。
- USE 进入现有原生队伍与遗忘招式流程，兼容性读取机器学习表，显示
  ABLE／NOT ABLE／LEARNED。满四招时支持放弃、重新考虑、Summary 取消和指定行替换。
- 成功教学消耗一份 TM；HM 保留。只重置被替换招式的 PP Up，按原作规则增加
  亲密度，记录 UsedItem Quest Log；TM 路径不写教学 NPC 使用的 VAR_RESULT。
  濒死宝可梦可学习兼容招式。已有招式、不兼容和取消路径不消耗机器。
- GIVE 复用现有队伍选物流程。修复 Field 入口携带 `Some(Action::None)`，
  导致选人页第一下确认／取消被吞掉的问题。

## 独立原作依据与回归

`tools/compare/reproduce_tm_field_context_original.py` 从上游
`037335f4c725d7c9aecdac87066f2002b4bd7e14` 提取并执行六个原作 C 函数：
`Menu_MoveCursorNoWrapAround`、`Menu_ProcessInputNoWrapAround`、
`Action_Use`、`Action_Give`、`Action_Exit`、`Task_ContextMenu_HandleInput`。
生成的 [manifest](../../assets/tm_case_field_native/manifest.json) 和 840 个案例
覆盖普通／受限菜单、光标边界、TM／HM、队伍数量、busy 状态和组合按键。
Rust 逐项对照选择结果、光标和 SELECT 音效调用数。

这组原作依据只证明菜单决策和按键顺序；不证明打印、淡入淡出、教学动画或整帧像素。
受控集成测试另外覆盖取消、GIVE、无队伍错误、濒死教学、已有／不兼容招式、
TM 消耗、HM 保留、亲密度、PP Up、Summary 返回和注册 SELECT 后的场地控制。
连同既有背包、商店、存储、教学回归共 **207 项通过，0 失败**；未运行全量测试。
Linux debug-server 和网页 debug 构建通过。

## 真实存档验证

输入源是前批真实华蓝商店存档，SHA256：
`5c3b5c831f207ea232333c553bce8c2697a11aebe89c99101e4d31bdcc76d16e`。
使用方向键和 A/B，走过被盗房屋、打败火箭队、取得一份 TM28，再通过 START→SAVE
保存，次数从 6 到 7。没有传送、状态注入、存档编辑或 debug save。
Linux 探针通过调试协议发送 `press`／`press_sequence` 并推进游戏帧；网页
探针使用 Playwright 键盘事件。这里的按键验证指走实际输入处理和游戏菜单，
不宣称手工操作或 Linux 系统级键盘事件。
两端教学验证共用该普通保存结果，SHA256：
`bac769a12f94b8b5072db2fdc7fa0c2698b1f7a887a720ab49a3c1452fb2bf97`。

Linux 验证通过：

1. EXIT 留在列表；USE 和 GIVE 选人取消后队伍、库存不变。
2. TM03 给予首只宝可梦，再从队伍 ITEM→TAKE 取回。
3. 火恐龙选择 TM28，先拒绝替换、拒绝停止教学，再到 Summary 选择第二行，
   用 DIG 替换 SCARY FACE，PP 为 10，亲密度增加 1。
4. 只有 TM28 消耗一份；TM03 和 TM39 各一份、其他宝可梦和金钱不变。
5. 普通 SAVE 次数 7→8，独立进程冷加载保留教学结果，TM 导航重置并重建列表。
6. 再以教学后的普通存档启动新进程，执行 START→SAVE，次数 8→9。
   序列化后的完整队伍、电脑箱、背包、金钱、旗标和变量与输入相同；统计值
   只增加保存次数。该检查不以调试界面显示的招式名代替完整存档比较。

网页同一菜单／教学流程通过。通过标题 Continue 进入真实存档（B 跳过 Quest Log），
完成上述取消、给予／取回、替换、普通 SAVE 7→8，刷新后再次 Continue，
教学结果和库存保留，TM 导航重置。页面 errors 为空，点击移动关闭；两次
实际下载的 WASM gzip 摘要均与本地构建一致：
`d07df29f34ca6db9f3392882d74abed184e4b7befb26161d5d290ff4829bdf8d`。
另外启动全新的隔离浏览器，以刚才普通保存的结果进入标题 Continue，再执行
SAVE 8→9；完整队伍、电脑箱、背包、金钱、旗标和变量保持一致，统计只增加
保存次数。两端分别完成冷加载后的重新序列化比较。
已目视检查上下文菜单、选人、替换问题、Summary 指定行及教学后的列表；
主流程无头软件渲染期间观察到约 10–30 FPS，结束 27 FPS，不作性能通过声明。
原始按键、状态、截图、构建日志和测试结果位于：

- `/home/jerry/develop/firered-recreation-validation-20261019/tm-case-field-native-20261022/`
- `/home/jerry/develop/firered-recreation-validation-20261019/tm-case-field-web-20261022/`

保留失败记录：首次 Linux 探针使用了错误的调试字段名；第二次错选火恐龙不能
学习的 TM39，游戏正确拒绝且未消耗道具。改用真实剧情取得的 TM28 后通过。
网页首次探针在慢速文字尚未打印完时超时，失败画面仍处于正常打印状态；
该次无页面错误、没有消耗 TM，后续探针扩大等待预算。
第二次完成教学和普通保存后，探针误把背包对象当作数组而报错。实际存档结构
是 `bag.kind` 与 `bag.slots`，已修正检查。Linux 的原断言也曾仅比较对象键名，
现已使用保留的两份真实存档补验完整 slots，确认仅移除 TM28；无需修改存档。

主流程的一张“停止学习？”截图没有 YES/NO 框，而同次状态显示窗口已发布。
另开真实源分支，只通过按键抵达该问题，停止输入后立即与等待 1 秒各截图一次，
两张均正常显示 YES/NO，已目视，未复现持续漏画。网页观察状态在 update 末尾
发布，draw 独立执行，因此将首次现象判断为采样时机差异，而非已证明的绘制缺陷；
证据位于网页目录的 `visual-stop/`。此复查没有修改游戏代码或保存数据。

## 尚未完成

- 原作 `pokemon_special_anim.c`／`pokemon_special_anim_scene.c` 的教学机、
  遗忘、缩放、粒子、音效与回调时序尚未接入。当前教学仍借用已有教学 NPC 的
  队伍文字／遗忘流程；事务成功不能当作该动画复刻完成。
- 普通 START→BAG 仍是旧五页界面，尚未迁移到原作三口袋任务与装载流程；
  返回此界面的淡入、资源重建也未作原作逐帧验收。
- 上下文菜单的完整 VRAM／OAM 所有权、原作 ROM 整帧像素、所有特殊天气／
  场地返回条件尚未证明；受限菜单只做 C 对照和受控测试，不代表联机验收。
- HM 保留、濒死兼容教学、已有招式和注册 SELECT 当前有受控测试；没有将这些
  分支全部作为真实存档双平台流程跑过。本批没有性能、可听音频或整游戏验收。

汇总见 [acceptance.json](acceptance.json)。本批验证前后 647 份 Rust 源码摘要
一致；默认存档和 ROM 不变。本批仅使用本地预览，未提交或部署。
