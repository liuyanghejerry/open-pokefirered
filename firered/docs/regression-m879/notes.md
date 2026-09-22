# M879 — 测试隔离：把 `save.json` / cwd 的进程级共享收干净

日期：2026-09-22。范围：`crates/firered-app/src/storage.rs`（按路径的核心 + 原子写）、
`crates/firered-app/src/game.rs`（存盘测试的存档快照/还原）、
`docs/regression-m879/`（证据）。

起点是 M878 收工那次电池红：`title::tests::b_from_the_menu_restarts_the_title_startup`
（"B hands back to CB2_InitTitleScreen"），四整套连跑里红 1 次。M878 的
`notes.md` §7.1 已经点出机制，本轮把它变成**确定性**的：进程里再没有谁改 cwd，
唯一那个共享文件（`save.json`）的写变成原子写并且用完还原。

一条会随机红的闸门和一条假绿的闸门一样不可信（M859 / M876 的教训）。

## 0. 一句话

`storage` 的单测原来为了躲开仓库里的 `save.json`，把**整个进程的 cwd** 切到
`/tmp` 再切回来；`cargo test` 是多线程跑同一个二进制，于是**任何**别的测试在
那个窗口里做相对路径访问都会解析到别处 —— 标题屏的启动链正好会读 cwd 下的
`save.json`（`LoadGameSave` + `has_save()` 决定开场帧数），读到"没有存档"就
和它的预期对不上。现在：storage 的单测走**自己的临时路径**（不再 chdir）、
`write_save` 走 **同目录 `.tmp` + rename** 原子落盘、碰仓库那份 `save.json` 的
存盘测试**跑完还原**（Drop 里也还原，还原同样原子）→ 测试进程里
"存档在不在 / 是否完整" 这两件事**全程不变**。

## 1. 根因表：谁碰了什么进程级全局

| 测试 | 碰的全局 | 具体行为 | 处理 |
|---|---|---|---|
| `storage::tests::write_read_roundtrip` | **进程 cwd** + `save.json` | `std::env::set_current_dir(/tmp/firered-storage-test-<pid>)`，在里面 `has_save`/`write_save`/`read_save`，再切回来 | **本轮改**：用 `*_at` 临时路径，不再碰 cwd |
| `game::tests::menu_save_and_load_via_input` | cwd 下的 **`save.json`** | 驱动菜单存盘对话框 → `storage::write_save` **覆盖仓库那份**，随后 `load_from_file("save.json")` 读回来 | **本轮改**：加 `RestoreSaveFile` 快照 + Drop 还原 |
| `game::tests::menu_save_writes_file` | cwd 下的 `save_test.json` | 单测独占（写→读→删） | 不动（无竞争） |
| `game::tests::load_from_file_restores_map` | cwd 下的 `save_test2.json` | 单测独占 | 不动 |
| `game::tests::…`（game.rs:34304） | cwd 下的 `extended_save.json` | 单测独占（用完删） | 不动 |
| `title::tests::*`（9 处 `TitleScreen::new`） | **读** cwd 下的 `save.json` | 启动链 `LoadGameSave`（:1349）+ `has_save()`（:1355）决定 `SAVE_LOAD_FRAMES_OK/EMPTY` 与主菜单状态 | 不动（读，且写侧已原子 + 还原；见 §3） |
| 各 `#[ignore]` 的抓帧 dump（`/tmp/m863`、`/tmp/m845`、`/tmp/m848`、`/tmp/m846`、`/tmp/party-menu`、`/tmp/doubles-screens`、`/tmp/safari_frame.rgba`） | 固定 `/tmp` 路径 | 默认**不跑**，手工一次一个 | 不动（写明理由） |
| `game.rs` 的 `thread_local!`（按键状态） | 线程级 | 天然隔离 | 安全 |
| `audio.rs` 的 `static CACHE: Mutex`、`firered-data` 的 `OnceLock` 表 | 进程级缓存 | 加锁 / 只读一次 | 安全 |
| `std::env::var`（`M845_DIR` / `EVOLUTION_DUMP_DIR` / `M848_DIR` …） | 环境变量 | **只读**，全仓库没有 `env::set_var` | 安全 |

真正的元凶只有第一行：cwd 是**进程级**的，而 cargo 默认在同一进程里并行跑测试
（`firered-app` 那一个二进制 ~1341 条）。第二行是同一个文件上的第二个隐患
（写一半被读到 = 坏存档 → 标题屏读到 `Some(Err)` 也会走岔）。

## 2. 复现手法（确定性，不再是"偶发"）

1. **读的就是进程 cwd 的 `save.json`** —— 直接跑测试二进制、把 cwd 换掉：

   ```bash
   cd /tmp
   /Users/…/firered/target/debug/deps/firered_app-f870442497d31f6c \
     title::tests::b_from_the_menu_restarts_the_title_startup --test-threads=1
   # → test result: FAILED. 0 passed; 1 failed
   ```

   （经 `cargo test` 跑永远绿，因为 cargo 把测试二进制的工作目录固定成包目录；
   这也说明**只有进程内**的 `set_current_dir` 能造出这个状态 —— 正是 storage
   测试干的事。）

2. **文件在不在直接决定成败**：

   ```bash
   mv crates/firered-app/save.json /tmp/x
   cargo test -p firered-app --lib title::tests::b_from_the_menu_restarts_the_title_startup
   # → FAILED（读了 cwd 下不存在的存档）
   mv /tmp/x crates/firered-app/save.json
   cargo test -p firered-app --lib title::tests::b_from_the_menu_restarts_the_title_startup
   # → ok
   ```

3. **统计证据**：M878 的电池里四整套连跑红 1 次（`docs/regression-m878/battery.log`
   的 `app_tests` 一段），红的断言就是 §2.1 里那句。

## 3. 修法与"为什么现在确定"

### 3.1 `storage.rs`：按路径的核心 + 原子写

* 三个操作拆出 `read_save_at(path)` / `has_save_at(path)` / `write_save_at(path)`，
  默认槽 `save.json` 只是薄包装（模块文档里写了为什么：测试要能驱动自己的路径，
  而不是去改进程 cwd）；
* `write_save_at` **先写同目录 `.tmp` 再 rename**：读者要么看到旧存档、要么看到
  新存档，永远看不到写了一半的文件（rename 在同一文件系统内是原子的）。

### 3.2 `storage::tests::write_read_roundtrip`：不再 chdir

改成在 `std::env::temp_dir()/firered-storage-test-<pid>/save.json` 上跑
"没有 → 写 → 有 → 读回来"，并断言 `.tmp` 被 rename 掉、没留垃圾。
**验的还是同一件事**（固定槽的三件操作 + 现在多一条原子写的证据），只是路径
不再是"进程 cwd 的相对路径"。

### 3.3 `game::tests::menu_save_and_load_via_input`：快照 + 还原

菜单存盘的**默认路径就是仓库那份 `save.json`**（这是这条测试要验的东西，不能换
路径），所以加了 `RestoreSaveFile`：进测试时读一份字节，`Drop` 时写回
（还原也走 `.tmp` + rename）；`Drop` 在 panic 展开时照样跑。

### 3.4 现在为什么不可能再抖

* 全仓库（`crates/*/src`）**再没有 `set_current_dir`** —— 相对路径在整轮里的
  解析目录是同一个（cargo 给的包目录），不会再被谁换掉；
* 那个共享文件的**写只有一处**（菜单存盘测试），而且 (a) 原子 rename、
  (b) 结束还原 → 读者（标题屏启动链）看到的**始终是仓库那份完整有效的存档**；
* 读者的行为只取决于"存档在不在 + 是否有效"两件事，而这两件事在整个测试进程的
  生命期里**不变**；
* 因此那条红的两个前提（cwd 被换、读到不存在/半截的存档）都不复存在：不是
  "概率变小"，而是**没有一条路径能再造出那两个前提**。

## 4. 压测证据

```
$ for i in 1..5: cargo test -p firered-app --lib     # 见 /tmp/m879/stress.log
== run 1 ==  test result: ok. 1341 passed; 0 failed; 10 ignored; finished in 46.05s
== run 2 ==  test result: ok. 1341 passed; 0 failed; 10 ignored; finished in 46.21s
== run 3 ==  test result: ok. 1341 passed; 0 failed; 10 ignored; finished in 46.36s
== run 4 ==  test result: ok. 1341 passed; 0 failed; 10 ignored; finished in 46.80s
== run 5 ==  test result: ok. 1341 passed; 0 failed; 10 ignored; finished in 46.33s
```

* 五次全绿（同一二进制、同样的多线程调度）；
* `save.json` 的 sha256 在五次跑之间**逐字节不变**
  （`a4c9ccf6edaabb24d58c53c24611a588dfc877bb`）—— 既是"仓库那份没被弄脏"的证据，
  也是"还原生效"的证据；
* 另外跑过：`cd /tmp && <测试二进制> title::tests::b_from_the_menu…`（§2.1）修完
  **仍然红** —— 这是对的：那条测试*确实*需要 cwd 下有一份存档（仓库里那份），
  修的是"别的测试把它藏起来/写坏"这条路，不是把断言改松。

## 5. 同类扫描（其余进程级共享）

* **固定相对路径的存档**：`save_test.json` / `save_test2.json` /
  `extended_save.json` 各只有一条测试用、用完删掉 → 无竞争，本轮不动
  （唯一残留：测试 panic 时会留下一个残文件；都在 crate 目录下，且
  `crates/firered-app/.gitignore` 覆盖 `save.json`，其余几个是历史遗留的临时名，
  不进版本库的路径不在本轮范围）。
* **固定 `/tmp` 路径**：全部是 `#[ignore]` 的抓帧 dump（一次手工跑一个），
  默认不进电池 → 保留。
* **环境变量**：只读（`M845_DIR` / `M848_DIR` / `EVOLUTION_DUMP_DIR` /
  `EVOLUTION_DUMP_RGBA`），没有 `env::set_var`。
* **进程级缓存**：`audio.rs` 的 `Mutex`、`firered-data` 的 `OnceLock` 系列都是
  "加锁后写一次/只读"，并发读安全。
* **`thread_local!` 的按键状态**：线程隔离，安全。
* **mGBA 驱动脚本**（`tools/mgba/visual_script.txt`）是**跨进程**共享，电池按
  "阶段串行"跑（脚本头三条规则之一）→ 不在本轮范围，保持现状。

## 6. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` × 5 | 1341 passed / 0 failed / 10 ignored，五次全绿（§4） |
| `cargo test -p firered-data --lib` | 313 passed / 0 failed |
| `bash scripts/battery.sh --only app_tests,content,oracle --out /tmp/m879/battery_sub` | 6 分 28 秒，**三个阶段全 PASS**（app_tests 48s / content 37/37 / oracle 全 48 场景严格模式），exit 0（`docs/regression-m879/{app_tests,content,oracle}.log`） |
| `bash scripts/battery.sh --out /tmp/m879/battery`（全量，~29 分钟） | 见 §6.1 |
| `git status --short` | 只动 `storage.rs` / `game.rs` / `docs/regression-m879/`；`save.json` 与 HEAD 逐字节相同 |

### 6.1 全量电池（20 阶段 PASS + 1 报表，exit 0）

`bash scripts/battery.sh --out /tmp/m879/battery` —— **28 分 34 秒，21 个阶段全过**，
`blocking` 是"只产出不当闸门"的报表。上一轮红的那一格 `app_tests` 这次 PASS，
`title` / `menu` 两个对照阶段也 PASS：

```
app_tests          PASS      48s  firered-app 单测（0 failed 是硬要求…）
data_tests         PASS       2s  firered-data 单测
web_check          PASS       4s  firered-web 编译检查（新的 std::fs 代码在 wasm 目标也编译）
content            PASS      48s  内容回归（37/37）
oracle             PASS     273s  视觉 oracle：全 48 场景，严格模式
playthrough        PASS     844s  主线里程碑通关（13/13）
boot               PASS      24s  开机画面逐帧对照
title              PASS      68s  标题屏对照
menu               PASS      45s  主菜单对照（no_save 报表层不门控）
field_move         PASS     288s  野外招式对照
level_up           PASS      11s  升级画面对照
dex                PASS      13s  图鉴登记对照
evolution          PASS      23s  进化过场逐帧对照（M864 全场景）
coverage           PASS       1s  ；coverage_calibrate PASS 7s
story_text/pokemon_data/trainers_data/field_moves_table  PASS 0s
move_anim          PASS      15s  招式动画差分自检（三层）
blocking          REPORT       0s  阻塞依赖报表（只产出，不当闸门）
PASS: 全部阶段通过（证据在 /tmp/m879/battery/）
```

**跑完整套之后** `crates/firered-app/save.json` 与 HEAD 仍**逐字节相同**
（sha256 `a4c9ccf6edaabb24d58c53c24611a588dfc877bb`）—— `menu_save_and_load_via_input`
的存盘 + 还原在整轮电池里都生效，不需要收工再 `git checkout`。

## 7. 还欠的 / 不确定

* `title` 的那几条测试仍然**依赖 cwd 下有一份有效存档**（仓库里跟踪着
  `crates/firered-app/save.json`，3485 字节那份）。本轮把"别人把它藏起来/写坏"
  这条路堵死了，但没有给这条依赖加**显式前置断言**（比如进测试先断言存档在、
  不在就给一条清楚的失败信息）—— 留着是因为改它要动 9 处 `TitleScreen::new`
  的测试，属于下一轮可选的加固。
* `save_test.json` / `save_test2.json` / `extended_save.json` 三个固定路径仍未
  收进临时目录（各自单测独占、无竞争，理由见 §5）。
* 交工时 `save.json` 与 HEAD 相同（sha256 `a4c9ccf6…`），没有需要 `git checkout`
  的脏改动。
