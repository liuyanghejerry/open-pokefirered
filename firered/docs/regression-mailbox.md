# Mail / Mailbox（进行中）

本阶段接入原版邮件数据、九个Easy Chat词位、电脑十格信箱及读信独立回调。完整复刻目标仍活动；本阶段尚未完成，不能把数据或新读信模块测试当作整个邮件系统已交付。

已接入原生16×34字节邮件银行：前6格供队伍，后10格供PC。原始词ID、八字节寄信人、训练家ID、物种与道具完整保留，包括空格位的陈旧字节。`Mon.mail_id` 与旧字符串 `MonMail` 分开，缺字段为未知，原生0xFF为无邮件；旧档不会凭空补当前玩家为寄信人。新游戏明确初始化，普通Game保存／恢复已携带完整银行。

正式Easy Chat模块保留1813个原ID及编码，包括禁选但可读词、跨组相同拼写、literal NONE 0x142F与空FFFF。生产表来自原ROM/source参考，独立原C输出只作测试expected。分组、alphabeticalOrder的enable置换与可选条件按原规则修正；写信器内部字段已改为九个u16，提供原ID提交接口。旧字符串保留为unresolved sidecar，不猜首个同名词。旧写信提交不再过滤空词位；实际键盘流程把词写在第1、第5格，断言全部九格和空位保留。

Game实际GIVE现已调用原生六格分配，记录当前寄信人／训练家ID／持有物种与Unown形态，保留原短姓名填充和第八字节旧值。新信写信器从银行读九个原ID，提交直接更新同一原记录。取消时只清原记录道具并还原被替换的携带道具，背包收回旧物、退还信纸；禁止直接替换已携带的邮件，背包满时保留原持有物。缺失银行但party／box／两处daycare／待领egg中有明确引用时拒绝新分配，避免旧引用静默绑定新寄信人；兼容pc_mons由已有load流程映射box后同样保护。旧MonMail新增可选九格native_word_hints，只保存实际知道的ID，未解析字符串／空位／第十格以后的旧内容完整保留。

A–Z核心现已接入27张原字母表、同名候选簇的首个unlocked规则、键盘和原模式／help图形、SELECT切换、START／SELECT翻页、本地row+rowsAbove及输入优先级。模式22按真实frame resize／icon animation／DMA完成状态等待，不以固定timer替代。独立原C271394行／ROM全部字母表资格保留，App实际重放270957个group／word输入、80个模式busy路径、80个Task2抑制输入回调和30处光标几何。其后完整writer owner已接入Init／Run、22个图形命令、初入／退出palette、原生字形和图形资产、窗口DMA与独立VBlank；实际Game使用全局ReadKeys的长按repeat结果，保留调用者已有的重复间隔。确认YES在退出fade尚未结束的同一回调写回真实九格银行，取消不复制编辑中内容。Profile使用四格原ID hint，保留未知旧内容和模板外旧词；Mystery Event口令比较四个原ID。Confirm默认YES，Cancel／Delete默认NO。完整owner另重放118554条独立原C状态行；1399图形状态的独立诊断已通过，但完整文字／copy事件／合成像素对照仍待完成，不把状态和窗口几何通过称整幅原作像素通过。

新 `mail_read.rs` / `mail_read_render.rs` 接入原控制器、12纸男女背景、FONT_NORMAL_COPY_1 / JapaneseTall、From实际宽29、原空行视觉跳过、调色板、19步同回调初始化与独立VBlank。新增宿主路径已能从完整native bank读取真实寄信人，保留teardown后至saved callback的Mail所有权，暂停场地回调并连接HELP；原图标按native物种及Unown编码选择。合法姓名之外的日文换行／FC0C等控制仍按独立原RenderText验证修正，不以近似扩展字形代替。

Game PC现已接入mailbox.rs／mailbox_render.rs原生owner：初始电脑菜单／十格信箱／子菜单／移至背包／READ与GIVE交接、异步消息／fade／field-load／weather gate及VBlank发布窗口。新的mailbox_game.rs连接真实Game银行、背包、队伍、读信saved callback及道具存储返回；manager保存原notInRoom、列表位置和其余RAM字节。GIVE拒绝蛋，采用原Single布局CANCEL及组合键／LR规则；数据当场转移，文字helper结束后的owner回调更新CPU图标，再在下一真实VBlank显示，期间宝可梦图标动画继续。结果窗使用所选用户边框；共用new_start_menu现保留frame_type，避免新菜单把选项回写成默认值。返场已复用现有场地重建操作，完整原加载器与平台时序仍待进一步验证。

已完成的实际检查：`validation/data-native-writer-001/` 完整Data582 passed、0 failed，输入稳定。`app-reader-writer-004` 合并App28 passed、0 failed：包含原C控制器／字体／RenderText像素、24背景、native held READ真实保存身份与回调边界、rawID writer及原写信流程。004实际选择10496项输入前后稳定、四受保护文件不变；后续收集器补上通过literal Rust path/include递归发现的11个邮件测试／C夹具依赖（`validation/source-scope-extension-001.json`），不倒填004起点记录，不把选定集合称完整依赖闭包。此前App002四项通过是较早阶段记录。首次App001因新测试误引用game.dex而编译101，003为27 passed／1旧写信预期错误；原C证明TRAINER菜单首项是0x0215 BAG，按该独立结果修正预期后004通过，原失败均保留。

最新实际检查：`data-native-alpha-001`完整Data583 passed／0 failed，输入稳定。`app-native-give-006`实际wait0，54 passed／0 failed／3278 filtered；10639项选定输入前后稳定、四受保护文件不变。含真实Game GIVE全部1024原C分配用例逐16×34字节比较、提交／Continue保留不同PSYCHIC ID／空FFFF／literal NONE／无效ID、取消恢复旧held item、混合旧字符串与身份hint、缺失银行五容器保护；原两词物理写信测试已跟随新银行路径读信。另含信箱两套各19877任务行、9216原菜单／列表输入、运行时交接与Normal字体7232字形／窗口行，以及此前读信／Copy1／RenderText回归。005实际编译101、无测试运行（Root编码模块路径、信箱RGB闭包整数类型各一处）；另在006前按原C顺序修正A–Z测试adapter。所有原失败不删除。006起收集器明确纳入48个mailbox_native资产及动态读取的原A–Z C输出；选定集合仍不称完整compiler闭包。单元测试线程使用16MiB，不能据此宣称Linux桌面／默认栈或网页操作已验收。

原C证据包括Mail数据6866行、读信1187用例／21585行的两套服务配置、全部65536词ID与6656组装、44分组显示／8可选列表、Copy1两套各512字形及窗口边界、24背景和新RenderText控制样本。原signed high-bit shift的GNU host资格及未初始化raw Unown201不确定性保留在oracle凭证，不宣称ARM／PPU周期认证。

共享mail_message.rs已接入原FONT_NORMAL逐字打印、FC09新按键等待、速度、控制流及CPU／queued／visible分离；field在EOS同回调执行saved callback，party priority0在priority1 helper结束后的下一回调继续。两组独立原C矩阵合4440用例／174941帧逐state和像素哈希、各用例完整最终窗口比对通过。GIVE专用mailbox_party_input.rs实际重放499968条原C输入，保留START无动作、精确repeat掩码、LR优先、A|B及蛋拒绝规则。

队伍取信原C七个task另有`oracle/party-take-original-001`：UBSan编译／两次运行均实际0，4608行相同（1024个PC占用mask＋3584个任务／输入／printer／bag／link gate组合）。生产party_mail_take.rs已注册，6项专项包含这些原C行、实际原生message控制和背包拒绝保留；该C对照的窗口／消息／图标仍为明确controlled leaf。现已由party_mail_game.rs接入Game真实START→POKéMON→MAIL→TAKE入口，以真实银行／背包执行送PC和丢弃问答。邮件数据同回调变更；helper自然结束、下一owner回调、下一VBlank分别保留，首层菜单也到下一真实VBlank才移除。缺失原银行、未知或损坏引用的旧信拒绝取下并保留全部数据，不臆造寄信人或删旧字符串。该兼容边界仍需后续完整处理。

Game集成候选`app-native-pc-host-011`实际wait0，93 passed／0 failed／3260 filtered，10665项选定输入前后稳定、四受保护文件不变；线程栈16MiB。新增9项真实Game回调／键盘测试覆盖初始／空信箱消息门闩、关机不治疗HP／PP、读信返场、给予成功／取消／拒绝蛋、原始34字节外来邮件身份与保存、缺失银行仍未知、道具存储返回和用户边框路由；含原C消息与GIVE输入及此前专项，另覆盖option／user_frame。边框路由测试使用既有用户边框renderer，只证明宿主选对画法，不冒充独立原C像素。007／008实际编译101无测试；009实际74通过／两旧Bedroom测试未等消息和下一个关机回调；010实际76通过／一项揭出new_start_menu遗漏frame_type，修后011通过。原失败全部保留。审查另发现YES／NO两行原行距14而renderer为15。定点修正后，`app-native-pc-host-012`实际wait0，94 passed／0 failed／3260 filtered，10667选定输入前后稳定、四受保护文件不变，32.807秒，单元线程16MiB；不倒改011。新增1024个真实原CreateYesNoMenu／Normal font attribute／cursor调用的几何样本，结合既有独立原C Normal glyph组成expected内部窗口逐像素核对。新C oracle的graphics leaf只记录几何，不冒充新原C整窗像素执行；旧15的renderer自断言随独立C证据改为14，旧sealed C输出不变。

连续同窗message替换已补独立原C与生产重放：`oracle/message-replacement-original-001`实际ASan／UBSan编译及两次运行均0，864用例／230959帧相同。逐CPU、queued、visible及BG map服务记录核对；新窗口的打印状态重置，前一visible／待复制内容按原Copy规则继承，下一VBlank才发布。新C服务使用受控图形leaf，不声称父标准提示框的外部整窗像素或ARM／PPU周期证明。共享party／field helper均接入，真实TAKE连续问答也走该路径。

最新Game集成`app-native-party-take-014`实际session22169／wait0，105 passed／0 failed／0 ignored／3260 filtered，39.559秒；10674项选定输入前后稳定，四受保护文件不变。新增9项真实Game物理键盘／回调测试，覆盖自然EOS后创建问答、长按A不能提前应答、原A／B／方向优先、送PC完整34字节与544字节银行／保存恢复、丢弃只清item、拒绝／取消／满信箱／42种不同道具填满背包时保留数据、未知旧档与损坏引用拒绝、首层菜单下一VBlank移除。原013实际编译成功，103 passed／1 failed／3260 filtered；满包夹具错误使用重复NONE，实际40格，尚未进入取信操作即失败。修正为42个真实不同道具并额外确认Bag拒绝后014通过；原失败证据保留。014另验证GIVE和TAKE的CPU held图标更新与下一VBlank可见边界。仍使用16MiB单元线程，不代替Linux默认栈、GPU／音频或浏览器操作验收，也不等于完整App／Mail／游戏通过。

本轮另接入普通ITEM→GIVE／TAKE与Bag GIVE的原生物品任务：持物交换的两段问答、YES／NO／B、背包事务及满包回滚、禁止覆盖已有邮件、原FC09结果、held图标CPU更新与下一VBlank发布。Quest Log按原给物／取物／交换事件及数据顺序记录。GIVE首回调现保留旧“Give to which”提示，等下一VBlank的新消息覆盖。共享message补齐FB翻段箭头、FA逐行滚动及fresh A／B等待；新增1080个独立原C用例／367093帧，逐CPU／queued／visible、copy及最终像素比较通过，旧消息和连续替换矩阵仍通过。8项真实Game物品任务测试及2项写信提交边界测试使用实际键盘／回调，不注入owner完成状态。

背包数量列已按原`BagListMenuItemPrintFunc`改为屏幕x198、原生SmallFont、乘号×和RIGHT_ALIGN三列；关键口袋及importance非零道具不画数量。375项importance逐行对照ROM gItems原始记录及原作源码，保留0／1／2，目录和生成器同步更新，旧道具字段不变。独立原C两次ASan／UBSan实际运行0、输出一致，覆盖全部65536个u16格式和5565个回调案例；对应4项App专项通过。生成器实际main只拦截最终写入，375行产物与当前目录完全一致。独立源审计与双端实际截图确认长名称数量重叠修复；registered SELECT标识、容器蓝字及真实TM／Pouch布局仍待另补，不称整个背包像素还原完成。

最新实际App门禁为`app-bag-quantity-020`：138 passed／0 failed／0 ignored／3249 filtered，实际session53180／wait0，73.304秒；10766项选定输入前后稳定，四受保护文件不变。包含此前134项及4项新数量／importance专项；单元线程16MiB，不称完整App或桌面默认栈通过。完整Data门禁`data-bag-importance-003`为589 passed／0 failed／0 ignored，实际session15971／wait0，15.170秒；其后只注册App数量子测试和对应原C夹具，Data输入未变。015实际编译101、未运行测试；原失败及019历史均保持。

实际Linux无窗口原生流程`native-actual-004`使用quantity005 release二进制、开启overflow checks、默认8MiB主栈：1088次Game更新及对应绘制、物理键盘换物NO／YES、普通TAKE、写信TRAINER／BAG、确认与原结果、普通SAVE、真正新进程读取同一私有存档、携带邮件READ及返回操作菜单均通过，实际session85082／wait0。83个存档字段和完整544字节银行另独立复核；40张PNG中仅3张Bag数量画面变化，其余37张与003逐字节相同，独立直看7张，Root另直看018／031／037。ORANGE MAIL与数量已分开。022仍为黑色入场fade，不能用作稳定writer显示证据。001的READ返回层级失败及独立原C修正依据保持；完整原InitPartyMenu加载／fade仍单独待办。无窗口主循环不代表真实OS窗口／GPU／设备音频。

网页观测接口已改用原生调试协议的只读owner状态，仅在`?debug=1`导出。新quantity004 Web release构建和冻结006四条完整课程实际通过：writer／swap／PC／held各自真实键盘、普通SAVE、整页重载Continue，实际session70764／wait0，runner及browser均exit0，155.637秒。96张canvas捕获、32个HTTP响应均200且四实体hash精确匹配同一包；10766选定输入前后同build、四受保护文件不变，server／browser实际wait清理。独立verify实际exit0，逐544字节核对PC银行与既有独立原C双跑输出，并重新核对全部C输入／输出封存hash；本次未重跑C。独立实际直看21张，含3张数量、writer、交换、PC和held关键画面；Root另直看004／067／069／088。此前001／002旧compact快照缺owner的超时及003／004／005启动ACK、fade按键和URL审计脚本失败全部保留，不倒改历史CLI1。本次006有独立真实整程CLI0。发布地址未更新。

本轮 Party ITEM→GIVE 已接入独立父 owner：原 Close→selecting Bag→InitParty、普通 Bag／Pouch GIVE 选人、FromPartyGive 树果袋及 TM CASE GiveParty；取消按真实来源返回父菜单，保留同一宝可梦和口袋 row／scroll。空持物给 Mail 直接进入 writer，普通 Bag 写信在真正关闭 Party 后分配；写完／取消继续走对应父回调。资源适配器使用实际分配、解码资产、待复制队列及 VBlank 完成状态；不以固定帧数模拟加载完成。原标准提示 NONE127 现在隐藏整窗，child 返回选择时显式恢复标准提示；Pouch 禁止携带提示补齐原换行 here。实际回归还修复了选人输入与父尾部重复推进 Party 动画，以及 PartySelected 返回后错误残留 BagGive picker、再次 A 会重新给物的问题。

最新 App 门禁 `app-parent-routes-026` 实际 session28236／wait0，166 passed／0 failed／1 ignored／3234 filtered，58.406秒；唯一 ignored 为既有 `party_menu::tests::capture_party_screen`。10779项选定输入前后稳定，四受保护文件不变；单元线程16MiB。新增9项父流程及2项 TM 实际物理输入测试通过，原有8项物品任务、2项 writer 提交边界与普通 GIVE／TAKE、写信回归也通过。原 C 87函数／54案例双跑输出共18173行；注册30个加载案例的243次 callback、24个返回路线的640次 callback，并比较21296条原选择位置向量。该证明限于声明的父状态／上下文／有序操作；图形资源、printer／writer 子叶和两回调 fade 是受控边界，不能据此声称完整原作时长、每项资源操作或合成像素一致。

021实际编译101（缺 ItemDb import）；022为137 passed／15 failed，023为160 passed／6 failed／1 ignored，024定点21 passed／2 failed，025定点0 passed／2 failed。原失败均保留，未修改历史结果。修正入口等待与旧 helper 后保留原 C 消息及帧边界断言；动画和返回残留是实际生产修复。此前 quantity native004／Web006 只证明旧源码阶段，本轮尚未重新构建及操作网页／Linux新产物；不能拿旧平台截图当当前 parent 验收。当前138项 Data Rust 输入与020相同，未重跑完整Data门禁。

当前父流程双端构建与业务验收已推进：`native-build-parent-006`实际session77561／wait0，`web-build-parent-005`实际58688／wait0，均开启release overflow checks；两构建和App026的10779项选定输入精确相同。Native006实际56803／wait0，默认8MiB，两新PID、1372次逐帧输入与1372次对应绘制，完成同slot1的Bag／Pouch／TM取消、ANTIDOTE与TM交换、HM拒绝、普通SAVE与Continue。33张编号PNG已看；独立审核83-key union及原Route13全部64词模板、完整双Mon、物理Bag与544B bank。Native007另实际32953／wait0，新冷PID从006实际SAVE启动，228次输入／绘制后再次普通SAVE，82字段仅保存次数和play_frames改变，全544B、双Mon和物理Bag严格保持。Native005实际90615／exit1为脚本错误要求已释放parent的debug字段，原失败保留。

Web parent007实际54107／wait0，runner／browser均0，117.018秒：三个独立课程各普通SAVE／整页重载，43张PNG、24 HTTP全200且4实体hash匹配Web005；独立核对三份79-key SAVE union、完整Mon／Bag和544B。独立重建256词map_view及实际输入／DOM历史，并确认稳定Party回调动画单推进。追加cold-resave实际8514／wait0、17.241秒，以007 TM实际SAVE为fresh context输入，Continue后再普通SAVE；79字段仅保存次数和clock改变，完整Mon／物理Bag／544B从冷RAM再序列化保持。补课3PNG／4 HTTP全200，合计46PNG／28HTTP。仅TM课程做了第二次cold SAVE，不扩称另外两条也做了全544B冷RAM导出。Root另直接比较两端真实首SAVE与冷后第二SAVE，全部544B、双Mon及物理Bag一致。没有更新远端。

progress-008 的双端业务CLI0并不表示所有画面完成：实际截图发现首切KEY后物品小图标为空或陈旧，源码`bag_input`只调用`pocket_changed`隐藏图标／箭头，却缺少原`Task_AnimateSwitchPockets`重建列表和图标／箭头的尾步。Web017直接可见空图标；Native003／006不能当作已证明随后自恢复的单VBlank。该检查点的问题保持原记录，后续修复与验收见下。Native006的021截图也保留真实CPU／旧VBlank边界，不称该帧已发布TM01图。完整OS窗口／GPU／音频、原作整幅合成像素及全游戏完成仍未证明。

progress-009 已接回原生 pocket-switch：首次清列表／图标／箭头，逐12行揭示，下一 callback 提交目标口袋并重建列表与首行图标／箭头；允许原 fresh Left／Right／LR 连续链切、保留各口袋位置并屏蔽切换中的 A／B。CPU BG 经实际 scheduled copy 排队，再由全局 VBlank 在 scene OAM／palette 后发布；WIN0寄存器独立发布。实际Game的 update 开头先发布前一 callback 的 VBlank，再运行本 callback，draw 只绘制。独立原C 8函数实际 sanitizer 双跑0，18案例／199 callback；真实 Resources 对比17案例／185 callback，仅排除宿主暂不支持的link-active案例。该主机当前只接 Party／Field mode0，ItemPC／OldMan的mode与任意tutorial followup不在本次完成范围。

最新定点 App028 实际68916／wait0：170 passed／0 failed／1既有截图测试 ignored，45.289秒，10781选定输入稳定，四受保护文件不变。App027实际29447／wait101：169 passed／1 failed／1 ignored，为新增物理测试在当前main后提前要求当前BG已发布；按真实 update／VBlank 边界同时检查CPU／queued当前行、published前行后028通过，未改原12行／下一callback提交期望，原失败保留。新native007构建实际94290／wait0、Web006构建实际93854／wait0，均开启release overflow checks，与028选择的10781项输入精确相同。

Native008实际19646／wait0，默认8MiB，两新PID、1444次真实输入及对应绘制、42PNG，验证首次KEY无需移动光标即恢复图标和双箭头、idle12保持、完整逐callback12行与下一提交／再下一发布、早A|B与反向链切，以及Bag／Pouch／TM取消、交换、HM拒绝、SAVE／Continue。Native009实际61189／wait0，新冷PID228次输入／绘制、4PNG，普通SAVE再次序列化冷RAM；82字段仅保存计数和play_frames变化，完整544B／双Mon／物理Bag精确保持。独立审核全部原RPC、83-key首SAVE union及冷后82字段，并直接看19张新图。

Web009实际51564／wait0，117.345秒，三条独立课程的真实DOM按键、普通SAVE／document reload通过；cold010实际99675／wait0，17.005秒，以009真实TM SAVE启动fresh context、Continue后再普通SAVE，79字段仅保存次数和clock变化，全部544B／双Mon／物理Bag保持。合计71PNG／28HTTP全200、4实体逐实际字节匹配新Web006、260 trusted／focused DOM事件；另有实际8178／wait0验证及独立全SAVE／原map.bin重建审计。Root也直接比较两端首SAVE／冷后第二SAVE，并直看首次KEY／闲置／链切／提示返回与冷后SAVE画面。此前首KEY图标／箭头缺陷在当前native／Web和上述范围关闭，未扩称全背包像素或全平台验收。

Web008实际97752／wait1，新增观察器未采到CPU row3；Web009保留完整原始采样和PNG，明确RAF与实际 update／redraw并非一一对应，样本有827／902缺帧，不把浏览器采样冒充完整12回调或硬件时长。cold009实际31312／wait1为启动前端口bind占用，尚未创建browser／server；用新cold010完成实际冷验证。两份CLI1、旧脚本和产物均保留，未重跑已通过的009主课程。

更广的当前 App029 已实际72388／wait101，896.972秒：3363 passed／31 failed／11 ignored，10781项选定输入前后稳定、四受保护文件不变。这是当前源码的完整App测试执行，不是全绿；旧3197／21的源不稳定记录不能代替它。失败正在按原作和当前实际assert分别分类，既有旧菜单／debug schema观察问题，也有未关闭的描述像素、返回等检查，不能批量刷新黄金或把全部失败判作同一原因。选定输入集合仍不是完整编译／动态fixture依赖闭包；Data未改，未重复完整Data门禁。

下一玩法缺口已准备原作证据：Cape Brink极限导师的首个非Egg自动目标、friendship==255、三族一次性flag与变量副作用，新增原C四函数实际编译及两次ASan／UBSan运行0，1531案例／1657调用。生产完整教学仍待实现：原两次课前问答、四招替换／停止学习两问、Summary返回、forgot文字EOS后指定槽写入、learned文字／fanfare／fresh A/B门控后返回原脚本；Party初始化须先把RESULT清FALSE。当前legacy代码的立即覆盖move0和menu=None后打不开Summary不算完成。HoOh活动、renewable隐藏物品和NPC赠送命名完整loader等缺口继续保留。

待完成：当前全App的31项失败的逐项分类和实际问题修正；TM普通Field的原USE／GIVE／EXIT；电脑移至背包成功／拒绝／满包等更完整Game回归；writer完整文字／copy／合成像素独立对照；Bag原registered SELECT标识、容器蓝字和真实TM／Pouch布局；原父菜单及场地加载、淡出淡入时序；普通背包纸张预览的原未初始化临时metadata边界；缺失native银行的旧信完整兼容取信。native held READ已接入，旧字符串和loose Bag CHECK暂仍走明确旧路径。Linux真实OS窗口／GPU／设备音频、更多网页与dotzuki平台仍需单独验收。后续必须用完整功能和平台证据关闭待办，不能以模块测试替代。完整游戏剧情／活动、其他界面与dotzuki其余平台也继续推进，联机与版本差异仍按用户范围暂缓。

此前Teachy TV已单独封存并实际验证0，详见regression-teachy-tv.md。该阶段不可变快照与11655项证据保持，当前源码的Mail开发是新阶段。没有提交、合并、切换分支或发布远端，四个受保护ROM／存档不作开发夹具写入。


## 2026-10-16：岬顶导师接入原生流程与完整回归（进行中）

Cape Brink 已接回原始脚本和原生教学 owner：首个非 Egg 自动目标、friendship==255、三族一次性标记、两次课前问答、指定槽遗忘／停止学习与重试、Poof EOS 后写入 MOVE／PP、learned 正文／fanfare／fresh A/B 后返回地图和原脚本。移除旧的立即覆盖 move0 分支；原始文本及标签逐 ROM 字节核对。护士两个 value special 补到 specialvar 实际分派，治疗后继续完成原对话。

10846 项选定输入的完整 App034 已真实 session30771／wait0：3407 passed／0 failed／11 ignored，825.837 秒；Data589 全过，与 App033／双端构建的选源精确相同，四个受保护 ROM／存档不变。旧 App029 的31个失败实例在当前034均通过，旧029～032失败记录保留。Native003真实 session51575／wait0，三新PID、2772组输入／绘制／绘后读，完成空槽学习、Summary第二槽替换、取消／拒绝／重试三课程与普通SAVE；独立重算全部82-key union、完整Mon／544B Mail／physicalBag／sparsePC、原256词viewport与1536B模板，全部符合预期。范围为专用夹具，未扩称真实OS窗口／设备音频或冷RAM第二SAVE。

Web004真实 session93590／wait1：空槽和替换均已普通SAVE／document reload，五个实际document四实体正文采集成功；第三课程在Continue交棒处被作者重复fresh A合法提前触发NPC，保护断言失败。003缺正文缓存和问答过早确认问题均保留历史，不能把004整个CLI改绿。005已准备唯一一次Continue确认及真实菜单就绪验证，必须新构建后重跑。

034之后正在补真实回场sprite／ground／camera／tile尾及只读任务观测：共享动画叶、活动layout基础图形恢复、真正tile字节先排队后下一FieldVB发布。035实际wait101仅为graphics_map的Option<String>编译类型错误，未运行测试；修正后尚待新门禁。此在途delta不受034或旧双端构建证明。完整field任务退休／重建、OAM／BG完整queued-published流程和原C持态任务逐callback对照仍未关闭；HoOh活动、renewable隐藏物品、NPC命名loader、广界面／剧情／平台待办继续。阶段证据见 assets/recreation-cape-brink/progress-001.json；完整复刻继续，无提交、合并、切分支或远端发布。


### 2026-10-16 Cape Brink：同回调变量修复与 Web/Linux 验证

证据检查点：`assets/recreation-cape-brink/progress-002.json`。10912 选源的实际完整 App039 已终结：3419 通过、0 失败、11 忽略，选源及受保护文件稳定。Summary 接受 A/B 时即更新真实 8005；原始 C 持续回放及 App038 覆盖该时点。Linux actual004 三课、2772 次 update/draw/read、三份普通 SAVE 已独审；Web actual008 三课普通 SAVE 与冷重载通过，6 个文档、24 次原请求实体正文核对，关键画面已直接查看。浏览器 RAF 采样不作逐回调等价或原作全画面等价宣称。

本检查点之后开始 Navel Rock 凤王事件的新修改，以上绿色结果不覆盖这批在途代码。完整 field OAM/BG 发布、共享任务、其他剧情/活动及 dotzuki 全平台交付仍未完成。


### 2026-10-16 凤王事件与真实 Continue 验证

凤王候选005已通过 App 定向回归405项（0失败、4忽略）、Data589项，以及开启溢出检查的 Linux/Web 构建；这些结果绑定同一10949项选源快照。原Task50/脚本Native恢复和转场首灰等时序仍未全部对齐。

Linux实际按键课程001失败：UP已走到(9,12)，但504次更新内未触发凤王剧情，因此没有捕获或SAVE验收成功。已定位旧格式Continue缺少人物高度缓存、地面更新不补初始化；正在修通用载入路径，保留有效存档缓存，不向测试存档写入高度绕过。ROM和用户存档在全部已结束门禁中均未改变。证据见 `assets/recreation-navel-rock/progress-002.json` 与 `assets/recreation-navel-rock/audits/native001-root-failure-001.json`。未部署网页。


### 2026-10-16 旧存档高度修复与凤王 Linux 实际验证

候选007修复通用旧格式Continue高度初始化及普通/QuestLog坐标事件高度检查；有效缓存保留、事件只读previousElevation、事件0通配。定向App044实际476通过/0失败/4忽略。Native005真实按键课程已exit0：1609次更新/PNG/postread、4828RPC，触发凤王、MasterBall捕获、完整Mon及背包物理slot0孔检查、普通SAVE两次YES后164次无新按键自动退回地图。完整83键载荷保留，8个新field bank仍未对照原状态完整分类；不是整个存档RAM或整段Navel进度验收。ROM/用户存档均未改变。

Web001真实跑到昵称问题，但自动脚本Resolving的A跨RAF误选YES，CLI1；未通过SAVE/冷载入。已准备未注册Web004，等待当前FullApp045实际结束再绑定。Full045 Root session75866仍活跃、3450/3451已结束，已发现5项失败（地图OnFrame、roamer结果、Seafoam海流、museum转身、registration节拍），不得以定向绿色替代全量结果。后续还需修原战斗Go!/动画后额外按键与Gotcha/DataAdded段落按键门，以及Task50/NativeVM/转场原时序。当前证据及精确句柄见 `assets/recreation-navel-rock/progress-003.json`。未部署。


### 2026-10-16 — 全量回归 045 的五项失败后续

Root 已真实等待 Full045 退出101：3435通过、5失败、11忽略；11019项选定输入稳定，ROM、原检查点和两个用户存档均未变。046定向回归实际退出101：87通过、1失败、3忽略；11020项输入稳定，四项保护文件未变。

产品修复：普通野战与游走战共用有效Caught快照，补齐SUICUNE捕获登记；场景锁定期间不派发新的水流/自行车/跳跃动作，已发出的held movement继续执行，保留待执行水流。新增回归验证锁前暂停、解锁派发、重新锁定后仅完成已有一步。046中游走捕获、新旧高度、Strength、水流与图鉴相关检查均通过。

测试修正：博物馆从动作创建回调开始采四帧，仍要求7,7,2,2；图鉴页先等真实palette readiness，保留像素、缩放、输入与返回断言。046剩余OnFrame失败的实际末态为Center、Harbor=3、Bill对话Box；测试已超过码头剧情又按A交互。因此仅将测试停止条件改为原Harbor run退休、地图为Center、变量为3，并允许Center自己的OnFrame剧情，未修改生产剧情。

Full047现已启动，等待实际终态；本次生产修复后的Linux/Web完整流程尚未重新验证。此前Native005通过及Web001失败仍只属于当时的007源版本，不能替代当前版本验收。共享战斗文字段落门与自动Go/送出流程仍在未注册候选中，未计作完成。


### 2026-10-16 — Full047结案，游走结果位与共享文字窗口修复

Root真实wait：Full047退出0，3443通过、0失败、11忽略（11020选源稳定）；retail-roamer048退出0，77通过、0失败、3忽略（11021稳定）。当前ROM BPRE revision0按原WON位停用结果1/3/5/7的游走神兽，保HP/状态/迁移与whiteout先后；新增七结果Game回调回归，不称自然Roar平台实测。

共享MailMessage改为pending live-window源，VBlank消费请求；同window替换保旧visible和未完成请求。049真实compile101：旧三Rust oracle模块共7处访问人工queued snapshot，不曾执行测试。已保留旧fixture/失败证据，四套原C外平台绑定改为真正RequestDma3Copy/ProcessDma3Requests活源，6384课程/772993帧保留所有input/task/control/CPU/mapCPU/copycount比较；只修pending/visible呈现域及无效独立queued种子。050真实退出0：145通过、0失败、0忽略，11276选源稳定。所有四项保护文件始终未变。

当前源尚未作Linux/Web新build或完整实际流程；Full047早于后两生产改动，不能冒作当前全量通过。捕获raw printer与真实audio/visible窗口移交候选尚未接入；automatic opening继续要求原球/闪光/血条/primary cry控制器，不能以旧160帧校准时钟充作原完成。隐藏道具15行420byte整表、计数与原mapload/QL owner候选已封存但尚未执行Rust测试。详见 assets/recreation-navel-rock/progress-005.json。


### 2026-10-16 — 隐藏道具原表与实际地图载入 owner

已接入原15行×3tier×8slot的420byte隐藏道具表，受保护ROM唯一偏移0x08479D34逐字节比对；NewGame先标记全部点位已取。原saved u16步数计数上限1500、脚步不抽签；真实warp/camera载入在OnTransition后清计数、按原序置全部flags，再全15行各抽一次tier；Continue不刷新。QuestLog仅WARP走默认header/临时数据准备与OnTransition/刷新，发生在记录template/object覆盖前；NORMAL恢复记录layout且不刷新。更大地图载入ambientcry/flash/实际callback时序仍未补齐。

Root实际wait：Data051退出0，590通过、0失败；App052退出0，113通过、0失败、1忽略。两门11329选定输入稳定，27个外部原源码引用前后核对，ROM/原检查点/两用户存档四项均未变。原C38例、全flags/RNG/写入顺序比较及真实Game脚步/warp/camera/Continue/QuestLog所有新测试通过；未以受控prefix冒充完整原maploader执行。

capture原始文字/同回调SE/窗口移交候选尚未接入，另有POKEDUDE early-return修正002必须配套。真实ball/shiny/healthbox/primarycry送出仍未注册；Native004/Web005作者在准备。当前源没有新Linux/Web build或实际完整流程；Native005通过与Web001昵称按键失败仍属于旧007。Full047早于后续产品修复，不计作最新版全量绿色。证据见 assets/recreation-navel-rock/progress-006.json。


### 2026-10-16 — 捕获原文字、PC传送与End owner

已接入B_WIN_MSG原字节printer/controller、Gotcha267与DataAdded271真实freshAB、WAIT_SE/PLAY_BGM、nickname269独立输入门，以及POKEDUDE实际early-return268。Game在当前callback的ball/sprite音效派发后查询真实SE1/2，再跑文字控制码。NO/Give/End保已发布窗口；Naming case2真正free。PC原4模板整串匹配ROM，保持FB/EOS与controller完成后waitmessage64，终止重置0。新像素回归发现End后release仍越scriptlen重开actionMenu，已在common director处真实退休，保视觉/controller/printer/exit。

053实际101：246通过/7失败/4忽略（旧测试仍用自动文字/过早nickname）；054迁移5测试实际0。055实际101：253通过/4失败/4忽略（新窗口回归抓到真实End菜单覆盖，另初始健康Option缺失fixture）；全部失败保留。修生产End与仅初始native status0 fixture后，056实际0：257通过/0失败/4忽略，11523选源稳定。新4回归保全224x32像素、全Mon/Party/PC槽及原64次callback。057实际list0，保留Full047所有3454 descriptor及multiplicity，现3473（含原5重复项）；不冒作当前全量执行成功。ROM/检查点/两用户存档始终未变。

Native006 checked release实际build0但未启动平台验收。新原完整C证据揭示先前传奇Seen结论错误：LEGENDARY与GHOST_UNVEILED同0x2000，HoOh0x42000先命中该branch并SetSeen，不能只看后else排除表。旧端口及Native004/Web006的falseSeen期望保留历史；当前正修rawflags规则并准备Native005/Web007，新build/真实课程待后续。开场精确Seen callback、全局Task/Sprite、sendout、NativeVM/Task50与Ghost主线仍在实际Host实现中，不能称完整复刻。详见 assets/recreation-navel-rock/progress-007.json。


### 2026-10-16 — Seen原规则纠正与当前双端捕获/SAVE/冷重载

修正原LEGENDARY/GHOST_UNVEILED同0x2000的branch优先；HoOh0x42000在初遇战斗登记Seen，仍明确当前constructor hook不是精确原opening时点。Data058实际591通过；App059实际294通过/4忽略。Full060实际wait101：3458通过/4失败/11忽略，11577选源稳定。3捕获旧驱动仅迁真实267/271 freshB、269ready及完整PC原串，Root逐字inverse确认其余代码未变；App061实际3通过，YES36/9/22/return与全部页面53assert保留。剩Perish实际规则/倒数/HP和faint顺序缺口，不能称当前全量绿色。

Native007/Web003开启溢出检查实际build0，和App061同11634选定输入。Native006实际Root45339/wait0：1592输入/PNG/postread、4777RPC，初Battle449 Seen且未Caught、267 ACK1131后1134才Caught、269ready1265鲜B，224x32窗口答案CB像素不变、下一release仅统一调色不改字形；普通SAVE最终YES后164idle自动回地图。独立audit003重算全83-key载荷、完整44字段Mon/544Mail/PC/Bag孔，8新field bank全内容仍明确未独证。旧audit001 external集合误配和002遗漏真实renewable0→1已保留失败，003按真实before来源/原counter服务收口。

Web002实际Root94096/wait0：2新文档、8原HTTP200响应正文绑定4实体、40PNG、108+24真实DOM事件；捕获/retained269零新键/普通SAVE→reload Continue→第二普通SAVE，cold RAM完整Mon/544Mail/PC/Bag孔严格保持。5关键PNG直接查看，独审web002-independent-002通过，无console error；原警告与RAF采样限制保留。直接画面另发现HO_OH显示为HO?OH，原名HO-OH等标点映射正做独立修正，不夸整段原画等价。

Perish next001在独立续审发现fatal后无完整EXP/替补/终局，禁止应用，保原C5937/AI128/team32实际证据并做next002。真实NativeVM/Task50候选冻结未运行，14未接服务不隐去；真实sendout与Ghost仍在候选。当前ROM、检查点、两用户存档不变，无提交/合并/切分支/远端部署。完整目标保持active。阶段证据：assets/recreation-navel-rock/progress-008.json。


### 2026-10-16 — Perish002 与原作默认名（progress009，仍在回归）

- 已集成 Perish002 的独立施加、3→2→1→0、归零 HP/ACK/倒下后经验与替补续行；8 项新测试（含32条实际 Battle.update 课程）通过。C6097例仅相应原叶/调度域，不宣称全链等价。
- 默认名补齐 FARFETCH'D / MR. MIME / HO-OH；原412行名称表与ROM逐字节相同。Data062 实际594通过。保留昵称、存档和内部标识。
- App063 实际1160通过/3失败/3忽略，11738输入稳定、保护文件不变。旧失败经064回溯精确定位 MEMENTO stat-floor 分支仍错误自杀，早先仅归因为Perish不完整。新增两名字课程在原图鉴登记页后的269等待超时；正在补真实页面输入，不放宽断言。HoOh完整新课及三条旧捕获迁移均通过。
- 当前11738快照尚未重新构建和验证Linux/Web；旧Native006/Web002保留为11634历史验证。没有部署。详情见 `assets/recreation-navel-rock/progress-009.json`；完整复刻目标仍active。


### 2026-10-16 — progress010：名字与临别礼物回归闭环

- NameGame002 用真实关都登记页就绪状态按一次A并等待实际关闭；HUD/九段原raw文本/存档内部标识等原断言保留，App065三条实际Game课全通过。
- 临别礼物原stat-floor失败现在不再让使用者倒下；004补真实PP1/2、回放不重复扣、PP0不写永久party、正PP按active新值赋回。保001断言，并验证216分支与72不同步/临时招式课程。原Cmd_trymemento2704+Cmd_ppreduce1280叶已独立编译对照；完整Protected专用脚本/MoveEnd/原临时mask仍待完成。
- App066发现PP缺口的真实失败保留；App067实际29通过。App068全量实际3479通过/0失败/11忽略，耗时796.172秒，11816选源稳定、ROM和用户存档保护文件不变。旧Full060四失败在当前全量均通过。
- 原生出场003只读审查全部988引用与完整patch-check通过，仍未集成/编译。Return002、Field80、Ghost/原战斗入口和新平台作者还在独立候选阶段。当前11816快照尚未重做Linux/Web发布构建及平台验收。完整目标保持active，无部署。
- `assets/recreation-navel-rock/progress-010.json` 记录终态；running版保留历史。另有Wish/Ingrain/PerishSong的六条PP诊断草案，尚未运行，不能把目前测试全绿当全招式PP已还原。


### 2026-10-16 — progress011：原生出场接入与首次实际回归

已接入 NativeSendout003 的普通/FRLG传奇单打问候后出场路径与唯一共享任务池。069实际编译101，10个接口/测试可见性错误保留；Root修四个parent方法可见性、Growth只读共享数据接口和新测试副本的三处等价phase观测，原冻结测试不改。070实际退出0：6通过，涵盖原1700行sprite课程、两条field任务和真实Game十二球/闪光/绘制只读/下一callback任务交接及传奇flags；071完整Data594通过。两门12030选源稳定，ROM和用户存档保护文件不变。

上一版Full068的3479通过属于11816旧快照；当前出场改动尚未全量App或新Linux/Web验收。Go文本原模板/FD05昵称10byte边界和真实exec-bit文字controller仍有已确认缺口，正做未注册候选。Field80/YESNO、NativeVM/回场、Ghost003与真实战斗入口均未计作产品完成；无部署。证据见 assets/recreation-navel-rock/progress-011.json。


### 2026-10-16 — progress012：原作 Go/出场与双端实际闭环

已接原STRINGID1的8B sText_GoPkmn、FD05实际当前宝可梦昵称10 nativebyte边界及同一exec位文字控制器。原源与完整ROM唯一偏移4183134核对；三新测试含普通/传奇×三档文字6课通过。073实际17通过；074全量真实退出0：3486通过/0失败/11忽略，795.334秒。Native008与Web004开启溢出检查build0，均与073/074同12110选源，保护文件不变。072在接Go前274通过，保为较早快照。

Native actual007真实Root33266退出0：1858更新/PNG/postread、5576RPC；Go实际EOS465→controller清位466→throw任务467，owner452→资源完成610，无新增等待期按键。两新PID、默认OS8MiB、捕获/普通SAVE/冷进程Continue后第二SAVE通过。Web actual003真实Root83271退出0：2文档/8原HTTP200正文/43PNG、46+24真实DOM事件；实际WaitGo/WaitSendout/Done无新增等待按键，捕获/普通SAVE/真实reload/第二SAVE通过。Root两端原始记录独审和5关键PNG各直接查看；HO-OH标点、球/人物/菜单可见。

保存复核区分首次fixture→SAVE的83-key并集与两次实际SAVE的81-key并集；冷SAVE仅SavedGame+1/play_frames变化，完整44字段捕获Mon/544B Mail/物理背包/PC等保持。Native独审001误用83常量、002误把stats有序pair与dict直接比较的失败脚本/实际exit1保留；003核正确值和精确pair顺序通过。没有改产品或原验证脚本；八个首次规范化field bank内容语义仍未独证。

当前只证明普通/传奇单打问候后的此批出场；初始Draw/Seen/其他模式/完整场景仍open。PP002和Field80/NativeVM003/YESNO001冻结但未编译/接产品；Field001会全局切不完整VM，禁止作为可玩替换直接应用。正在做002显式互斥owner/真实生产服务闭包入口及后续Stop/UI原owner迁移；不能label硬编码或错误后fallback。Entry/Ghost/回场仍在未注册工作。无部署/提交，完整复刻目标active。详情 assets/recreation-navel-rock/progress-012.json。


### 2026-10-16 — 祈愿/扎根/灭亡之歌 PP 原值与真实回合修复

075真实退出101：六条新原诊断全部在PP断言失败，eager/live均显示Wish10未变、Ingrain20未变、Perish5未变。保原失败证据后，Root独立复核77引用/两整段原C/Pressure count源循环/9次原C实际0及六同trace，接PP002 full patch一次；不叠001。三个状态早返接原PP值叶，Memento只委托同叶；自用Wish/Ingrain不收敌Pressure，Perish另执行独立effect Pressure扣费，含失败分支。临时moves不覆永久槽、正PP赋active新值，已有Memento语义保留。

076实际94通过/0失败；077全部battle::+game::实际2607通过/0失败/8忽略、895过滤，246.359秒。六条原诊断文件/断言字节未变，注册迁至002字面子模块无重复计数；12672原C值行Rust对照通过。两门12182选源稳定，4保护文件未变。相对progress012产品只变Battle.rs与新battle_pp.rs/battle_status_pp.rs，Game/Data/出场捕获等源码未变。

原PP wire-controller时钟、全局slot/marker/mimickedMoves/LastUsedAbility producer仍未完整迁移。SleepTalk实际晚分派会跳过三早返效果，还涉及PP/Pressure/过滤/ChoiceBand move-end，正做独立未注册上下文/dispatcher候选；不能拿本批PP值叶或受控rebound课称其已完成。Field002正在补真实生产Sign/YESNO的完整服务+原文依赖闭包接入，其他NativeVM/UI/Entry/Return/Ghost工作继续。当前批没有新全量App或Linux/Web构建验收；前074全3486与双端Go捕获/冷SAVE属于旧12110快照。无部署/提交。详见 assets/recreation-battle-pp/progress-001.json；完整目标active。
