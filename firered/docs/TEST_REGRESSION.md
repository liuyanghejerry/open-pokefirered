# 火红回归测试

在 `firered/` 运行下列命令。输出目录使用仓库根目录下的 `tmp/`。实玩和原版比对使用存档副本，静音运行。内容与实玩驱动需要新的输出目录。[调试协议](DEBUG_PROTOCOL.md) · [关都与七岛用例](playthrough-cases/README.md)

```bash
mkdir -p ../tmp
export SDL_AUDIODRIVER=dummy
export TMPDIR="$(cd ../tmp && pwd)"
work=$(mktemp -d "$TMPDIR/firered-regression.XXXXXXXX")
cargo build --locked --release -p firered-app --features debug-server
python3 -B tools/check_architecture.py
python3 -B scripts/bdd.py
python3 -B scripts/pokecenter_regression.py --list
python3 -B scripts/pokecenter_regression.py --artifacts "$work/pokecenter"
python3 -B scripts/pokemart_regression.py --list
python3 -B scripts/pokemart_regression.py --artifacts "$work/pokemart"
python3 -B scripts/item_use_regression.py --list
python3 -B scripts/item_use_regression.py --artifacts "$work/item_use"
python3 -B scripts/scenarios.py --list
python3 -B scripts/scenarios.py --artifacts "$work/scenarios"
python3 -B scripts/content_regression.py --list
python3 -B scripts/content_regression.py --output "$work/content"
python3 -B scripts/playthrough_parallel.py --jobs 8 --plan scripts/playthrough-plan.json --output "$work/playthrough"
```

| 验证内容 | 入口与判定 |
| --- | --- |
| 游戏与数据 | `RUST_MIN_STACK=33554432 cargo test --locked --release -p firered-app --lib --features debug-server,studio-preview` 及 `cargo test --locked --release -p firered-data --lib --features studio-preview`。忽略项和失败项单独计数。 |
| 三层实玩回归（场景 / BDD / 里程碑） | 1. **场景套件**（`scripts/scenarios.py` + `scripts/sidequests.py` + `scripts/save_builder.py`）：`s01`–`s11` 覆盖背包、队伍、野生逃跑/击败/捕捉、全灭回点、START 存档冷重启、菜单与强制换人；`s12`–`s15` 覆盖关都与七岛可选支线（化石复活与格斗道场、自行车/三钓竿/5 位大木助手与急冻鸟望远镜、玉虹伊布/关都+全国奖状/代币盒/16 号路卡比兽剩饭与 HM02/模仿少女与超能力大叔、忘光老爹/姓名占卜师/二之岛回忆招式/岐波海角究极招式）；`s16`–`s20` 覆盖二周目（华蓝洞窟超梦与发电厂闪电鸟、三圣兽游走映射与跨战残血捕捉、阿斯卡纳之钥 7 巨石重置/解锁与未知图腾、神秘礼物问卷与诞生之岛代欧奇希斯/肚脐岩凤王洛奇亚、科拿不在场门禁与四天王+冠军二周目 Lv63–75 重战及二次殿堂 CONTINUE）；`s21`–`s23` 串接宝可梦中心、友好商店与全类别道具使用效果专项矩阵。<br>2. **中心、商店与道具效果专项套件**（`scripts/pokecenter_regression.py` `pc01`–`pc10`、`scripts/pokemart_regression.py` `pm01`–`pm10`、`scripts/item_use_regression.py` `iu01`–`iu12`）：专门核查宝可梦中心多情形回复、友好商店多情形购买，以及全部 375 种道具按分类的真实按键使用效果（HP 药水/饮料/树果汁/树果/苦味药草降亲密度、五类异常药/树果/熔岩曲奇/万能粉/可复用蓝色玻璃哨、复活碎片/活力块/复活草/圣灰全队复活、PP 回复与 PP 提升/极限提升、六种营养饮料单项 100 与总和 510 努力值上限及安抚之铃/豪华球加成、神奇糖果与全部六种进化石强制进化、TM 消耗与 HM 保留及禁忘秘传技、除虫喷雾叠加拦截/黑白玻璃哨/离洞绳、自行车/钓竿/探宝器/宝可梦之笛/硬币盒/树果粉瓶/地图/名人录/教学电视及 SELECT 注册快捷键、战斗 X 强化/要害攻击/能力防守/皮皮玩偶/向尾喵的尾巴、大师球/豪华球与训练家挡球、携带物赋予/交换/取回/信件限制及树果与吃剩的东西战中自动触发）。<br>3. **BDD 验收**（`scripts/bdd.py` + `scripts/features/*.feature`）：支持中英文 Gherkin 规范（含 `pokecenter.zh.feature`、`pokemart.zh.feature`、`item_use.zh.feature`），秒级验证存档构造、中心回复、商店购买、道具使用效果、菜单、战斗、全灭与二周目门禁。<br>4. **全主线+二周目里程碑**（`scripts/playthrough_frlg.py` / `scripts/playthrough_parallel.py`）：`m01_boot` 至 `m51_league_rematch`（含红蓝宝石、三鸟超梦、七岛支线、训练家之塔四模式与联盟二周目重战），支持 `--list`、`--from`/`--until` 与 `--write-set` 检查点续采。 |
| 内容与实玩 | 内容驱动经 TCP 提交手柄输入，核对画面和游戏状态。用 `--only` 可复跑一个场景，`--calibrate` 故意改变预期以检验断言。连续路线用 `playthrough_frlg.py`，分段重放从检查点清单选择起点。 |
| 场地与战斗画面 | `python3 -B scripts/visual_oracle.py --rom "../assets/Pokemon - Fire Red.GBA" --scenes bedroom,map_banner --output "$work/visual"` 用 mGBA 和原版 ROM 对照 240×160 画面。需要已安装的无头驱动及游戏引用的零售 ROM。对滑动、淡变或音效等待另记录逐帧输入、任务和 VBlank，稳定帧只检验当帧。 |
| 场地动效逐帧 | `scripts/map_name_popup_compare.py` 检查地名牌的位置、窗口和中断，`--raster` 记录原版任务请求时的扫描线、原版混音与读键的扫描线、寄存器实际写入及第 0 条可见扫描线的值。工具独立重放滚动请求，并比对每帧首条扫描线。`scripts/shop_transition_compare.py` 检查五家商店的买卖切页，`--quantity-boundary` 单独检查常青市伤药数量提示的按键时序。两个脚本都接受 `--rom`、`--states` 和 `--output`。 |
| NPC 交换 | `python3 -B scripts/npc_trade_compare.py --rom "../assets/Pokemon - Fire Red.GBA" --output "$work/trades"` 从九位交换员的对话和选宠菜单进入演出，默认对照滑入至淡出的全部画面、阶段、声音启动、确认与队伍写入，并核对返回场地主回调的帧号。`--rom-only` 保存原版录像，`--reference-run` 复用录像，`--confirm-wait 17` 延迟确认。缩短 `--frames` 仅采样开头，完整验收要求覆盖淡出。 |
| 战斗音效声像 | 用 `cargo test --locked --release -p firered-app --lib --features audio-mixer,debug-server panpot_repositions_both_se_players_without_restarting_voices` 检查混音器。已安装 Playwright 和 Chromium 时，运行 `node tools/test_web_audio_browser.cjs` 检查网页的两路音效声像和播放连续性。 |
| 战斗招式逐帧 | `python3 -B scripts/move_anim_sweep.py --rom "../assets/Pokemon - Fire Red.GBA" --moves CUT,FURY_CUTTER --align 0 --output "$work/cuts"` 从发动到结束比较整屏。加 `--compare-gates` 并换一个输出目录，可独立核对每帧视觉和声音任务数。`--moves all` 遍历 354 招。`--starting-hp`、`--second-move`、`--starting-status` 和 `--friendship` 可复现不同的生效条件。用 `--moves RETURN,FRUSTRATION --friendship 60` 可复测亲密度 60 的分支。亲密度在选招菜单再次校验。`--setup-move STOCKPILE --setup-wait 3 --starting-hp 15 --moves SPIT_UP,SWALLOW` 测试蓄力后一回合。用 `--held-item POTION --moves TRICK` 核对交换伤药，用 `--held-item ORAN_BERRY --starting-hp 9 --setup-move SPORE --setup-wait 3 --moves RECYCLE` 核对吃掉并找回树果。工具在选招菜单核对道具，再对照准备回合的 PP、HP、状态、蓄力次数及对手出招，并在动画首帧读取双方的持有物。[已测条件和招式](audits/2026-11-22/field-and-move-effects.json) |
| 后备成员、性别和反击 | 在上述逐帧工具使用 `--reserve-move TACKLE --moves BATON_PASS,ASSIST` 加入健康后备成员，用 `--female-starter --moves ATTRACT` 核对雌性小火龙与雄性杰尼龟。使用 `--setup-move TACKLE --setup-wait 11 --menu-wait 3 --moves COUNTER` 可在两端受到相同的 5 HP 撞击后发动反击。工具分别在选招时检查队伍条件，在反击发动时检查上一次来招和双方 HP。用 `--compare-gates` 可另录任务数。[条件与当前结果](audits/2026-11-22/conditional-moves-and-popup.json) |
| 数据与覆盖 | `scripts/verify_script_coverage.py`、`verify_trainers_data.py`、`verify_pokemon_data.py`、`verify_field_moves_table.py` 从数据和固定的原作源码交叉核对。 |
| 常规组合 | `bash scripts/battery.sh --quick --out "$work/battery"` 运行快速组合。去掉 `--quick` 运行常规组合，`--only` 选择阶段。原版画面阶段需要对应的 ROM、参考存档或已采样帧。 |

主线分段的依赖和地图操作见[游玩计划](../scripts/playthrough-plan.json)。逐用例结果见[执行报告](playthrough-cases/audit-2026-11-21.md)，尚需验证的行为见[复刻回归待办](RECREATION_TEST_TODO.md)。
