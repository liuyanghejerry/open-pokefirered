# 双打 FaintClearSetData 清理回归

2026-10-12，证据 `assets/recreation-double-faint-clear/`。本轮验证完成，结果如下。

原 `Cmd_cleareffectsonfaint` 清除 status1 并写回队伍，`FaintClearSetData` 重置 statStages、status2/status3、整个 DisableStruct、逐项 ProtectStruct flags、firstTurn=2、last move/landed/type/printed/attacker 与 Choice lock、resource flags，并恢复当前战斗species的原属性。它不整体清空 ProtectStruct，所以 physicalDmg/specialDmg 与来源保留；也不复原 Transform 后的战斗species、能力、招式或能力值。

新增 clear_fainted_battler，在 live FaintClear 与尚未登记的 atomic faint_pass 复用：清除已表示的混乱/束缚/迷恋、充电/多回合/再充能、Encore/Disable/Taunt/Torment、Imprison/Snatch/Magic Coat、Substitute/Protect/Endure/Helping Hand、Focus Energy/Sports/Ingrain/LeechSeed/Perish/Nightmare/Curse/Grudge/DestinyBond、Stockpile/LockOn/Toxic/Truant/Foresight/Yawn/FlashFire/Choice 等字段及主要异常/能力等级/最近招式，恢复当前species types。只解除倒下者建立的trap/wrap/attract链；其他拥有者的标记、其他角色的LeechSeed目标位置和最近命中记录保持。

Transform 的 status2标志清除，但 pre_transform/party_moves 是持久化元数据，必须保留。persistent_moves/restore_party_moves同时检查 pre_transform，防止 Transform清标志后将临时复制招式及同名招式的临时PP写回真实队伍。

3新增tests：四位置全状态清理与damage buckets保留、按拥有者释放跨位置关系而保留无关标记、Transform同名临时1PP不写回原35PP。初测试使用不存在的BadPoison枚举导致编译失败，后两个fixture错误（把有符号阶段0中性当作原字节6、把手工改招式fixture当作真实party）导致1通过2失败；修fixture后3通过0失败0.18s。生产StatStages::default逻辑始终正确。

仍缺原本尚未表示的独立 lastTakenMove/lastTakenMoveFrom 镜面招式表与选择游标、friendship变化、SubstituteToMon前置过渡、特殊形态坐标；完整技能/药品/残余控制器、多目标/多段/Explosion、NoAnimations/monbg与原CPU/framebuffer差分也未验收。不能据本轮推断完整复刻已完成。无提交/部署/原档修改。

第一轮全量2586通过/1失败/11忽略191.53s：旧Perish测试期待已倒下者在完整residual后仍保留倒计时1，与本轮原FaintClearSetData清DisableStruct冲突。保留“不再倒数/不打印PERISH”断言，增加独立ent_perish检查跳过时仍为1，再检查residual后的濒死清理为0。首次改测试误传dex参数导致编译失败，随后按现有ent_perish(side,slot)签名修正；失败日志分别保留first-full-old-perish-assertion和perish-test-call-compile。生产逻辑未为旧断言退回。

完整监督340957 exit0：2587通过/0失败/11忽略，201.88s（监督208.03s），9源码hash一致；Linux build10.85s/Web wasm check4.12s exit0。Native私有v57经Route14 Twins交互/菜单，受控WaterGun/Growl/速度，614回调、pause64、敌方下沉与图片/健康框隐藏、moveend后经验提示、partner PP40保持、逐回调LCG核对；slide/hidden/experience三PNG实际查看。binary SHA256 f07185aeff6b2d22c22639661141598da6643d236bad826910890aa0a4b27588，原档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native退出。非法受控Charizard招式fixture不代表自然通关。
