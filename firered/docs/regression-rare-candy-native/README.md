# 神奇糖果的原生队伍流程

2026-10-24。普通 START 背包的 RARE_CANDY 接入原生 Party → PSA → Party，
显示等级与两页能力，然后处理该等级的招式、进化及返回 Bag。
`party_candy`、`party_candy_windows`、`party_candy_host` 分别持有父任务、
窗口与 Summary／进化交接；`game.rs` 仍为 475 行。

## 行为

- 100 级提示无效，蛋不能选择；取消不改队伍、背包或 Quest Log。
- 使用前和 PSA 中不提前升级。正常动画完成或 A/B 跳过后，才增加一级、
  设置该等级经验、重算能力、调整友好度、记录 UsedItem、扣除一颗糖果。
- 濒死队员恢复新旧最大 HP 的差额；差额为零时按原作恢复 1 HP，包含
  Shedinja。保留异常状态，其他队员不变。
- 升级提示使用原始控制文本，不追加通用按键暂停。原作此处使用由父任务
  轮询的 fanfare 计数器；统计页必须等音乐门禁与打印结束，再响应新的 A/B。
- 第一页为增量，第二页为总值；没有新按键时保持当前页。能力窗口内容位于
  `(152, 8, 80, 88)`，顺序为 HP、攻击、防御、特攻、特防、速度，行距 15。
  原始 MAX. 与符号字体切换、数字对齐及 VBlank 发布均保留。
- 两页确认后按原始顺序逐个尝试当前等级的招式；空槽写入 MOVE／PP，
  保留原作不会清理的空槽 PP bonus。已知招式按调用它的任务继续。
- 满四招时使用真实 Summary 选择器：取消后询问是否停止，可重试；
  HM 不能遗忘。Poof 打印完成后才替换所选槽，清零该槽 PP bonus。
  同级多招、每次学招 fanfare 和确认键分别推进，不重复扣糖果或记账。
- 学招结束后才检查普通进化，保留 Everstone 门禁。进化直接接现有场景，
  跳过旧调用方的额外升级提示；B 取消也保留升级和已消耗的糖果。
  提示使用昵称，图像和叫声继续使用种族。完成或取消都返回原生背包。

## 原作依据及对照边界

参考 pret/pokefirered 固定提交
`037335f4c725d7c9aecdac87066f2002b4bd7e14` 的 `party_menu.c`、
`pokemon.c`、`sound.c`、`evolution_scene.c`、道具效果表和原始字符串。

`tools/compare/reproduce_rare_candy_original.py` 核对实际文件与固定提交后，
原样提取两个能力窗口函数及七个 Party 父回调：

- 1,998 个窗口案例比较原作文字参数生成的像素，覆盖总值 1–999，
  增量 0、±1、±9、±10、±99 和有符号差值。
- 1,792 个父回调案例覆盖当前任务、fanfare／打印器门禁、按键组合、
  无招式／已知／空槽／需替换的学习结果，以及进化目标是否存在。
- O0、O2、ASan／UBSan 均一致，17 个独立重生成文件逐字节一致。
  可复现 C、输入及期望值位于 `assets/rare_candy_native/`。

服务替身明确提供打印器／音乐完成状态、学习结果和进化可用性；窗口对照的
十进制编码也是替身。它们不能证明完整 PokemonUseItemEffects、资源分配、
真实音频时长、整个进化场景或原 ROM 视频等价。能力计算、友好度及进化条件
复用现有游戏实现，本次由集成案例检查关键边界，未生成全部数值的独立 C 对照。

## 测试与实际输入

62 项唯一的相关回归通过：12 项 Rare Candy 筛选和 50 项药品／PP／TM／
背包回归。最后扩展能力窗口矩阵及修正进化昵称后，重新构建并通过全部
12 项 Rare Candy 测试。使用 32 MiB 测试线程栈和隔离运行目录；未跑全量。
此前七项中心／复活／城都／Studio 失败不在本次已解决范围。

受控 Game 测试覆盖濒死、满级、蛋、取消、Soothe Bell／Luxury Ball／地区
友好度组合、Everstone、Shedinja、同级两招、Summary 取消／重试／HM 拒绝／
替换、第二招放弃，以及 Caterpie 进化成功后的 Harden 和取消路径。
这些队伍夹具属于测试，不冒充未编辑的实际游玩存档。

Linux debug-server 与 Web debug 构建通过。两端从同一实际拾取并普通 SAVE 的
存档使用神奇糖果：濒死 Oddish 19→20、HP 0→2／51、经验 5460、友好度
106→109，数量 1→0；正常动画结束前数据不变，两页各自等待新按键。
Linux 记录 268 个活动 PSA 回调。普通 SAVE 12→13，冷加载再 SAVE 13→14；
队伍、背包、PC、金钱、位置、旗标、变量和统计等 12 类数据两端一致。

另从既有 `m33h_cerulean` 游玩检查点的私有分支正常行走、拾取隐藏糖果并
SAVE，得到带昵称 ODDISHAAAA 的 20 级队员。Linux 验证升到 21 级后正常
进化成 Gloom，以及 B 取消仍为 Oddish；两者均保留昵称、招式、其他队员和
单次消耗，正常 SAVE 1→2。原检查点所属的 Route 9 导航验证曾失败；本次
没有把那次失败改记为通过，也没有注入位置、队员或道具。

网页进化成功与 B 取消也分别通过，普通 SAVE 1→2、冷加载再 SAVE 2→3。
两个分支的 12 类关键存档字段都与对应 Linux 分支一致。三次网页场景各自
两次实际加载的 WASM 散列均与最终构建一致，无页面错误。已检查能力页、
升级提示、动画、进化昵称及返回画面；SwiftShader 此次只作功能验证，
不宣称稳定 60 FPS。

升级提示的“空白截图”疑点已排除：重新读取原始 PNG 后，四张旧截图和
八张新增截图的文字区域像素散列完全相同，连续 156 次 WebGL 上传均含
344 个原分辨率文字深色像素。原生连续 16 帧及四张有窗口浏览器截图也一致。
未为这一视觉误判改动生产绘制代码；独立的非保留 WebGL canvas 读回黑图
不能作为画面缺字的证据。

证据目录：
`/home/jerry/develop/firered-recreation-validation-20261019/rare-candy-native-20261024/`。
包括 `tests-final.log`、`prior-50-tests.log`、`oracle-final/`、
`native-final/`、`web-final/`、`cross-platform-final.json`、
`acquire-evolution-1/`、`native-evolution-accept/`、`native-evolution-cancel/`
以及 `web-evolution-accept/`、`web-evolution-cancel/`、
`evolution-cross-platform.json` 和 `web-gl-review/`；
早期失败的构建、测试与导航日志均保留。范围清单见本目录 `acceptance.json`。

## 尚未完成

完整进化场景的初始化／任务优先级／OAM／VRAM／DMA、ROM 像素与音频仍需
逐项审计。现有 EvolutionScene 的复用和两种返回验证不能替代完整进化验收。
Berry Pouch USE、进化石、圣灰、隐藏道具旧拾取通知，以及全部主线／支线／
活动剧情仍需继续。神奇糖果的所有数值组合、任务／资源失败和 Quest Log
回放期间的音乐门禁也未获得完整原作对照；整体复刻未完成。

用户存档与 ROM 散列未变，点击移动保持关闭，未提交或部署。
