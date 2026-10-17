# 双打后效原措辞、描述对象与断行

2026-10-12，证据 `assets/recreation-double-post-captions/`。最终验证结果如下。

原battle_message.c及DoRecoil/AbsorbUpdateHp/RoughSkinActivates/CuteCharmActivates：recoil是actor is hit\nwith recoil!；Absorb用defender had its\nenergy drained!；LIQUID_OOZE用无名字的It sucked up the\nLIQUID OOZE!；RoughSkin defender/ability\nhurt actor!；Cute Charm defender/ability\ninfatuated actor!。这些原串无\p，print之后wait64。原gLeechSeedStringIds[4]也同一LIQUID_OOZE字符串。

对应helpers修正原语义/两行格式，名称读实际side/slot及prefixed original party identity，RoughSkin/Cute不依赖过期的prepared name参数；普通吸血描述被吸取者，Dream Eater仍不受Ooze影响。Leech Seed残余Ooze仅文案共用原串，残余控制器未宣称完成。没有改HP/RNG/前后effect顺序或增人工确认。旧针对英文substring的顺序断言改原词及newline，保留过量伤害、Grudge/Destiny Bond、Bell排序等逻辑检查。

2新tests：四actor位置×5路径TakeDown/DoubleEdge/Absorb/Ooze/DreamEater，原两行/actor-defender subject/Transform party identity、HP75/74/90/70/90与RNG不变；RoughSkin/cute实际角色名忽略故意过期参数，原两行及生效状态。focused canonical1通过0失败0.94s，contact1通过0失败0.10s，live26通过0失败0.98s。新增未用Leech Seed receiver_name随后移除，未残留新warning。

仍缺其他原字符串及控制符、不能行动/预防/残余控制器、多目标/多段/Explosion、Substitute建立、特殊形态/friendship/镜面表/NoAnimations/完整monbg/原CPU framebuffer。完整剧情/活动/全部平台goal继续，无提交/部署/原档修改。

完整监督1704040 exit0：2601通过/0失败/11忽略200.45s（监督200.61s），9源码hash一致；Linux build7.47s/Web wasm check11.34s exit0。

Native两个独立v57副本经原Route14 Twins交互/原目标环选择己方partner，受控Scratch/attack20/速度/性别、burned lead及Clefairy CUTE_CHARM/Carvanha ROUGH_SKIN；NPC能力/RNG未改。Cute首次自然roll在idle offset3（0/1/2未触发），484callbacks/100movie observations，原两行完整、65typed等待、HP177与旧BRN/partner PP40保持。Rough offset0，373callbacks，native HPbar/datahp先177→166，然后原两行65typed等待，旧BRN/partner PP40保持。两场caption无\p/scroll，不需确认且只VB，raw LCG逐step核对。六PNG实际目视。binary 786cba8f790e4d59545a7b86c13a89e19086dc2d731f972cbbe74592ccf20510，原checkpoint 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，两native退出。受控team/stat/gender fixture非自然取得或CPU/framebuffer证明。

首rough验证器仅匹配SynchronizeAttacker，但其提交后caption resume实际PostHpReturn，漏观测而未验收。改验证器匹配真实phase后重跑通过，生产未改；first-rough-verifier-resume保留失败协议/PNG。
