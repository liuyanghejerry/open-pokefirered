# 测试回归体系(M356)——对照 open-pokered 的测试手段

> 参考 `~/develop/open-pokered` 的三条测试路线(TCP debug server 内容回归 /
> 原版视觉 oracle / 攻略驱动 playtest),把其中与本仓库架构匹配的部分落地到
> 火红重制版。本轮交付:**TCP debug server + 闭环 Python 驱动 + 内容回归
> 套件 + 主线里程碑通关基线**;视觉 oracle 未做(火红侧已有 mGBA 真机
> trace 等价比对,M351-M353,承担同职责)。

## 0. 运行

```bash
# 构建(一次)
cargo build --release --features debug-server -p firered-app

# 内容回归(5 场景,~2s,证据落盘,任一失败退出码 1)
python3 scripts/content_regression.py --list
python3 scripts/content_regression.py --output /tmp/frlg-content
python3 scripts/content_regression.py --only mart-buy-potion-and-insufficient-funds --repeat 3
python3 scripts/content_regression.py --calibrate      # 校准:错误预期必须失败,退出码 1
python3 scripts/content_regression.py --probes         # 已知缺口探针(预期失败)

# 主线里程碑通关(新游戏→御三家→对手战→Route1→常磐→包裹→图鉴,~8s)
python3 scripts/playthrough_frlg.py --output /tmp/frlg-first-clear
```

## 1. 架构:命令驱动的 TCP debug server

对齐 pokered 的 `debug-server` feature,底座同为 `dotzuki_app::debug_server`
(CoreDebugCommand + game 侧扩展,JSON-line)。关键差异:**无头模式是纯命令
驱动**——没有驱动命令就不推进任何帧,场景的 RNG 与动画时间线完全由命令序
列决定,空闲 TCP 时间不会漂移游戏状态(pokered 用实时循环 + 同步命令覆盖,
这里更保守)。

- 协议与命令处理:`crates/firered-app/src/debug_srv.rs`
- 核心命令:状态(全量 debug_state + 对话全文/商店货单等 server-only 扩展)、
  位置、背包、旗标、NPC(含 script 标签/item/trainer/视线)、地图(逐格
  walkability 字符网格 + warp 表,供 Python BFS)、warp、按键队列、同步
  `step_frames`、`save`、`set_flag`、`give_item`
- 游戏命令:`wait_until`(同步条件步进)、`skip_dialogue`(交替 A 沿,不碰
  YES/NO)、`give_pokemon`(learnset 末 4 招)、`heal_party`、`set_money`、
  `newgame`、`capture_frame`、`get_map`
- 输入语义:排队按键按 press/release 交替消耗,每个按键呈独立上升沿
  (连按不会被边沿触发菜单读成长按)

既有设施不变:`--script` 离线重放 + `--diff` trace 比对(M264)与 mGBA
真机等价验证(M351+)继续有效;debug server 是**闭环分支**能力(读状态→
决策→再输入),离线脚本给不了的。

## 2. 内容回归(oracle 固定源 + 真实输入)

对齐 pokered content_regression MVP 的方法论:

- **预期不从重制版输出反推**——每个场景挂 `scripts/oracle_fixtures/` 的
  pret/pokefirered 固定源文件(scripts.inc/text.inc),`oracle.json` 记
  SHA-256,运行时先验完整性,被篡改即拒绝运行。
- **真实输入交互**:对话翻页/商店按键全部走 A/B/down 键队列;debug 命令
  (warp/give_item/set_money)只做文档化的前置注入。
- **证据不可覆盖**:输出目录必须为空;每场景独立存 `protocol.jsonl`(全
  请求/响应)、`observations.json`(关键状态)、`play.json`(存档)、
  `report.json`(引擎 commit + oracle commit + 计时)。
- **校准**:`--calibrate` 用同一真实交互把 POTION 预期改成 2,必须以退出
  码 1 失败——测量"该类错误能否被检出",不宣称总体召回率。

| 场景 | 固定源依据 | 检查 |
|---|---|---|
| `pallet-npc-dialogue-parity` | PalletTown text.inc | FatMan 对话逐词匹配、纯对话不动背包 |
| `viridian-city-sign-parity` | ViridianCity text.inc | 城市告示牌文本、无副作用 |
| `viridian-itemball-potion-once-reload` | ViridianCity scripts.inc `finditem ITEM_POTION` | 道具球一次性:拾取→消失→图重进→存档重启均不复现 |
| `route2-itemball-ether-stack-merge-reload` | Route2 scripts.inc `finditem ITEM_ETHER` | 已有栈合并拾取(×2→×3 不开新格)、消失持久化 |
| `mart-buy-potion-and-insufficient-funds` | items.json 价格 300 | 买 POTION 扣钱入包;钱不够 "Not enough money!" 且零状态变化;B 退出 |
| `route1-clerk-sample-potion` | Route1 scripts.inc `additem ITEM_POTION` + FLAG_GOT_POTION_ON_ROUTE_1 | 样品 POTION 一次(推销词+notice)、重复给 ComeSeeUs 原文、存档重启不复得;游走 NPC 追位交互 |

实测(2026-09-10,engine 5fda11b 后工作树):首日 5 场景 × 3 轮 15/15 通过
5.5s。**M357 起为 6 场景**:探针 `route1-clerk-sample-potion` 发现的赠药
缺口按 decomp 语义修复后毕业为正式场景,6 × 3 轮 **18/18 通过 8.9s**;
校准按预期失败(退出码 1)。报告归档 `docs/regression-m356/`（首轮）与
`docs/regression-m357/`（修复后）。

> 驱动防呆:frlg.py `ensure_binary()` 双重自检——①哈希戳:scripts/
> .debug-binary-sha 记录最近一次已知良好 debug-server 构建的 sha256,被
> 无 feature 的 `cargo build --release` 覆盖即哈希失配自动重建(实测踩过:
> 覆盖后进程秒退、用例表现为 ConnectionRefused);②mtime:crate 源码新于
> 二进制自动重建,杜绝"旧二进制测新代码"。

## 3. 主线里程碑通关基线(fresh playthrough)

对齐 pokered 的 fresh m01-m10 基线角色:**独立可达性检查**——不用 warp 拼
局部场景,从标题后的新游戏一路真实输入推进:

```
m01_boot        开场演出(操作说明/皮卡丘/大木演说/RED·BLUE 命名)→卧室
m02_starter     北出口大木拦截(原文台词断言)→实验室→CHARMANDER→桌台对手战
m03_to_viridian 妈妈治疗→Route1 穿越野战带→常磐市到达
m04_parcel      常磐商店进门触发包裹场景→OAK'S PARCEL 入包
m05_dex         返程交付大木→POKéDEX + 五颗精灵球(逐项断言)
```

- 导航:Python BFS(walkability 网格来自 `get_map`,单一真源是 Rust 碰撞
  逻辑),避草加权、NPC 占位避让、拒走格子学习、段后重定位;野战用真实 A
  连打 battle_loop;白灭消费一次重试(经验保留,越打越强),最多 4 次。
- 实测:3/3 通过,每次 ~7.8s(含 1-2 次白灭重试);进度/最终报告落盘
  `first-clear-progress.json` / `first-clear-report.json`。

## 4. 本轮发现(交付失败证据,不改游戏行为)

1. **Route1 职员赠药缺失(已修复,M357)**:固定源
   `Route1_EventScript_MartClerk` 在 `FLAG_GOT_POTION_ON_ROUTE_1` 门禁下
   赠 POTION ×1;首轮探针只拿到失败证据
   (`docs/regression-m356/gap-probe-report.json`),随后按语义实现(见
   PROGRESS M357),探针毕业为正式场景。`--probes` 机制保留给未来的缺口
   探针(当前列表为空)。
2. **2 个 icons 测试在 rustc 1.95 失败(已修)**:`front_and_icon_form_dispatch`
   /`back_form_dispatch` 用 `std::ptr::eq` 断言 `include_bytes!` 切片;优化
   器复制静态常量后指针不同、内容相同。改为字节相等(`assert_eq!`),555
   测试恢复全绿——这正是"测试基线必须绿才有回归价值"的实例。

## 5. 视觉 oracle(M358)——原版 ROM 像素对照

对齐 pokered visual-oracle MVP,但**只用 mGBA 出帧,零内存读取**——没有
Lua 状态快照、没有 SaveBlock 偏移表、没有双转录校验,这正是 M351-M353
真机对比"成本过高"的根源;状态对齐改用 **mGBA savestate**(一次性把
新游戏开场驱动到位后存 state,日常即"载 state → 定帧截图")。

```bash
# 一次性:构建无头驱动(需 homebrew libmgba)
clang tools/mgba/headless.c -o /tmp/mgba-headless \
  -I$(brew --prefix)/include -L$(brew --prefix)/lib -lmgba
# 全流程:setup(首次 ~40s)+ 双场景对照 + 校准,~8s
python3 scripts/visual_oracle.py --output /tmp/vo-run
```

- **场景**(稳定、无游走 NPC):`bedroom`(开场演出结束、出生点下一格)、
  `house_1f`(1F 楼梯下方)。ROM 侧配方要点:新游戏 A 连打开场、台词清场
  (A 关闭后 B 防查看文本重开)、向下一步脱离 NES 朝向、下楼楼梯须从
  (11,2) **长按 LEFT** 进入(UP_LEFT_STAIR_WARP 的拖带机制,短按进格
  不触发)。
- **对照规则**:双方帧先量化到 GBA 5-bit/通道再精确比;±8px 平移搜索
  区分相机漂移与真实差异;diff bbox 定位;合成图(ROM | OURS | DIFF 热区)
  落盘。
- **校准**(不过则退出码 1):ROM 同 state 复拍 = 0;Rust 同状态重放
  = 0;注入 8×8 灰块精确检出 64px 且 bbox 正确。
- **判定**:verdict=pass(≤0.5% 且偏移 [0,0])/needs_review;退出码只代表
  实验有效,不代表画面一致(pokered 原则:视觉百分比本身不证明 bug)。

实测(2026-09-10,两轮独立复跑):**bedroom 0.00%(0px)、house_1f 0.00%
(0px)**,偏移 [0,0],校准 3/3 通过,全流程 8.2s。重制版渲染管线(图块、
调色板、玩家精灵、相机)在与真机可比的场景内**像素级一致**。报告与合成图
归档 `docs/regression-m358/`。

### 5.1 配方过程中的坑(防止复踩)

- 输出目录/`head` 管道都会 SIGPIPE 杀掉无头进程,证据要用重定向落盘;
- 卧室出生朝上的 NES 查看文本:A 关闭后同朝向的下一个 A 会重开(奇偶
  陷阱),B 关闭 + 走一步断朝向才稳定;
- FRLG 开场标题有自动循环(标题→大木独白→标题),START 窗口约在
  帧 1900±;菜单光标默认 NEW GAME,CONTINUE 需先按 DOWN;
- 当前 .sav 挂载在无头驱动下未生效(START 直入新游戏;flash 日志显示
  bank switch 异常),CONTINUE 场景暂缓——与 M353 行为不一致,待归因。

### 5.2 片头(标题画面)对照与修正(M359)

标题此前未对照——Rust 侧 `TitleScreen` 只在窗口模式。M359 补齐:

- **静态层修正(pass 门禁,0px)**:旧实现从 256px 素材表裁 166px 居中,
  与真机近全宽的 wordmark 差一个量级。现改为**中位数静态板**:真机标题
  帧 ×9(间隔 24 帧错开余烬位置)逐像素取中位数,烤成完整
  `title_screen.bin`(wordmark/banner/Charizard/花田/PRESS START/版权条
  全部烤入,余烬无一冻结);同时删除自造的 PRESS START 16 帧闪烁(真机
  实测常显,仅 59px 级微光)与错位的版权行。
- **动态层移植(报告不门禁)**:花田动画 = `Task_FlameSpawner` 余烬粒子
  系统,已按反编译逐项移植——ISO_RANDOMIZE1 LCG(seed 30840)、每 18 帧
  一组 16 粒(首粒 50% 空焰抑制、15 个 sFlameXPositions 跟随粒、
  tOffsetX 0..3 循环)、速度公式(vx=rand%4-2、vy=rand%8-16)、固定点积分
  (sx-=vx; sy+=vy)、动画帧序 3+6×9=57 帧寿命、出场销毁阈值。粒子相位
  对 ROM 场景起点不可知,属混沌层:pokered 原则——报告密度,不门禁。
- `--screenshot --title --frames N`:标题帧先行推进,支持对齐捕获。
- 实测:`scripts/title_compare.py`——静态两带 **0px**,verdict pass;余烬
  带 2827px(密度相当,相位不同)。证据 `docs/regression-m359/`。

## 6. 边界与后续

- 内容场景是**带状态前置的局部 playtest**:不证明从真白镇步行可达(那是
  playthrough 基线的职责);满包边界未做(重制版背包无容量上限,GAP 已
  挂账"无容量上限"本身即偏差)。
- 视觉 oracle(真 ROM 截图 vs 重制版截图、灰阶归一化、注入校准)未做;
  mGBA headless(M351)已能取真机帧哈希,是它的天然延伸,另立项。
- 命名屏驱动配方(↓×4 →→ A 选 END,空输入确认默认 RED/BLUE)对
  intro 内嵌命名屏与 PC 盒命名通用,可复用到后续场景。
