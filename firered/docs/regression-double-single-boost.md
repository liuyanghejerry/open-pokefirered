# 双打单项能力提升的提交顺序

2026-10-12，证据 assets/recreation-double-single-boost/。原BattleScript_EffectStatUp在attackstring/ppreduce之后statbuffchange，然后attackanimation/waitanimation、setgraphicalstatchangevalues、GeneralStats、两行能力提示wait64。与多项提升先movie再逐项提交不同，本轮通过StatBoostAction.precommit区分，只在Text控制器完成后提交一次，movie/General/提示期间保持新值，结束不再重复提交。

适用当前原target_user的正向单项效果解析（EFFECT_<STAT>[_2]_UP）与DefenseCurl。+1原arg15+statid-1，+2原arg39+statid-1，即便旧值5只剩一级空间也按原statChanger +2显示sharply及alpha13/hold30色带。cap6普通单项按原pause32→won't go higher提示64，跳过move和General。DefenseCurl原先setdefensecurlbit，不论cap都保留标志，cap时直接提示、没有普通StatUp的32pause；正常先变Defense再movie。源两段script逐字摘录/hash保留，没有用多项的cap消息/提交顺序替换它。

已有MultiBoost仍先move/General后逐项Apply/Caption，新增单项走GeneralController→Caption，最后ImmunityScan返回原队列。替身复用既有原任务出本体、招式movie、恢复替身、General窗口；HP和伙伴行动保持，PP只扣一次。非live逻辑API仍采用原有即时接口，不用于用户运行时验收。

专项1test通过0失败8.59s：Harden/Withdraw/Howl/Meditate/SwordsDance/Agility/Amnesia/Barrier/IronDefense/TailGlow/DoubleTeam/DefenseCurl，共12moves×4battler IDs×初始-6/0/5/6=192组合。验证Text前旧值、后续新值、sharp mask参数、cap跳过动画、typed wait65、普通pause32与Curl特殊0、Curl bit、PP/全部HP冻结。既有多项与替身2tests通过0失败2.16s，原多项提交顺序未改。

Minimize有独立setminimize标志/动画，目前仍在旧路径；单项降低还需要原命中、保护/替身/Mist/能力阻止、目标身份等控制器逻辑，不在此误套self boost。其他状态招式、完整moveend/items、跨General任务所有权、原ARM/GPU/硬件RGB555精度、自然剧情活动/所有平台均仍待验证。完整回归和存档副本实机结果见下方最终验收。无提交/合并/发布/原档修改，完整复刻goal未完成。


最终验收：完整监督1687063/子1687064 exit0，2639通过/0失败/11忽略232.53s（监督232.81s），22源码/素材/fixture/提取工具hash当前一致。Linux build20.63s/Web wasm check4.31s通过，无额外源码修改或扩大测试循环。

独立v57正常Twins菜单，SwordsDance movie66观察、GeneralSharp86callbacks/84个drawn mask观察，原arg39→Attack红色、alpha峰13、hold30，原actorAttack严格Text时0、movie开始前2，之后General和提示保持2，无二次Apply。typed caption65callbacks（wait64加交接）；HP177/47、actorPP9/partnerPP40保持。原checkpoint SHA2569561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变；native driver1699682正常结束，binary 87a2dc50799b24d38647c06206f243d4f0320b5fcd27ba337b1b8915fee237bc。

14个mask采样帧，每帧26880field pixels（2147mask pixels），从原Charizard/Oddish透明PNG、back coordinates、原stat_tilemap_1/stat.png/stat2.pal和既有mGBA32位展开后混色域独立复算，mask内外/伙伴遮挡均零差异。实际查看alpha13两图与两行ATTACK/sharply rose提示三图。461个单帧协议步进验证LCG/rng_calls，每阶段只一次VBlank draw，提示和数据操作不额外消费Random。没有证明原ARM绝对帧、GBA硬件RGB555域或所有图形路径。

acceptance/source.diff、原script摘录/hash、专项与完整/build日志、存档副本native协议PNG、pixel/RNG复算均保留。接下来推进单项降低与Minimize特殊路径、其它状态controller和完整moveend/items，继续全剧情/活动/平台验收；完整复刻goal仍未完成。无提交、合并、发布或原档修改。
