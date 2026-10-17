# SUMMARY 蛋来源说明与创建元数据（2026-10-14）

蛋的 memo 原先始终显示 DAY-CARE。现在按原版本、位置、fateful 标记和原训练家身份选择 DayCare、Trade、TravelingMan、NicePlace 或 Spa 五种原文案。场外 SUMMARY 使用当前玩家名字和 ID；双打强制換人 SUMMARY 保存开战时玩家 ID，避免只传名字而误判身份。

原 owner 判定只比较 ID 低16位与名字，不比较 trainer gender。OT 名字 getter 固定读取七字节后补 EOS，StringCompareWithoutExtCtrlCodes 跳过扩展控制码。data 提供该原始字节比较，界面将当前英文命名流程支持的字符编码到七字节字段；尚未实现任意外部原始 OT 名称的存档导入。颜色/JPN 控制码等原始比较由独立 C 参考覆盖，不据此声称生产 JSON 已保存原始控制字节。

完整原 memo/owner/字符串函数用受控 getter 与文本叶桩编译运行，4368 行参考包含 player/enemy、bad/fateful、地点/版本、多玩家槽和13种名字/ID案例。Rust 逐行比较 owner_equal 与最终文本选择；三个 trade 表项共用原文本，比较其 canonical index。host-C 不证明 ARM、网络、解密/校验或 GPU 时序。敌方/remote 分支由数据层参考覆盖；实时联机仍按用户要求暂缓。

Mon 新增 serde 默认字段 met_game、可选 met_location、显式 is_bad_egg。旧 native JSON 版本默认 FireRed4，缺失原始位置保留 None，已有 SPECIAL EGG/FATEFUL ENCOUNTER 可识别标签作为来源兼容路径；不猜测缺失 OT 的所有权，也不从 JSON 自动推断 GBA checksum。已有 modern_fateful_encounter 优先产生 nice-place memo，bad 标记覆盖为 day-care 的原 memo 规则已验证。

原 CreateBoxMon 在创建时写玩家 OT、当前地图、版本；脚本 CreateEgg(TRUE) 再把位置改为0xFD。run_giveegg 现保存0xFD。此前 DAY-CARE 待领蛋由纯 data 创建，交付时未填 OT；现领取时 stamp 当前玩家及地点，并保留 met_level0。一般 stamp 同时保存原 region section ID；孵化后的原始位置跟随可读地点更新，避免保留 SPECIAL EGG 原始位置。现有 Game 层领取/赠蛋/孵化回归增加这些字段及来源断言。

15项Summary专项、五种原文案截图、data 元数据兼容/roundtrip 与原函数参考均已验证；最终全量及原生结果以 assets/recreation-summary-egg-origin/acceptance.json 为准。原生用私有Route12副本第五成员 egg 夹具的0xFD/同玩家OT，验证实际 traveling-man 文案、成员切换/静音/返回/战斗完成及保存；夹具本身不冒充真实赠蛋故事交付。原始用户存档保持不变。初次编辑脚本匹配结构体字段分隔符错误导致元数据未写入、data 编译缺字段；失败日志保留，修正后才进行最终检查。

五种 memo 选择已接入当前玩家界面。任意外部名称编码、真实联机、Bad Egg 校验与完整行为、画像动作及 ARM/DMA 时序仍待完善，完整复刻尚未完成。

最终检查：data509 passed/0 failed/0 ignored；app2749 passed/0 failed/11 ignored（监督 218.58s），Linux/Web/Route12 driver exit0，初末当前源码与二进制hash一致。双打SPECIAL EGG同owner traveling-man文案已目视，完成战斗/字段保存/原save不变。另三场外private变体实际打开SUMMARY，traveling/nice-place/trade全目视通过、30帧稳定、metadata保存通过，field driver exit0；game被Game.close主动SIGTERM后均-15/reaped。两次field布局导航失败保留，不计pass。

新增明确缺口：field蛋进入SUMMARY仍记录HORSEA normal cry。其声音路径尚需另行修正；本次原生结果只证明来源说明与元数据接入。
