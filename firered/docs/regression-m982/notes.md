# M982 — 把内容回归那类"每轮一次假红"从根上堵掉（启动瞬态重试）

日期：2026-09-26。M970/M972/M978/M981 四轮里，内容回归各中过一次
`ConnectionRefusedError: [Errno 61] Connection refused`（每次**换一个场景**，单独跑都好）。
本片查清机制并加固 —— 这是让门控可信的一件工具活，改动只在 `scripts/frlg.py`。

## 1. 机制（为什么会假红）

* `scripts/frlg.py:Game.__init__` 先 bind(0)+close 挑一个临时端口，`Popen([BIN, "--debug-port", port, …])`，
  然后 `DebugClient(port)`；`scripts/debug_drive.py:30-40` 的 `_connect` 每 0.2 s 试一次，
  **deadline 15 s**，超时后抛最后一次 `OSError`（就是那个 `ConnectionRefusedError`）。
* **端口侧是先建完整个游戏才 bind 监听**：`crates/firered-app/src/main.rs:586-615` 先
  `FireRedGame::new(&cli.map)`，之后才 `debug_srv.rs:534-540` → `DebugServer::new(port)` → `TcpListener::bind`。
  所以那 15 s 要覆盖 exec **加**游戏构造；**刚链接完的调试 binary 页缓存是冷的**、
  机器又刚跑过重活时，就可能超窗。
* 实测正常启动 **0.31 s**（`/tmp/m982_smoke.py`：boot 0.31 s 后就能取 state）——
  15 s 已是常态的约 50 倍，四次都是离群值；"单独跑就好"正是因为第二次启动已经预热。
* 同一处还有一个更少见的瞬态：自动挑端口是 **bind-then-close 的 TOCTOU**，邻居可能在这中间抢走端口，
  那次启动会以 `debug server error` 退出且**永不监听** —— 原来对它**零重试**。

## 2. 加固（`scripts/frlg.py`，+76/−28）

* `Game.START_ATTEMPTS = 3`（`:178`）；构造函数把 **spawn + connect** 包进有界重试（`:184-226`）：
  每次尝试**独立的 run 目录与日志**、**重新挑一个临时端口**（调用方显式传 `port=` 时沿用）、
  沿用同一份 `--load`/`--party` 决定（`load` 只看第一次尝试时的存档状态，`:198-209`，
  避免"重试时误把半截存档当续档"）。
* **只重试瞬态**：`transient = isinstance(error, (ConnectionError, TimeoutError))`（`:220`）——
  连接被拒/被重置/握手挂死。其它异常（例如 `Popen` 的 `FileNotFoundError`）**立刻抛**；
  第 3 次仍失败则抛原始异常。
* 每次重试打一条 **stderr 提示**，沿用工程里重试阶梯的措辞：

  ```
  [frlg] firered-app never answered on port <p> (ConnectionRefusedError(61, 'Connection refused');
  it had already exited (0)) — starting it again, attempt 2/3
  ```
* `_reap_failed_start()`（`:254-274`）：原来的收尾（terminate → wait 10 s → kill、关日志、删 run 目录）
  **加上**进程退出码与 stderr 末两行 —— 这样**真正的启动失败**（未知地图、坏存档）
  在目录被删掉之后仍可诊断。
* **不吞任何 scenario 结果**：重试只发生在构造函数内部；scenario 的所有断言都在它返回之后。

## 3. 证据

| 验证 | 结果 |
|---|---|
| 连续三次内容回归（顺序跑） | `/tmp/m982_content1`→**37/37**、`/tmp/m982_content2`→**37/37**、`/tmp/m982_content3`→**37/37**（各 ~49 s；三次都没有出现重试提示 —— 没赶上慢启动） |
| 真失败仍然失败 | 用脚本自带的校准模式 `content_regression.py --calibrate`（把常磐那瓶 POTION 的期望改成 2）→ `{"status": "fail", "error": "AssertionError: expected 2 POTION, bag ['POTIONx1']"}`、**退出码 1**、1.1 s（**没有被重试**） |
| 瞬态**被吸收**（临时脚本，不落库） | 把 `DebugClient` 打补丁成"第一次连接必拒" → 一条 stderr 提示、换端口重启、会话正常可用（`PalletTown (12,10)`，0.3 s） |
| 耗尽**仍失败** | 把 `BIN` 指向 `/usr/bin/true`（秒退、永不监听）→ 两条提示（均带 `it had already exited (0)`，端口 50414 → 50496 每次重挑），**45.4 s** 后抛出原始 `ConnectionRefusedError` |
| Rust | 未动（`git status` 只有 `scripts/frlg.py`）；`cargo test -p firered-app --lib` **1428 passed / 0 failed / 10 ignored** |

## 4. 需要知道的

* 三次跑**没真的碰上慢启动**，所以重试当时没在真实故障现场触发过（不制造冷缓存/高负载就强造不了）——**但 M984 那轮 oracle 里真的撞上了**（`Address already in use (os error 48)` 的 TOCTOU 端口争抢），重试换端口后该场景正常跑完，见 `regression-m984/notes.md` §5；
  它的"吸收"与"耗尽"两端是用两个临时脚本证实的。
* 若 binary 真的起不来，最坏多等 **3 × 15 s = 45 s** 才报失败（有界，且异常里带成因与日志尾）。
* `visual_oracle.py` 自己不 spawn `--debug-port`（只有 `frlg.Game` 会），所以这一处改动覆盖**整个 harness**
  的调试服务器启动：内容回归、playthrough、oracle。

## 5. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1428 passed / 0 failed / 10 ignored** |
| 电池 21 阶段 | **全部 PASS**，34 分 03 秒（证据 `/tmp/m982/battery/`）—— content 37/37（**这一轮没有再假红**）、oracle 70/70 严格、playthrough 13/13（789 s） |
