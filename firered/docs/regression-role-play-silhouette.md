# Role Play 白色目标轮廓控制器

2026-10-12，证据 assets/recreation-role-play-silhouette/。原battle_anim_effects_3.c:3122–3220与battle_anim_mons.c:1945–1990。使用者在己方→目标背面图，x使用者−20；敌方→目标正面图，x使用者+20。目标种类跟随transformSpecies；附加图像y=使用者rawY+复制种类back/front y_offset，不加8、不扣elevation、不截104。原FillPalette WHITE，index0仍OBJ透明。额外sprite subpriority5，priority按使用者GetBattlerSpriteBGPriority（默认id0/3为2，id1/2为1），半透明OBJ，BLDALPHA初0/16。

原step1 counter后增old>1，每3callback alpha++，30callback升至10/6；step2直接ObjAffineSet矩阵每callback xScale−16/yScale+128，扩为double-size，9次后删除附加sprite，下一callback DestroyAnimVisualTaskAndDisableBlend。9次矩阵的最后一步与销毁同callback，不应该在下一OAM frame画出112/1408。任务共40callbacks，无Random。

新增RolePlay状态机和逻辑/传输后drawn轮廓：30淡入/9矩阵/cleanup；目标源mask填白、原直接Q8矩阵采样、64/128边界，己/敌方视角。单打在动画前景绘制，双打排序sub5|priority；复制sprite混色从绘制mons前BG快照读取，避免把当前OBJ像素当底色；共享原blend_pixel expansion。debug输出species/back/pos/alpha/matrix/double/priority供实机审查。

2新tests：16actor/target组合核对原图种类/rawYoffset、优先级、0..10alpha、逐frame矩阵、旧OAM视图、39删图/40关alpha/任务、无Random/fallback；6个front/back与矩阵case逐pixel核对白色mask/目的双倍边界和BG混色（预设底色RGB40/80/136，其他OBJ为红，必须输出174/190/211）。首次新render fixture蓝色预期误算208，实际扩展17→140后211，修正预期，无生产逻辑修改；focused-final2通过0失败0.03s。

尚未验收：当前BlendBattleAnimPal目标染白任务仍用既有Fixed时长，完整monbg/清理、共享blend与其他OBJ重叠时GPU状态、Unown/Spinda人格与原奇特跨party personality来源、Deoxys ignore-form以及精灵/矩阵资源不足行为未覆盖。本轮不将完整RolePlay动画或原CPU/framebuffer逐frame比较当作已完成。完整剧情/活动/平台goal仍继续，无提交、部署或原档修改。

完整监督1301710/子1301711 exit0：2612通过/0失败/11忽略203.88s（监督207.95s），九源码hash当前一致。Linux build23.87s/Web wasm check31.72s完成。

Native私有v57 Route14 Twins正常菜单RolePlay目标己方Seaking，受控burned Alakazam/SYNCHRONIZE→WATER_VEIL。705callbacks/144movie观测；39个连续轮廓frame53..91，speciesSEAKING/back=true/raw位置12,91/priority2；alpha0..9各保持3frames、alpha10保持9frames，原矩阵256/256保持31frames，240/384至128/1280八次可见每次1frame，最后112/1408未显示便删图。7张alpha/matrix与success/cure/icon3PNG实际查看；success与cure各65typed、HP177/47/partnerPP40保持且旧BRN到治愈文字结束后才消失。原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binaryf4e68628aed658a37d569d030a0d4c0fe8595c7a6906124f5eb74b0a9fc843be，独立native已退出。受控队伍/速度/状态fixture不是自然获得或原作逐frame图像证明。完整RolePlay目标染白/monbg仍缺，限定本轮验收范围。
