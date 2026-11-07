# 商店复刻：交易汇总与普通存档验证（2026-10-22）

商店尚未完成原作验收。入口、原生出售容器与出售窗口同步已接入；
最新一轮接入原作购买消息回调、收据结束扣款和下一 VBlank 的金额发布。

## 当前实现与原作依据

固定原作 `pret/pokefirered@037335f4c725d7c9aecdac87066f2002b4bd7e14`：

- `shop.c` 三项 BUY／SELL／SEE YA!；内容矩形 tile(2,1)、12×6，行距16。
  `menu.c:369` 入口使用 JOY_NEW，A、B、上、下优先级，不循环，不长按重复。
- `item_menu.c:1787–1960` 出售保留不可售物品，价格零时打印原拒收文字；
  单件直接确认，多件数量不超过99，取消数量／NO／B 返回背包。
- `tm_case.c:1157` 的 TMCASE_SELL 选择回调现接入同一销售任务；HM 保留在
  列表并拒收，TM 最后一份售出后重建列表。树果袋使用自己的原生容器与返回回调。
- `menu_helpers.c:169` 数量输入比较整个方向键掩码；斜向不调整，未变化的
  上下限仍允许 A/B。确认菜单按 A/B 优先于方向键处理。
- `Task_SellItem_Yes` 先打印收据，`Task_FinalizeSaleToShop` 在打印结束后
  才移除物品、加钱、播放 SE_SHOP。当前按此顺序执行，金额封顶999999。
  RecordItemTransaction 现已接入，会话退出时才写入 Quest Log。

`shop_inventory.rs` 复用现有原生 owner／Resources 的装载、口袋切换、滚动、
退出与 VBlank；不是在旧商店表上画背包外观。`shop_sell.rs` 使用已经提取的
原作字符串字节与 MailMessage 打印器，含拒收末尾的 PAUSE_UNTIL_PRESS。
退出买卖列表仍先显示返回询问、回到入口，入口退出后继续店员原脚本告别。
Python shop_sell 通过真实入口、口袋与容器行导航，等待打印回调后确认。

## 购物会话记录

`quest_log_shop.rs` 对应 shop.c 的两个 sHistory 槽位，按首次交易类型顺序分配，
分别累计买／卖数量与原价金额，数量封顶999、金额封顶999999。相同道具的第二次
交易也设置 multiple 标记；钱包封顶时仍记录名义售价，不能改记实际钱包增量。
`ShopMenu` 在打开时保存原生地图区域号，列表／入口之间往返不会重置或提前写出。
入口 B／SEE YA! 才交给已有 record_quest_log_event，沿用原有录制准入与场景快照。

编码顺序按 RecordEvent_BoughtItem／SoldItem：物品、总量、金额高16位、低16位、
区域、标记，都是原生十字节 payload；购买标记强制 TRUE，出售保留实际重复标记。
未知自定义地图区域不伪造地点；退出时报告明确 gap。

购买现在检查 AddBagItem 是否成功，成功才扣钱并累计交易；容量拒绝不扣钱，
也不写历史。仍保留底层 AddBagItem 可能提前安装道具容器的原作部分副作用。

独立 C oracle 位于 `assets/shop_history_native/`，固定原作四个函数与结构体逐字
提取并附来源／摘要。64 会话共3136状态，与 Rust 的两槽状态及全部事件字节一致。
这是汇总／编码证据，不替代游戏内任务时序或场景准入验证。

最新证据：`/home/jerry/develop/firered-recreation-validation-20261019/shop-history-native-20261022/`。

- 104 项应用定向回归、2 项数据回归、71 项 Python 回归通过；没有全量套件结果。
- 原生构建与 Web 编译通过；683 个源码／清单文件构建前后摘要一致。
- 游戏内测试证明返回入口不提前写出、先卖后买保持38→37顺序、重复购买合并，
  空访问及容量拒绝不记录，名义金额不受钱包封顶影响，事件经序列化保留。
- `live/report.json`：最终 Linux 二进制从小霞真实普通存档副本正常移动到柜台，
  卖解毒药1、买回1。退出前导出无交易事件；退出后执行真正 START→SAVE，
  `live/save.json` 的保存次数5→6，事件为38(解毒药1/50元/区域91/单次)与
  37(解毒药1/100元/区域91/购买标记TRUE)。钱包3560→3510，队伍／flags不变。
- 独立冷进程加载普通保存文件的字节一致副本，再导出核对，两事件仍完整，保存
  次数仍6。没有修改输入存档或使用 setter／传送；保存只发生在隔离 CWD。
  这是普通保存／冷加载字节验证，尚非标题 Continue 的 Quest Log 画面回放验收。

## 窗口与发布时序

`shop_sell_windows.rs` 持有 Money／Quantity／YES/NO 的 CPU TextWindow 像素和
独立可见副本；绘制不再直接读取当前金钱、数量或选择。Copy 请求在下一次
VBlank 发布，文字打印器可见副本也由窗口持有，释放 CPU 打印器不会提前擦掉画面。
数量框改用原作用户边框、FONT_SMALL、(4,10)／(56,10) 文字原点和六位金额格式。
数量箭头中心为原作(152,72)/(152,104)，16×16 素材左上角(144,64)/(144,96)。

收据提交重建列表并安排当前回调的 BG 复制，金额与列表在同一次 VBlank 可见；
提交前后维持选中光标、不重建滚动箭头。确认收据后才恢复导航，不再重复重建列表。
TM CASE 原先 view(true) 仍引用 CPU rows，现将 rows／maxShowed 也分离为 VBlank
可见副本。拒收分支不再错误显示 MONEY 窗口。

## 上一轮窗口同步验证

窗口证据目录：`/home/jerry/develop/firered-recreation-validation-20261019/shop-sale-window-native-20261022/`。
`receipt.json`、681 个 Rust／清单文件的 source-before／source-after 摘要和冻结二进制
证明本轮构建及验证使用的源码保持一致。

- 73 项背包／容器／商店／MoneyBox 定向回归全部通过，未运行全量套件。
  其中普通背包、TM 和树果收据均检查实际帧缓冲：提交当帧金额／列表仍旧，下一
  VBlank 一起改变；另检查数量、YES/NO 像素和取消后的已发布文字。
- 71 项现有 Python 回归通过，wasm32 无默认特性编译通过；不是浏览器验收。
- bag-atomic-commit/published、tm-atomic-commit/published、quantity、reject 等
  实际 Game::draw 截图已目视。均为受控测试，不将其当作真正主线经济边界证明。
- `live/report.json`：最终新 Linux 二进制再次从小霞真实普通存档副本出发，
  正常走进柜台，卖解毒药1再买回1，3560→3510、3→2→3，队伍／flags不变。
  无 setter、传送、存档编辑；未验证普通菜单 SAVE。首次冻结副本缺执行权限，
  未启动游戏，保留 launch-permission-failure.log，补权限后从原存档完整重跑成功。
- 上一轮出售任务证据仍保留在 `shop-sale-native-20261022/`，其 receipt.png
  中的“新金额、旧列表”是本轮修正的旧问题，不能混作当前画面。
- TrainerTower 柜台测试的旧失败此前已用修改前二进制复现。本轮未列入通过项目，
  其 ON_FRAME Enter 与旧测试初始化仍需单独处理。


## 购买消息、扣款与桌面 Web 验证

原作 `shop.c:876–1036`：数量询问打印完才开放数量输入，确认文字打印完
才开放 YES/NO。YES 成功 AddBagItem 后记录交易并开始收据；收据打印结束
才增加 GAME_STAT_SHOPPED、扣钱与播放 SE_SHOP。需要新的 A/B 才返回列表；
NO/B 直接返回商品列表。`menu_helpers.c:21–34` 明确使用中性文字颜色2/1/3，
保留店员对应的 FONT_MALE/FEMALE，不继承场地性别文字颜色。

`shop_buy.rs` 实现上述任务边界，复用 MailMessage 与共享窗口的 CPU／可见
副本。EOS 同帧 A 不得继续选择数量或 YES；拒绝信息的 PAUSE_UNTIL_PRESS
完成后返回列表。数量调整使用完整方向掩码，斜向不改变数量。购买数量、
金额和 IN BAG 使用原作窗口位置和文字格式，在 VBlank 发布。

证据根目录为 `/home/jerry/develop/firered-recreation-validation-20261019/`：

- `shop-buy-native-20261022/live/report.json`：冻结 Linux 二进制从真实小霞
  存档副本正常走到商店，出售／购买解毒药后普通 START→SAVE，保存次数5→6，
  SHOPPED增加1，钱包3560→3510，队伍／flags不变。独立冷进程加载后，
  买卖事件及金额保留。无 setter、传送或输入存档编辑，默认存档未动。
- `shop-buy-web-20261022/report.json`：隔离浏览器 localStorage 初次载入
  字节一致的真实存档，通过标题、CONTINUE、方向键与 Z/X 购买解毒药1，
  3510→3410、3→4。普通 SAVE 次数6→7，重新载入标题并 CONTINUE 后仍保留。
  两次实际交给浏览器的 WASM gzip 字节摘要相同；无页面错误、点击移动关闭。
  测试为900×800桌面 Chromium／SwiftShader，结尾39 FPS，不代表性能验收。
- quantity、confirmation、receipt-printing、receipt-published、after-save、
  cold-field 截图已目视，收据打印中仍为旧金额，完成后才为新金额。
  字节证明和截图不能替代原作逐像素／完整回忆播放的验收。
- 原生定向测试记录见 `shop-buy-native-20261022/final-tests.log`；无全量测试。
  最初颜色断言错误读取不存在的 debug_snapshot.colors，现改用已有的
  battle_projection.colors；这是测试修正，运行时颜色仍为原作中性色。
- `source-delta.json` 记录早期构建清单之后的场地绘制纯拆分与测试断言修正；
  Linux／WASM 均在绘制拆分后重建，测试在断言修正后重建。


## 购买页框架与列表（2026-10-22）

`shop_buy_list.rs` 使用 `assets/shop_buy_native/` 中的原作商店框架、两套布局
和调色板。四份资产分别完整匹配 ROM 的 LZ payload，位置／摘要见该目录的
provenance.json；由原作 shop_menu.png 经 gbagfx 转换及原始 tilemap 提取。
按 BuyMenuCopyTilemapData 跳过零条目，并以原作 palette11／选中 palette6
绘制。商品名、价格、选择箭头使用原生字体，描述用白字深灰阴影；价格在
货币符号前补空格，TM 显示原始 NO 特殊符号、两位编号和招式名。

滚动保持独立 top／row，向下在中间行开始滚动，向上使用不同阈值；返回
询问期间保留选择。新建滚动箭头重新起算动画时钟。窗口 CPU 像素和可见
像素独立，列表、描述、光标在 VBlank 同时发布。

- `original-scroll.c` 为原作 ListMenuUpdateSelectedRowIndexAndScrollOffset；
  C harness 枚举普通6行／TM5行，total1..32、所有合法 top／row 和上下方向，
  8646例均与 Rust 一致。目录 README 给出独立重放命令。
- 全道具名称／描述和 CANCEL 原生编码测试通过，包含 POKEBLOCK 源宏；
  普通／TM 窗口的未发布像素保留测试通过。
- 112项已有及新增定向回归通过；旧普通／TM 测试中“移到底部才滚动”的
  预期已依原作更新。Linux构建、wasm32无默认特性检查、网页构建通过。
- 证据根目录 `/home/jerry/develop/firered-recreation-validation-20261019/`：
  `shop-list-native-20261022/receipt.json` 汇总112项回归、8646例与648份源码／
  资源摘要前后一致检查。`live/report.json` 证明最终冻结 Linux 二进制从
  小霞真实普通存档副本正常买卖、SAVE及独立冷加载，钱包3560→3510，
  SHOPPED增加1，队伍／flags不变，两条交易记录保留。
- `shop-list-web-20261022/report.json`：实际方向键从首行滚到 CANCEL 再返回
  购买解毒药1，3510→3410、3→4，普通 SAVE 次数6→7，重新 CONTINUE 后保留。
  WASM实际响应与最终包一致，无页面错误、点击移动关闭；900×800桌面浏览器，
  结尾39 FPS，不作性能验收。回忆以 B 跳过，不证明完整回放。
- 原生受控普通／TM 截图、实际网页首行／CANCEL／数量／确认／收据／冷加载
  截图已目视。左侧地图／人物仍来自旧场地视口，黑区清晰可见，下一步应移植
  BuyMenuDrawMapView，不能将此结果称为完整商店画面验收。


## 购买页柜台地图／展示人物（2026-10-22）

`shop_buy_viewport.rs` 接入 BuyMenuDrawMapView 的独立场景，不再把实时场地
画面留在购买页下面。以玩家当前坐标前一格为基准，地图原点减(2,3)，
5×10格写入BG1/2/3；原作偏移y*64+64是两行tilemap，屏幕起点为y=16。
NORMAL映射为upper/lower/空，COVERED为空/upper/lower，SPLIT为upper/空/lower；
不能借用普通场地NORMAL额外填0x3014的背景。图块使用当前地图的tileset和
原作商店覆盖的palette6/11，不继承场地摄像机偏移和天气着色路径。

对象从面前格减(3,2)起扫描7×5范围，每格只选首个活动物理槽，按原作高度
匹配（任一高度0可匹配）。独立创建朝向动画，中心为(x*16-8,
y*16+48-graphicsHeight/2)，使用CreateSprite的模板OAM尺寸与子精灵表0；
所有展示对象priority2/subpriority2，不复制场地隐身／固定优先级／暂停图片。
对象先依原作OAM顺序选出不透明像素，再与最近BG比较；同级OBJ优先。
地图与对象选择在入口固定，动画独立推进，像素经VBlank发布。

证据根目录 `/home/jerry/develop/firered-recreation-validation-20261019/`：

- `assets/shop_viewport_native/` 保留原作7个函数、独立C harness及32组完整
  三层tilemap和对象创建调用结果，覆盖三种图块层、首槽选择、重叠坐标、
  高度0及高度冲突、朝向和不同图形高度。合成输入与重放命令见目录README。
  这是投影／选择的原作函数证明，不是完整ROM逐像素或PPU时序证明。
- 114项应用定向回归通过，包括上述32组、真实地图左侧非黑像素、场地状态
  改变不影响独立副本及VBlank可见性。Linux构建、wasm32检查、网页构建通过。
- `shop-viewport-native-20261022/live/report.json`：最终冻结Linux二进制从
  小霞真实普通存档副本出发，正常买卖后钱包3560→3510，SHOPPED增加1，
  普通SAVE次数5→6，冷加载后两条交易记录保留，队伍／flags不变。
  buy-state.json／buy-receipt.png显示购买页实际输出（截图时辅助驱动已回到
  商品列表，文件名不代表仍在收据任务）。无setter、传送或输入存档编辑。
- `shop-viewport-web-20261022/report.json`：标题CONTINUE恢复到真实柜台，
  实际按键滚至CANCEL再回选解毒药1，金额3510→3410、数量3→4，普通SAVE
  次数6→7，重新CONTINUE后保留。实际店员／玩家中心(40,48)/(40,80)与朝向
  校验通过；首行、CANCEL、数量截图中柜台和人物已出现在原作左侧视口。
  无页面错误，点击移动关闭，两次实际WASM响应字节与最终包一致。
  900×800桌面Chromium/SwiftShader，结尾41 FPS，不代表性能验收。
- `shop-viewport-native-20261022/receipt.json` 汇总证明，655项源码／资源清单
  前后一致。默认存档和ROM保护摘要一致；未运行全量。回忆以B跳过。


## 返回询问与窗口0（2026-10-22）

原作链为shop.c Task_ReturnToShopMenu → new_menu_helpers.c:641
DisplayItemMessageOnField → menu_helpers.c:21–47 DisplayMessageAndContinueTask／
Task_ContinueTaskAfterMessagePrints。它使用真实场地窗口0，FONT_MALE/FEMALE，
明确中性颜色DARK_GRAY/WHITE/LIGHT_GRAY；不是通用Dialogue的滑入框或购买窗口2。
当前调用既有native_item_message_load_std_frame／draw_and_print／copy_window
资源接口，后续通过native_item_message_run_printer运行打印器并检查active。
EOS回调先创建优先级8入口任务，再销毁文字任务；原作RunTasks沿新链接在同帧
读取NEW键，因此新的A可进入BUY，新的B可退出，持续按住则不重复选择。
真实场地窗口保留到告别脚本替换。
frame_render避免将旧兼容Dialogue重新画到原生返回文字上。

- 店员字体4/5与速度0/1/2/255组合、两次复制请求、无Task80新建，以及原生窗口
  保留至真实告别脚本替换，均有集成回归。原先“完成打印的A/B不可重入”断言在
  2026-11-07的原作C复查中被证实有误，已改为3,072组原作任务链／NEW键对照及
  新按下／持续按住的实际回调测试。
  当时共123项应用定向回归、Linux构建、wasm32无默认特性检查和网页构建通过；
  该历史结果不代表上述旧断言正确，也不代表本轮全量回归，最新验证见复刻审计。
- 证据根目录 `/home/jerry/develop/firered-recreation-validation-20261019/`：
  `shop-return-native-20261022/live/report.json` 为最终冻结二进制真实小霞存档
  副本的普通买卖、返回入口、告别、START→SAVE、独立冷加载；3560→3510，
  SAVE次数5→6，交易事件37/38保留，队伍／flags不变。return-entry.json与png
  记录真实窗口0已结束打印，三项入口与返回询问同时显示。
- `shop-return-web-20261022/report.json` 验证实际按键返回、与店员相同的字体、
  原生EOS后恢复入口，购买解毒药1（3510→3410、3→4），普通SAVE次数6→7和
  重新CONTINUE后保留。return-printing／return-entry截图已目视；无页面错误，
  点击移动关闭，实际WASM响应摘要匹配。900×800桌面浏览器，结尾40 FPS，
  不代表性能验收；回忆用B跳过。
- receipt.json及source-before/after证明656份源码／资源前后一致。默认存档和
  ROM保护摘要一致；无setter、传送或输入存档编辑。

本轮只证明原生窗口打印／回调和生命周期。Task_ReturnToShopMenu之前的
CB2_ReturnToField地图重建、FadeInFromBlack与IsWeatherNotFadingIn门禁仍未接入；
当前立即进入ReturnMessage的旧路由不能当作完整返回时序等价证据。


## 返回场地与天气门禁（2026-10-22）

`ShopMenu.returning` 在买卖容器释放后接管CB2_ReturnToField的回调切换，再执行
现有FieldReturn的ReturnToFieldLocal states0..4：初始化场地窗口／任务，恢复
对象精灵、on_resume／on_return_to_field、摄像机、地图原始图块与动画、帮助上下文。
新增step_shop模式，使MapPostLoadHook_ReturnToShopMenu不误走默认的
FieldCB_ContinueScriptHandleMusic：不重播音乐，不启用停止的柜台ScriptContext，
不清除其原有覆盖状态。保持原脚本等待Shop，由真正退出柜台的回调继续。

task8观察天气旧状态，之后WeatherInit/Main80、精灵和调色板回调才推进。
天气就绪时在该回调前段注册DisplayItemMessageOnField，下一回调才运行打印器。
检查的是IsWeatherNotFadingIn对应状态，不用新近变为inactive的fade提前放行。
普通／雨／横雾从CB2接管阶段起分别30／24／25次回调才注册返回询问；这不是
从B键开始的原作总耗时，之前的退出淡出仍未接入。

`draw_native_field_banked` 输出胜出像素的BG／OBJ归属，商店返回画面分别读取
FieldReturn.visible的两组调色板系数，使用既有5-bit blend。重建前段保持黑屏，
天气／fade更新在CPU推进，下一VBlank才发布可见系数。默认不需要调色板组输出的
旧场地绘制调用保留同一合成结果。

- 新增普通／雨／横雾门禁与VM调用栈保持测试、完整场地像素的两组调色板淡入测试。
  总计162项定向回归通过：含共用队伍／教学FieldReturn、既有场地绘制和fade
  原语回归。Linux构建、wasm32无默认特性检查、实际网页构建通过，未运行全量。
- 证据根目录 `/home/jerry/develop/firered-recreation-validation-20261019/`：
  `shop-reload-native-20261022/live/report.json` 证明最终冻结Linux二进制从
  小霞真实普通存档副本正常买卖、重建返回、告别、普通START→SAVE及独立冷加载。
  钱包3560→3510，保存5→6，两交易事件保留，队伍／flags不变。
  return-fade.json的已发布BG=8、OBJ=10，CPU=8/8；询问尚未启动，实际截图
  已目视。return-entry截图显示淡入后原生询问与三项柜台入口。
- `shop-reload-web-20261022/report.json` 证明真实按键滚动／购买、重建淡入时
  不注册询问、随后打印／恢复入口／告别；3510→3410、解毒药3→4，普通SAVE
  次数6→7，重新CONTINUE后保留。return-fade／return-printing／return-entry
  截图已目视；无页面错误、点击移动关闭，两次实际WASM字节与最终包一致。
  900×800桌面浏览器，结尾40 FPS，不作性能验收，回忆以B跳过。
- receipt.json及source-before/after证明656份源码／资源前后一致；默认存档
  和ROM保护摘要一致，无setter、传送或输入存档编辑。

这里接入的是现有真实引擎重建／天气状态机；VRAM、完整OAM发布、所有窗口
调色板的原作逐帧证明仍未完成。雨雾测试仅验证等待门禁，现有天气视觉层仍有
旧实现，不能将其称作完整原作天气画面验收。

## 商店切页与购买装载（2026-10-22）

EntryFade保留场地和入口窗口，原生PaletteFade结束后，下一回调才运行
BuyInit／SellInit。BUY分三次回调准备框架缓冲、等待已同步完成的宿主复制、
创建地图／展示人物与窗口，安装VBlank和淡入。列表任务读取旧active，不能用
本回调末尾刚结束的淡入提前消费A/B。退出BUY保留页面直到淡出结束，再释放
资源并进入已实现的场地重建。SELL保持自身原生Bag装载、淡入与退出淡出。

shop_video与买卖交易任务分开；BeginNormalPaletteFade直接PLTT复制、CPU后续
推进、VBlank发布分别执行，重新进入不会沿用退出留下的黑色。购买视口记录
实际胜出BG／OBJ像素；列表与窗口的BG、图标和箭头的OBJ分开合成，使用各自
调色板系数。仍不宣称原作全局VRAM／OAM／调色板分配已完成。

- `assets/shop_transition_native/` 固定原作函数与来源摘要，C执行72帧，Rust
  实际Game::update逐帧对照回调、装载阶段、active、CPU／PLTT两组颜色、
  BUY资源持有和列表输入调用次数。另验证过渡按键、SELL分配边界、实际BG／
  OBJ绘制、退出释放及重新进入。范围限定分配成功、普通室内、无DMA积压。
- 166项应用定向回归、Linux和网页构建通过；两项旧测试原先在按BUY后立即
  操作列表，现等待真实装载结束，初次失败保留。不是全量套件验收。
- `shop-transition-native-20261022/live/report.json`：小霞真实普通存档副本，
  正常移动到柜台，卖解毒药1、买回1，3560→3510，保存次数5→6，交易事件
  38→37保留；独立冷进程加载通过，队伍／flags不变。入口SELL淡出、BUY淡入、
  BUY退出淡出截图及状态已目视；后两组实际可见系数为14/16与12/10。
- `shop-transition-web-20261022/report.json`：标题Continue、实际方向键／Z/X
  滚动／购买／退出／普通SAVE、重新Continue通过。3510→3410、解毒药3→4，
  保存次数6→7，SHOPPED1。三段过渡及返回入口截图已目视；errors为空、点击
  移动隐藏，两次实际下载WASM字节一致。900×800桌面Chromium／SwiftShader，
  结尾41 FPS，不作性能验收；Quest Log仍以B跳过。
- `shop-transition-native-20261022/receipt.json` 及source-before/after保存996项
  源码／资源摘要，验证前后一致。用户默认存档和ROM未改动，无运行时setter、
  传送或输入存档编辑；未部署正式网页。

以上路径位于 `/home/jerry/develop/firered-recreation-validation-20261019/`。

## 原生背包导航记忆（2026-10-22）

商店、队伍 GIVE 与电脑存储的三口袋／TM CASE／BERRY POUCH 位置归入同一份
运行时记忆。Shop location、退出回调及 GIVE 来源不写入共享导航；队伍外壳的
默认 Bag tab 不能覆盖最后口袋。InitBag 的所有口袋校正同步到列表缓存，避免
切换到未显示口袋时取回旧值。PC 仍按原作显式从 ITEMS 打开，其他位置保留。

原作 item_menu.c 的 Task_FinalizeSaleToShop 在回执结束时删除道具、重建列表、
校正 gBagMenuState，随后才安装 WaitPressAB_AfterSell。本实现补上同回调的
共享记忆写回；新增回归先捕获 scroll7／6 的不同步，再验证 Bag／TM／Pouch
销售整组末尾道具后、尚未 ACK 时的内存位置一致。Berry Pouch 的销售入口使用
原作 BERRYPOUCH_FROMMARTSELL(2)，关闭 SELECT 快捷退出。

- 178 项定向回归通过，包括六项导航用例、既有商店淡入淡出／买卖、原生队伍
  Bag／TM 返回和电脑 item-flow；不是全量测试结果。
- `bag-navigation-native-20261022/live/report.json`：从真实普通存档直接加载，
  两次独立柜台 SELL 会话和真实 START→POKéMON→ITEM→GIVE 共享 KEY ITEMS
  第2行与 TM CASE 第2行（TM39）。取消后道具数量、party、money、flags 不变；
  普通 SAVE 次数6→7，另起冷进程导航归零，TM CASE 回到 TM03。
- `bag-navigation-web-20261022/report.json`：同一真实存档字节导入隔离浏览器，
  标题 Continue 后实际方向键／Z／X 走同一路径，普通 SAVE 和重新 Continue
  通过。Quest Log 仍以B跳过；900×800桌面Chromium，截图已目视、无页面错误、
  点击移动隐藏、两次下载WASM摘要一致。结束38 FPS，不作性能验收。
- 真正有多行滚动的 TM／树果、非显示口袋校正、电脑 callback 往返和新游戏
  清零使用明确标注的受控 fixture。真实存档只有 TM03／TM39，本轮不将其称为
  真实树果或电脑流程验收。导航不序列化，保存的道具与进度不依赖这些临时位置。
- `bag-navigation-native-20261022/receipt.json` 汇总最终二进制、WASM、存档
  摘要与700项源码前后检查；默认存档和ROM保护摘要一致。未使用setter、
  传送或编辑输入存档，未部署正式网页。目录均位于本文件前述验证根目录。

普通 START→BAG 仍是旧五页结构，尚未使用这个完整原生入口。普通 TM CASE
模式的 USE／GIVE／EXIT 操作与返回、树果普通操作菜单及入口资源交接要继续
迁移；本轮只证明已接入原生调用者之间的导航共享，不能宣称整个背包已复刻。

## 继续修正

- 销售任务在共用 owner 的 CB2 内位置、OAM／箭头移交仍需原作逐帧对照；
  本轮证明了窗口／列表发布边界，不是完整 PPU 或所有窗口调色板的 ROM 验收。
- BUY完整VRAM／OAM与调色板分配、场地窗口资源的真实移交、DMA积压和失败
  路径仍待对照。外层淡出、三个宿主装载回调、输入门禁及BUY退出淡出已接入。
- 普通 START 背包仍需替换旧五页入口，并补齐普通 TM／树果菜单与回调。
  原生商店、队伍 GIVE 和电脑存储已共用导航；商店跨会话与队伍 GIVE 的真实
  Linux／Web 往返已验证，完整普通场地背包端到端仍未完成。
- 购买页已接入独立地图／人物视口；仍需核对完整装载阶段、图标OBJ和人物
  OAM资源分配、窗口／地图调色板覆盖及完整ROM帧合成。
- 标题 Continue 的 Quest Log 完整叙事／画面回放，以及移动端与其他平台验收。
  本轮桌面 Web 已验证实际购买与普通 SAVE；回忆流程通过 B 跳过。

原真实普通存档来源见[小霞验证](../regression-misty-native/README.md)。
用户默认存档与 ROM 的保护摘要保持不变。整体复刻未完成。
