# Psychic 背景原索引调色循环

2026-10-12，证据 assets/recreation-psychic-palette-cycle/。原battle_anim_effects_3.c:1356–1409：SetPsychicBackground初始化仅设置func并gAnimVisualTaskCount--，task仍存在。step每4callback把faded palette2的1..11右移一格（11→1），0/12..15保持；unfaded不动。旋转后才检查(u16)args7==FFFF退出。FadeScreenToWhite同循环，但faded与unfaded都旋转。本轮不把Psychic当作滚动任务；StartSlidingBg为独立任务，尚待移植。

保留原indexed PNG/tilemap像素，27背景新增indexed_offset与RGB555 palette16及move_anim_bgs_indexed.bin，原RGBA payload不改。725760可见像素逐像素从索引/原RGB555 palette重组后与原RGBA的RGB555域完全一致；不通过RGB反推索引（重复颜色会合并错误）。asset索引roundtrip/hash记录已保存。

新增实际BG unfaded/faded/drawn RGB555 palette，载入palette2、palette任务和normal Fade从unfaded原色写到faded、immediate init整盘上传也传输实际颜色。PsychicPalette只改faded1..11，White变体也改base；single/double effect renderer按原indices读drawn palette，RGB按mGBA的(v<<3)|(v>>2)展开。其他未加载实际palette的bank仍保留既有coefficient路径，完整全512palette缓冲迁移尚未验收。

LiveTask.counted单独表达visual count，Psi/White task不阻塞wait/end但参与priority调度；创建frame补首个RunTasks callback（counter1），之后每4轮转，stop callback仍先旋转再退出。script args7每callback读当前值。不改变HP/PP/能力与RNG。

3新tests：原任务存活但visual0、4callback循环/faded-only/下一frame传输/结束退出；stop同callback先最后rotate与White base差异、0/12..15不动；normalfade从base覆盖循环色与相同RGB但不同index仍解码不同新色。focused-new3通过0失败0.00s；既有instant两项0失败0.00s。首compile闭包u16 mask推断i32，显式u32 shift/31u16修正；scope未改。

原四函数（SetPsychic/step/FadeScreenWhite/step）逐字提取、原task.h与host scalar/task/palette stubs编译执行6case：init visual0/alive1、3未转、4只faded转、8第二转、stop先rotate再alive0、White两bank同时转。源hash/函数hash/probe/CSV/acceptance保留；未运行ARM CPU、真正OAM或绝对frame oracle。

仍待：StartSlidingBg及全native tilemap/scroll尺寸、palette2之外完整512颜色/VRAM别名、跨动画非visual任务owner、其他palette操作、真正原CPU/GPU/framebuffer及完整剧情/活动/所有平台。本轮颜色循环与static indexed views不替代完整背景运动/全游戏验收。无提交、发布或原档修改。


完整验收（2026-10-12）：首次完整回归 exit101，启动到游戏交接测试发生栈溢出，原失败日志保存在 before-heap-palette-fix/。新增3份16-bank RGB555调色缓冲移到Box堆分配，避免增加MoveAnim/内嵌游戏状态的栈体积；未提高RUST_MIN_STACK或放宽断言。原失败交接用例正常默认栈通过1/0。完整监督3509947/子3509948 exit0，2630通过/0失败/11忽略203.31s（监督203.56s），14源码/素材hash当前一致。最终Linux build19.04s/Web wasm check3.89s通过。

最终binary d239d3033a27510a14efb47e03efe6015454109e7c7d09cfbf9dfd0a20a6ca91。独立v57正常Twins菜单，RolePlay705callbacks/144movie，SkillSwap788/191movie；success/cure各65typed，HP177/47与partnerPP40保持，原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变。二driver正常退出；heap修正前记录单独归档，不替代最终验证。

SkillSwap movie42/54/66/78/90/102/114/126/138/150的无OBJ/HUD区域(112,0,240,12)，每帧1536pixels，与原索引+RGB555 palette按1..11旋转后的mGBA e5颜色逐像素唯一匹配，依次rotate4/7/10/2/5/8/0/3/6/9；每12帧推进3次，符合4callback周期。两个流程最终field0..112与上一验收阶段逐字节完全一致；当前42/78及恢复截图实际查看，初版54/102也已查看。check-framebuffer.py可复算，palette-framebuffer-check.json保存全部11候选的mismatch数。这里只证明受控Linux动画的palette颜色/恢复，未证明ROM绝对CPU帧或整屏GPU。

source.diff、acceptance.json、原C六案例、索引roundtrip、日志/native协议PNG均保存。下一项StartSlidingBg原源审计保存：独立priority5非visual任务，signed16 Q8速度、敌侧条件反向、args7停止并复位BG3；屏幕尺寸从512×256切到256×256。27tilemap长度1280/2048/4096字节，当前240×112可见裁剪不能代替原滚动范围。仍需完整tilemap/VRAM内容语义、跨动画owner和其他任务、全剧情/活动/平台验收，完整复刻继续。无提交、合并、发布或原档修改。
