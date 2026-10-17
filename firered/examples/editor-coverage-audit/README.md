# 编辑器覆盖审计快照

本轮读取当前内容表、完整性检查器及既有验收产物。整个游戏可编辑/新增并连接AI仍未证明完成。

## 当前确定的缺口

- 静态检查覆盖460张地图、1916个可执行脚本、742名训练师、221组再战、124组遭遇。当前已保存自制素材集为0；浏览器草稿与隔离测试素材不计入正式源内容。
- 34个脚本没有转换为通用可执行内容。现在每项都生成script_unconverted警告，可搜索、导出并定位，保留跳过统计。未转换不等于原游戏一定无法玩：部分路径可能有原生专用处理；但不能据此宣称可自由编辑该脚本。
- 19个动态出入口、36处动态文本仍无法靠静态检查覆盖。
- 119条未解析原生脚本引用、73条事件绑定不可执行脚本、19条原生外观引用、9条事件越界需要分别核对。44条动态外观提示需要运行态验证，不应批量静默删除。
- Codex方案生成与多类内容操作已有真实任务证据。网页ImageGen仍未配置服务端凭据，接入方式问题待用户回复；外部生成后导入不是网页API连接完成。

完整性结果为0错误、298警告；相较264增加的34条是原本只计数跳过的脚本暴露为可定位问题，不是本轮新产生的内容缺陷。

## 本轮确认的近期闭环

- 地图回调换图：场景回归、浏览器与隔离落盘/重载（../map-callback-warp）。
- 初始化战斗：队伍/背包前置，真实胜败场景测试及胜利浏览器，通用浏览器回归（../map-callback-battle）；该组合尚无本轮隔离保存构建的战斗章节验收。
- AI元瓦片/预制件拼装：真实模型原提案、浏览器应用/撤销/刷新、隔离地图运行碰撞/绕行/重载（../ai-asset-compose/runtime-walk）。
- 历史章节飞行与训练师卡位置报告为passed且源资源不变；历史证据不自动等价于当前全部改动完成回归。

## 未转换脚本（当前表）

| 标识 | 首个转换阻塞项 |
|---|---|
| CableClub_EventScript_MysteryGiftMan | 脚本尚未转换为可执行内容：command trywondercardscript；未展开内部引用，请先核查支持情况再用于剧情 |
| Common_EventScript_DirectCornerAttendant | 脚本尚未转换为可执行内容：special DoesPartyHaveEnigmaBerry；未展开内部引用，请先核查支持情况再用于剧情 |
| Common_EventScript_UnionRoomAttendant | 脚本尚未转换为可执行内容：special DoesPartyHaveEnigmaBerry；未展开内部引用，请先核查支持情况再用于剧情 |
| SevenIsland_House_Room1_EventScript_OldWoman | 脚本尚未转换为可执行内容：special ChooseHalfPartyForBattle；未展开内部引用，请先核查支持情况再用于剧情 |
| BattleColosseum_4P_EventScript_PlayerSpot0 | 脚本尚未转换为可执行内容：special ChooseHalfPartyForBattle；未展开内部引用，请先核查支持情况再用于剧情 |
| BattleColosseum_4P_EventScript_PlayerSpot1 | 脚本尚未转换为可执行内容：special ChooseHalfPartyForBattle；未展开内部引用，请先核查支持情况再用于剧情 |
| BattleColosseum_4P_EventScript_PlayerSpot2 | 脚本尚未转换为可执行内容：special ChooseHalfPartyForBattle；未展开内部引用，请先核查支持情况再用于剧情 |
| BattleColosseum_4P_EventScript_PlayerSpot3 | 脚本尚未转换为可执行内容：special ChooseHalfPartyForBattle；未展开内部引用，请先核查支持情况再用于剧情 |
| FuchsiaCity_SafariZone_Entrance_EventScript_EntryTriggerLeft | 脚本尚未转换为可执行内容：special IsThereRoomInAnyBoxForMorePokemon；未展开内部引用，请先核查支持情况再用于剧情 |
| FuchsiaCity_SafariZone_Entrance_EventScript_EntryTriggerMid | 脚本尚未转换为可执行内容：special IsThereRoomInAnyBoxForMorePokemon；未展开内部引用，请先核查支持情况再用于剧情 |
| FuchsiaCity_SafariZone_Entrance_EventScript_EntryTriggerRight | 脚本尚未转换为可执行内容：special IsThereRoomInAnyBoxForMorePokemon；未展开内部引用，请先核查支持情况再用于剧情 |
| NavelRock_Summit_EventScript_HoOh | 脚本尚未转换为可执行内容：special LoopWingFlapSound；未展开内部引用，请先核查支持情况再用于剧情 |
| PokemonTower_6F_EventScript_MarowakGhost | 脚本尚未转换为可执行内容：special StartMarowakBattle；未展开内部引用，请先核查支持情况再用于剧情 |
| TradeCenter_EventScript_Chair0 | 脚本尚未转换为可执行内容：special EnterTradeSeat；未展开内部引用，请先核查支持情况再用于剧情 |
| TradeCenter_EventScript_Chair1 | 脚本尚未转换为可执行内容：special EnterTradeSeat；未展开内部引用，请先核查支持情况再用于剧情 |
| TrainerTower_Lobby_EventScript_ShowRecords | 脚本尚未转换为可执行内容：special ShowBattleRecords；未展开内部引用，请先核查支持情况再用于剧情 |
| TwoIsland_JoyfulGameCorner_EventScript_ShowDodrioBerryPickingRecords | 脚本尚未转换为可执行内容：special ShowDodrioBerryPickingRecords；未展开内部引用，请先核查支持情况再用于剧情 |
| TwoIsland_JoyfulGameCorner_EventScript_ShowPokemonJumpRecords | 脚本尚未转换为可执行内容：special ShowPokemonJumpRecords；未展开内部引用，请先核查支持情况再用于剧情 |
| CableClub_OnResume | 脚本尚未转换为可执行内容：special InitUnionRoom；未展开内部引用，请先核查支持情况再用于剧情 |
| CableClub_OnTransition | 脚本尚未转换为可执行内容：special ValidateSavedWonderCard；未展开内部引用，请先核查支持情况再用于剧情 |
| FourIsland_IcefallCave_1F_OnFrame | 脚本尚未转换为可执行内容：command warphole；未展开内部引用，请先核查支持情况再用于剧情 |
| FourIsland_IcefallCave_1F_OnLoad | 脚本尚未转换为可执行内容：special SetIcefallCaveCrackedIceMetatiles；未展开内部引用，请先核查支持情况再用于剧情 |
| FourIsland_IcefallCave_1F_OnResume | 脚本尚未转换为可执行内容：command setstepcallback；未展开内部引用，请先核查支持情况再用于剧情 |
| FourIsland_LoreleisHouse_OnTransition | 脚本尚未转换为可执行内容：special UpdateLoreleiDollCollection；未展开内部引用，请先核查支持情况再用于剧情 |
| IndigoPlateau_Exterior_OnFrame | 脚本尚未转换为可执行内容：special DoCredits；未展开内部引用，请先核查支持情况再用于剧情 |
| SaffronCity_PokemonTrainerFanClub_OnTransition | 脚本尚未转换为可执行内容：special Script_TryLoseFansFromPlayTime；未展开内部引用，请先核查支持情况再用于剧情 |
| SeafoamIslands_B4F_OnFrame | 脚本尚未转换为可执行内容：special SeafoamIslandsB4F_CurrentDumpsPlayerOnLand；未展开内部引用，请先核查支持情况再用于剧情 |
| SeafoamIslands_B4F_OnWarp | 脚本尚未转换为可执行内容：special ForcePlayerToStartSurfing；未展开内部引用，请先核查支持情况再用于剧情 |
| SevenIsland_House_Room1_OnFrame | 脚本尚未转换为可执行内容：special LoadPlayerParty；未展开内部引用，请先核查支持情况再用于剧情 |
| SevenIsland_House_Room1_OnTransition | 脚本尚未转换为可执行内容：special ValidateEReaderTrainer；未展开内部引用，请先核查支持情况再用于剧情 |
| SevenIsland_House_Room2_OnFrame | 脚本尚未转换为可执行内容：special BufferEReaderTrainerGreeting；未展开内部引用，请先核查支持情况再用于剧情 |
| SevenIsland_House_Room2_OnTransition | 脚本尚未转换为可执行内容：special SetEReaderTrainerGfxId；未展开内部引用，请先核查支持情况再用于剧情 |
| TrainerTower_Lobby_OnResume | 脚本尚未转换为可执行内容：command setobjectxy；未展开内部引用，请先核查支持情况再用于剧情 |
| UnionRoom_OnResume | 脚本尚未转换为可执行内容：special RunUnionRoom；未展开内部引用，请先核查支持情况再用于剧情 |

下一步优先核对可在单机运行中复现的缺口：Safari容量判断/入口，岩洞落洞/冰面回调，原生剧情战斗。联网、神秘礼物、e-Reader相关脚本单列，不用局部测试冒充全覆盖。

验证：13项完整性测试通过；浏览器真实项目检查、script_unconverted筛选、指定冰瀑洞窟脚本阻塞说明、完整报告导出、草稿过期保护与撤销通过。报告中的34条警告与跳过脚本计数一致，无源保存。首次筛选失败发现UI未搜索问题代码，已将code纳入搜索后复验通过。
