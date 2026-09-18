# M738 — 差分追踪再加两列：脚本位置与随机数调用计数

评审里那条"第一次状态分歧的差分测试"要的记录形状是

> 输入 → 脚本位置／随机数调用 → 状态变化 → 画面与声音

端口此前已经能给出"状态变化 → 画面与声音"（调试协议 + golden traces + oracle），
但**脚本位置**只有一个布尔值/标签名，**随机数**只有 LCG 的状态 —— 两者都不足以
定位"第一条不一致的事件"：标签对了、状态值碰巧一样，分歧照样藏得住。

## 一、这一轮做了什么

- `crates/firered-data/src/encounters.rs`：`EncounterRng` 多一个 `calls: u64` 计数器
  （`next()` 每次 +1，`calls()` 读），与 `state()` 并列。两跑若在某处多花/少花一次
  抽取，`state()` 可能要到很久以后才看出来，`calls()` 当场就分叉。
- `crates/firered-app/src/game.rs`：调试状态加两列
  - `script_pos`：当前脚本运行的**帧标签 + 语句下标**（`frames.last()`），
    没有运行中的脚本时为 `null`；
  - `rng_calls`：随机数流的抽取次数。
- `assets/golden/sight.jsonl` 重生成（新列进基准）。

## 二、测试

- app：`the_state_names_the_script_position_and_the_rng_calls` —— 与 PalletTown
  招牌大姐对话（语料脚本），断言 `script_pos` 出现过带 `EventScript` 的标签
  （帧标签 + 下标），且 `rng_calls` 从 0 起只增不减。
- golden trace 重生成后 app 1196 通过。

## 三、电池

- `cargo test -p firered-app --lib`：**1196 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**305 通过**。
- content regression：**23/23**（`/tmp/cr-m738/report.json`）。
- playthrough：**11/11 pass**，582 战、9 白屏、539.7s（`/tmp/pt-m738/`）。

## 四、还没做的

- 若要让"画面与声音"也进同一条记录，可以把过渡帧的哈希与音效事件并进
  `script_pos` 同一行（现在分别在 `fb` 与 `sfx` 里）；这件事等有具体分歧案例
  再做，避免先造工具后找用途。
