# 双打免疫扫描与能力变更招式控制器

2026-10-12，证据 `assets/recreation-double-immunity/`。完整2607通过/0失败/11忽略199.93s；监督2552433/子2552434 exit0（200.10s），九源码hash当前一致。Linux build20.34s/Web wasm check28.81s完成。

原MOVEEND_ON_DAMAGE_ABILITIES→MOVEEND_IMMUNITY_ABILITIES→MOVEEND_SYNCHRONIZE_ATTACKER。ABILITYEFFECT_IMMUNITY从id0..3找首个状态不兼容者，清逻辑状态/EmitSetMonData/执行AbilityCuredStatus后返回，再从0重查，直到无effect才继续。8能力/7种问题：IMMUNITY poison/toxic counter；OWN_TEMPO confusion；LIMBER paralysis；INSOMNIA/VITAL_SPIRIT sleep（同时清nightmare）；WATER_VEIL burn；MAGMA_ARMOR ice；OBLIVIOUS love。无HP/alive/absent额外gate，无Random。原治愈脚本只有print、wait64、updatestatusicon、return，不播放status或held-item动画。

新增typed ImmunityCure/ImmunityScan/DataController/CaptionRegister/Wait/Icon/Controller，在Contact及其HP/faint/status脚本完全返回后接入。先清battle逻辑；SetMonData仅写mon/party status不写HP/PP/ability；旧健康框badge保持到原两行ability cured its reason problem!完成65typed回调后发布，volatile cure保留major badge；随后从0重查。之后才attack Sync/item/下一角色行动。

为覆盖自然“获得免疫能力”场景，同一LiveDoubleStrike增加SkillSwap/RolePlay utility action：原attack文本/NO_ACC_LOCK_ON检查/trychange→原MoveAnim脚本与4角色binding→成功caption/wait64→ImmunityScan；失败pause32/caption64。能力在attack文本完成后、动画前改变，原party名、两行used/success文本；自身Substitute out/movie/back共用原task，后续PP/HP暂停。原RolePlay仅拒NONE/WONDER_GUARD，TRACE允许；Some("NONE")按ability0处理。原非live immediate API仍保持immediate风格，Transform及其他主状态招式controller未覆盖。Choice/last-move bookkeeping仍沿用既有框架，完整moveend items/tail未本轮重写。

6新tests：8abilities×4roles（32组合）及toxic-only/dead/Sleep0边界；四id serial0/1/0再2/3证明重查0且每cure65typed，sleep/nightmare/volatile保留major；SkillSwap获得WaterVeil后status-only party写回且旧BRN/PP/HP保持到图标发布；RolePlay TRACE成功/NONE/WG失败/held A不可缩短pause32且无accuracy RNG；四位置Substitute utility wrappers；NO_ACC sure-hit在airborne检查之前。focused immunity21通过0失败23.56s（含已有tests），最终live31通过0失败1.05s。旧caption helper只穿过无cure扫描，不自动跳过实际治愈。

SkillSwap/RolePlay动画调用原script，但现有AnimTask_SkillSwap、RolePlaySilhouette及BlendMonInAndOut的具体粒子/调色仍有默认或计时占位，完整图形/绝对callback parity未验收；本轮不把它们当作完整动画已复刻。残余/多目标/多段/Explosion、其他主状态技能（包括Transform后的免疫）、完整items/tail、特殊形态/friendship/镜面表/NoAnimations/monbg/原CPU framebuffer仍待完成。完整剧情/活动/全部平台goal不变，无提交/部署/原档修改。

Native两份独立v57副本经Route14 Twins正常菜单选择己方Seaking；受控burned Alakazam/SYNCHRONIZE分别SkillSwap/RolePlay取得WATER_VEIL。交换789/模仿690单callback观测，movie192/129；两条success和cure各65typed回调。HP177/47保持、actor PP10→9、partner PP40未提前使用；status-only party写回后旧BRN保留至治愈caption等待完成再清除。六张success/cure/icon PNG实际查看。binary 4d053c751964ce8c32d7f5ad640fd4ba023e9fd05a86f71501472d41b8712e8c，原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变。受控种类/能力/状态/速度不是自然取得；角色背面图种类已于后续SkillSwap阶段对照原PNG核实（party-art-check.json）；技能粒子/轮廓/调色任务未完整复刻。
