# 双打替身转本体后濒死回归

2026-10-12，证据 `assets/recreation-double-faint-substitute/`。最终结果如下。

原 `Player/OpponentHandleFaintAnimation` 两阶段：首阶段 behindSubstitute 时调用 Special_SubstituteToMon，等待 specialAnimActive 清除后才SE_FAINT及下沉回调。Special_SubstituteToMon直接创建 AnimTask_SwapMonSpriteToFromSubstitute(TRUE)，end等待真实task死亡。原task state0每回调x2±5，u32(sprite.x+x2+32)>304时进入state1，在屏外reloadgfx再state2回到x2=0；玩家负坐标的u32回绕不能改成单纯右界检测。

MoveAnim新增原task机器，TRUE/FALSE都支持，图片选择独立于逻辑sub HP，按已有OAM一帧延迟发布；不使用默认猜测lifetime或消耗Random。双打新增FaintStart/Swap/SwapController：先64pause，然后实际Special_SubstituteToMon/self四位置binding，task完成才SE_FAINT/Slide；转换标记防止剩余逻辑sub HP令下沉精灵重新变回替身，FaintClear才清sub HP。无替身走原首/次两控制器调用。debug报告逻辑substitute_hp与当前substitute_pictures。

双打默认画面与既有四角色动画renderer使用原替身front/back64x64精灵；GetSubstituteSpriteDefault_Y为baseY+17玩家/baseY+16敌方，替身不吃宝可梦闪光调色。素材来自原decomp已确认参考PNG，RGBA转换只令OBJ index0透明，不改尺寸或像素，provenance.json记录hash。

2新tests：原脚本四位置×两个方向，逐任务callback验证unsigned边界/reload/回程/OAM显示并保持其他角色offset、无Random/默认lifetime；live四位置反冲HP0仍有替身时，swap期间逻辑sub HP/图片/后续PP与下沉offset保持，reload后显示本体、task结束才下沉、FaintClear才清替身。substitute_相关31通过0失败30.00s；接入前live_double_21通过0失败1.00s。

仅濒死替身过渡已接入；普通招式的临时替身转本体/返回替身、替身破裂的fade任务、普通Substitute建立动画尚未完整接入，不能把本轮替身默认画面当作所有替身动画完成。特殊形态坐标、friendship、镜面招式独立记录表、多目标/多段/Explosion、NoAnimations/monbg及原CPU/framebuffer差分继续待验收。完整剧情/活动/全部平台goal不变，无提交/部署/原档修改。

完整监督495484 exit0：2589通过/0失败/11忽略231.91s（监督242.33s），9源码hash一致；Linux build29.48s/Web wasm check36.39s exit0。

Native私有v57正常Route14 Twins交互/菜单，受控Substitute/TakeDown/Growl/速度及HP46，首回合使用替身后HP1，下回合反冲HP0时替身HP仍34。558回调，29swap observations，玩家x2移出左边界、屏外换图再返回，回程显示本体，之后下沉15px、图片及血条隐藏，FaintClear才sub HP0；搭档PP保持、每callback LCG核对，swap/slide仅VBlank。五PNG实际查看。binary bde44c4cbfe8bcb02c2417875b9eeb30d6b3e9c639cfbfd6d5dbcd0eb8417b13，原checkpoint 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native退出。受控非法Charizard招式fixture不是自然获取/通关证据。
