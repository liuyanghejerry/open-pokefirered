# 双打能力麻痹第三行滚动及提示顺序

2026-10-12，证据 `assets/recreation-double-ability-scroll/`。最终验证结果如下。

原PkmnWasParalyzedBy是 source/ability\nparalyzed target!\lIt may be unable to move!；\l在普通非link battle需fresh A/B确认，滚动后继续打印第三行；print controller完成才waitmessage64，再status icon、Synchronize等后效。原BattleWindow B_WIN_MSG FONT_NORMAL height14/lineSpacing2，行距及scrollDistance16；不能直接用场景对话现有15px。

ability_status_text改为原\l，prefixed_battler_name读取原party healthbox_mon，Transform不以临时物种称呼原party。BattleLearnPage共享manual/EOS脚本打印路径接scroll prompt，fresh键确认/SE_SELECT、erase/逐像素scroll按options slow/mid/fast1/2/4px，字体计数不因prompt确认加速，settle后继续glyph/EOS/wait64。Dialogue增加参数化tick_scroll_height；原field tick_scroll保留15px，battle明确16。draw_message按top_line/scroll_px及实际revealed budget取可见行，部分滚动的glyph只画进120..151窗口，不覆盖框；完成后丢弃首行，第三行完整可见。debug增加visible_caption/text_scroll。

5新增tests：三速度fresh-key prompt/300无输入保持、16px移动/其他键不抢scroll、第三行EOS后controller+64等待；中途glyph裁剪不污染上下边框；普通manual battle页scroll完需末尾确认；live STATIC prompt期间old status icon/Sync/partner PP/RNG保持，第三行完成65typed callbacks后才发布图标/反射；Transform SYNCHRONIZE两方仍原party名及原\l文本。相关scroll_11通过0失败0.32s（含已存在field scroll tests）；其余live/table tests由full覆盖。

初编译失败为新debug json值裸block宏解析，包expr括号及重借用修正。初live23通过2失败为旧idle helper停在新\l，helper只在post-message真实wait时确认，保留原固定wait检查，未删scroll等待。原能力表字符串断言更新为原\l，泛用旧3line pagination fixture未改。

此轮不代表所有技能/战斗message控制器完成。Cute Charm等其他原文本断行、预防提示/状态不能行动、残余/多目标/多段/Explosion、Substitute建立动画、特殊形态/friendship/镜面表/NoAnimations/完整monbg/CPU framebuffer差分仍待继续。完整剧情/活动/全部平台goal保留，未提交/部署/原档修改。

完整监督1417903 exit0：2599通过/0失败/11忽略203.12s（监督203.29s），9源码hash一致；Linux build14.25s/Web wasm check19.52s exit0，focused scroll11通过0失败0.32s。

Native私有v57经原Route14 Twins交互/菜单，受控Scratch/attack20/速度与partner Pikachu/STATIC/types，原目标环选择己方Pikachu、NPC能力未改。idle offset0/1真实roll未触发，offset2自然触发；未设置RNG。521单callback观测，另scroll prompt下idle120callbacks，旧status badge/HP/partner PP40保持，raw LCG恰120次VB。MID 2px scroll记录0/2/4/6/8/10/12/14再top1，完整16px；第三行It may be unable to move!可见后65typed callbacks（controller+wait64）才PAR发布，滚动/caption每step只VB。prompt/mid/third-before-icon/published-PAR四PNG实际查看。binary 0d23a9ff5743c7f6ed7460dd20856967cb2003399eb4b0469df83986ee8fdbc5，原checkpoint 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native退出。受控team/stat fixture非自然获取或全CPU/framebuffer证明。
