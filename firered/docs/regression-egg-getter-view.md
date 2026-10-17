# 蛋的读取、队伍窗口及 SUMMARY

2026-10-14；本次范围是蛋/坏蛋的显示 getter、队伍卡片与场外动作菜单，并接入已有 SUMMARY 生命周期。完整火红复刻仍在推进。

## 修正

- `Mon::display_name` 按原 getter 的顺序，坏蛋为 `Bad EGG`，普通蛋为 `EGG`，然后才使用普通成员的昵称。真实赠蛋、培育屋产蛋保存的 `タマゴ`/Japanese 数据仍保留。新增只读 `summary_is_egg` 和 `species_or_egg`，没有更改存档结构。
- SUMMARY 采用 raw egg 或 bad marker 的屏幕判断，使用通用蛋画像/INFO/单页控制。坏蛋的孵化提示固定 LongTime，来源固定 DayCare。场外和双打强制 SUMMARY 都按这个屏幕规则设置 loader 与禁止翻页；其他战斗发送/行动判断没有被替换。
- 队伍窗口按 **raw egg** 选择原 `MainNoHp`/`WideNoHp`，仅打印昵称，不打印等级、性别、HP 或 HP 条。图标按 SPECIES_OR_EGG；bad-only raw egg=false 仍保留普通窗口和动作，但显示蛋图标。
- 蛋图标使用原素材的两帧。原 PNG 没有 tRNS，读取时补硬件 palette0 的透明像素；现有素材和 converter 没有改动，PC 使用的 `egg_icon()` 仍提供 frame0。
- 通用 status 的 HP0→FNT 优先于毒等主要状态；None/Sleep0/Confusion 不当作主要状态。主要状态/FNT 隐藏等级，健康成员保留等级。status 素材原本逐帧连续打包，修正此前按八列横排读取的错误。蛋仍走原通用 held-item/ball/status 路径。
- 蛋动作固定 SUMMARY/SWITCH/CANCEL，singleton 蛋也能进入 SWITCH grab；普通 singleton 不添加 SWITCH。场外动作行按招式槽顺序保留重复招式和 ITEM/MAIL。三行及以下菜单停在边界，较长菜单循环；A 优先于 B，之后严格匹配单方向，组合方向不移动。
- 非 INFO 成员浏览只跳过 raw egg，与原 `SeekToNextMonInSingleParty` 一致；bad-only raw=false 可以被选中，屏幕才强制 egg。没有将这种诊断组合自动归一到 INFO。

## 独立原作参考

[getter/SUMMARY/action/seek oracle](../../assets/recreation-egg-getter-view/oracle/audit.md) 包含 25 个完整原函数，五个 host C 输出共 1384 行；编译及五次执行均实际 exit0。完整源文件、原函数和资源字节的 hash 及范围记录在 manifest/integrity。模型只有一个 raw egg flag，产品测试仅映射原 header/substruct 一致的 bits0/3/4/7；其余位组合保留在 oracle，不认证为 JSON import。

[菜单输入 oracle](../../assets/recreation-egg-getter-view/oracle/menu-input-audit.md) 包含六个完整原函数、helper 和 party task 各 1024 行；编译及两次执行 exit0。复查后再执行完整 `CursorCB_Cancel1` 的 1024 行 reference，编译/运行 exit0，B 取消由 task 和 callback 各发一次 SE_SELECT，A 取消只有 callback 一次。旧叶化 task 输出保持原样。产品对照最终 512 个 A/B/d-pad 新按键组合，核对动作优先、边界和取消声音；其他 A callbacks 在 oracle 仍为 spy，其生产一次声音由原对应函数和事件测试确认。

[队伍显示参考](../../assets/recreation-egg-getter-view/party-view-audit.md) 包含原控制函数和 34 行左右列样本。原 indexed egg/status PNG 独立扩展的 RGBA 与产品取帧逐像素核对，覆盖 NoHP、图标两帧、主要状态/FNT、独立 BG/OBJ fade 和前景窗口遮挡。

这些 host oracle 的加解密、GPU、字体上传和 sprite 创建存在明确 leaf；它们证明控制分支、资源字节/选择及请求参数，不证明原 ARM/DMA/OAM 执行或原 ROM framebuffer。SUMMARY 绑定测试使用共享 renderer，不把它当独立 ARM 像素参考。

## 验证记录

最终命令、原生场景、截图审查及源码/二进制/源存档 hash 记录于 [acceptance.json](../../assets/recreation-egg-getter-view/acceptance.json)。本轮没有发布远端网页。

| 检查 | 最终结果 |
| --- | --- |
| 姓名评分师专项 | 1 passed / 0 failed |
| 蛋显示/菜单专项 | 11 passed / 0 failed |
| data 全量 | 513 passed / 0 failed / 0 ignored，3.41 秒 |
| app 全量 | 2765 passed / 0 failed / 11 ignored，214.65 秒 |
| Linux debug-server 构建 | 实际 exit0 |
| Web wasm32 检查 | 实际 exit0 |

所有命令由 supervisor 实际 `child.wait` 获取终态，65 个所选源码/素材/夹具在命令初末和最终当前版本的 hash 一致。最终 Linux binary SHA256 为 `12e224c90b11af2000163e0c8aa51604c4072bc62eabe4ae7c76b9eac0b23d9d`。

最终 native driver 实际 exit0，152.32 秒，七个 app 均由测试工具主动 SIGTERM、返回 -15 并回收。真实 Water Labyrinth gentleman `giveegg` 得到第六只 TOGEPI（raw `タマゴ`、language1、同玩家 OT、metLocation253、cycles10）；培育屋用私有父母槽 fixture 经实际 `daycare_step`/make_egg 和 NPC YES 领取 CHARMANDER（raw `タマゴ`、language1、同 OT、当前 metLocation146、cycles20），没有手工供给或改写领取后的蛋。

其余场景验证 raw 日文蛋、隐藏属性对照、bad-only、coherent bad、普通→蛋→bad-only→coherent bad→普通的 INFO 成员提交。Lv5/HP18/max18/male 与 Lv99/HP1/max999/female 的蛋在两种队伍姿态下整帧相同，仍保留 Poison、held item、ball。所有查看/返回后的原始成员字段和 bag 保持不变；源 v57 存档 SHA256 `9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120` 不变。

154 张 native framebuffer 由 15 张按记录顺序的联系图完整覆盖。独立审查员已逐图目视，root 另看三张联系图及四张关键单张。最后因姓名评分师测试更新而重新构建/运行的 154 PNG 和 15 联系图，按 case/label/order/path 及完整字节 hash 与已审查快照全部相同；两方独立核对后继承视觉审查。见 `party-final-review.md`、`visual-review.json`、`visual-inheritance-manifest.json`。完整视图没有新增缺陷；这些截图是 Linux 进程 framebuffer，不是原 ROM 或宿主 OS/GPU 截图，声音请求事件也不是扬声器听感证明。

首次 root 专项失败是新测试中原 glyph 解码器的 u8 加法求值溢出，10 pass/1 fail、actual exit101。修正测试解码的括号后重新运行；原失败源码、日志和终态保存在 `first-targeted-decoder-failure/`。产品代码不因该测试故障而改动。

第一次修后专项/data/Linux 通过；继续核对完整取消 callback 发现原 B 第二次音效请求未接入，主动停止仅本任务的全量测试子进程，监督器取得实际 -15，保留 `before-complete-cancel-sound/`。补齐生产 B 请求、使用完整取消 oracle 后重新进行最终验证，不将被中断的全量测试当作通过。

首次 native driver 实际 exit1：真实 gift/daycare 已通过，第三场景的状态图标采样仍误用原 PNG 的八列而非独立 RGBA 的连续帧。失败脚本/终态/截图/私有存档/协议完整保留在 `native-first-failure/`；修复 driver 为一列、读取独立原 PNG 扩展 fixture，使用最终新构建重新验证所有场景。没有为满足该旧脚本而改变生产。

第二次全量取得实际 exit101：2764 passed/1 failed/11 ignored，唯一失败为旧姓名评分师测试将 egg 的 display_name 期望写成 TOGEPI。原 getter 对照明确是 EGG；更新该 `#[test]`，同时捕获原昵称和物种并断言拒绝改名后两者不变。姓名评分师生产逻辑没有改动。原日志/终态/原测试源码保存在 `before-name-rater-test-update/`，更新后专项及全量重新执行。

## 范围边界

此轮验证的是当前 JSON 模型的正常蛋、coherent bad marker 及 bad-only 诊断样本；没有接入 raw GBA 加密存档/checksum 导入。bad-only 在非 INFO 页被选择时原代码可能保留上个成员的 Skills/Moves buffer，这种异常非 INFO 全画面没有认证或补齐。Mon 尚无 Pokerus 字段，原 PKRS 参考行不能作为感染路径已实现的证明。

真实领蛋和当前 app view 参考都使用非零物种。数据 getter 保留 species NONE；选中空物种且带蛋标记的异常 SUMMARY portrait 没有认证，不能从正常蛋画像测试推导该诊断状态已完整复刻。

菜单测试验证 sampled press edge，不认证原 JOY_REPT 长按重复的时间；图标两帧参考不扩展到原 sprite bounce/OAM 调度。此前 MovesInfo 的完整翻页/窗口上传、原 ARM 资源时间和更大范围的剧情/活动/平台工作仍需继续。
