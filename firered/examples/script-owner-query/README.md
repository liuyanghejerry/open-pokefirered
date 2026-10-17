# 原训练师与物种查询

以本地 pret 参考 `src/field_specials.c:2494` 的 PlayerPartyContainsSpeciesWithPlayerID 为依据，匹配 SPECIES_OR_EGG 及完整 OT ID。引擎、草稿预览、共享服务名单和 AI 参数契约已接通。

Rust 场景测试以六种队伍状态检查真/假结果，普通 special 调用保留 VAR_RESULT=73；服务实现一致性测试通过。7项Python脚本服务测试通过。既有证书浏览器流程增加 SPECIES_EGG 查询，真实WASM执行后返回0，保持草稿不变，0正式保存/页面异常。浏览器仅覆盖无蛋分支，其余状态由引擎测试覆盖。

未调用模型，未修改原生赠蛋脚本、游戏内容或用户存档。赠蛋任务转换还需兼容旧存档标记与新的亲密度/蛋状态流程。
