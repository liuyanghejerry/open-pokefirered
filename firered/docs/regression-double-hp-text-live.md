# 双打 HP 数字模式的实时伤害与回复

原 `CompleteOnHealthbarDone` 每次调用 `MoveBattleBar`；结果不是 -1 时，把该返回 HP 值交给 `UpdateHpTextInHealthbox(... HP_CURRENT)`。终端回调才确认控制器结束，实际 `datahpupdate` 在之后执行。数字模式与图形模式共用同一个 HP 控制器，不能把显示数字直接绑定到尚未写回的模型 HP，也不能为了显示数字提前修改 HP。

本次补充实际 `DoubleBattle::update_ui` 到 `DoubleBattle::draw` 的联动验收。原 native HP bar 的 `shown` 接入数字渲染已正确工作，无需修改生产逻辑；新增两个回归测试把此路径锁定。

伤害测试由真实入场、START 切换开始，以第一只对我方搭档使用 SEISMIC_TOSS，第二只选择 SPLASH。最大 HP 47 和 180 两个控制器场景均造成 30 点伤害。到达 Healthbar 阶段后，每次实际更新对照原 C 回调的 current、shown 和 filled pixels，并逐像素比较当前数字区域与原回调返回值对应的数字区域。整个滚动及 -1 终端期间模型仍为旧 HP；下一次 DataHp 才写成目标值。

回复测试由真实入场、START 开始，第一只持 SHELL_BELL 使用 SEISMIC_TOSS，敌方有足够 HP 承受 30 点伤害。最大 HP 47、初始 HP 20 和最大 HP 180、初始 HP 100 两个场景应回复 3。实际走伤害、moveend、物品动画与提示，到达 PostHpBar 后逐回调和逐像素比较数字；终端仍旧模型，下一次 PostHpData 写回。对照涵盖低 HP 的 Q8 取整与较大 HP 的整数滚动。

原 `CalcNewBarValue` / `CalcBarFilledPixels` 两个完整 C 函数产生四组共 72 行，全部在实际更新路径中核对。数字像素比较暂时把已验证的 `shown` 作为静态模型输入、隔离 live_strike，仅比较数字 tile 区域，然后立即恢复原模型和控制器；这种方法能发现渲染误读旧模型 HP，不把它当成实际游戏写回。原字形资产在前阶段已对原 C 字体解码和源 PNG 验证，未新增或修改字形。

六张实际引擎合成画面已目视核验：伤害显示 165/180 中途、150/180 终端、150/180 写回后；回复显示 101/180 中途、103/180 终端、103/180 写回后。图形显示与模型前后值由测试断言共同确认，仅靠两张相同的终端/写回图片不能证明写回顺序。

没有访问或修改存档，没有原生窗口或原 ROM 截图；构造的 PORYGON / 47、180 HP 组合是控制器边界场景，不能冒充合法存档通关。完整回归、Linux/Web 检查、原 C 哈希和增量测试 diff 由 `assets/recreation-double-hp-text-live/acceptance.json` 记录。

数字模式的原生双打场景、0HP/濒死/换人和其他回复道具仍需继续验收。普通命中反馈、完整 moveend/道具/记录、双打延迟攻击，以及完整剧情、活动和各平台验收仍未完成，完整复刻目标继续活动。
