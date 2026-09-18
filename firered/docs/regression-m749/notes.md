# M749 — 道具球终于走原作那条路：捡取场景、满包提示、只有拿到才消失

这一轮从"给 M744/M745 补一条端到端用例"开始，结果用例一跑就抓到真问题。

## 一、抓到什么

新写的用例（把 PARALYZE HEAL 那一摞堆到 999，再去踩月见山那个球）本该看到
"Too bad! The BAG is full…"，实际看到的是 **`Got PARALYZE HEAL!`** —— 那是端口的
手写提示。也就是说：**玩家踩地面道具走的从来不是语料脚本**。

交互分支里有一段手写捷径（`pick_up_item`，game.rs）：

```rust
if let Some(item) = self.npcs[i].item.clone() {
    if !(…总统/船长/富士/茶夫人/超能力者/果粉商人/琥珀…这些另有剧本的) {
        self.pick_up_item(i, &item);   // 无条件进包 + "Got X!" + 撤对象
        return;
    }
}
```

它排在 M565 的执行器兜底**前面**，于是把 `ViridianCity_EventScript_ItemPotion`
这类"整条都能跑"的球脚本遮住了 —— M744/M745 做的容量检查、号角、"found one X!"、
"put it in the … pocket"、以及**没地方时球留在原地**，全都只在我用桩驱动执行器的
单测里成立，真人玩不到。

## 二、改法

那段捷径现在先让执行器接手：

```rust
if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
    return;   // 球的脚本 `finditem ITEM_X` 能整条跑 → 走原作
}
self.pick_up_item(i, &item);   // 语料没这条脚本时的兜底
```

于是球的脚本（`finditem` → `Std_FindItem` → `EventScript_PickUpItem` /
`NoRoomToPickUpItem`）自己负责：`checkitemspace` 的结果决定分支、号角、
`Text_FoundOneItem`（或 TM/HM 的 "It contains …"）、`Text_PutItemAway`，
**以及只有成功时才跑的那句 `removeobject VAR_LAST_TALKED`** —— 满包时球留在原地。

## 三、测试

- 新增内容回归用例 `full-bag-pickup-leaves-the-ball`（第 24 条）：把 PARALYZE HEAL
  堆到 `MAX_ITEM_QUANTITY`（999 = 开局 1 + 998，debug 的 `give_item` 每次上限 255，
  所以分批），踩球 → 断言出现 "Obtained the …" 与 "Too bad! The BAG is full…"、
  包里仍是 999、**球还在场上**。
- 四个既有用例改成"把场景驱动完"（号角的等待是 `delay`，只按一次 A 不够）：
  app 侧的 `item_ball_pickup_persists`、`route24_25_chain`、"Safari Zone 秘密屋给
  HM03"、"碎石后的 Rare Candy"；新增测试助手 `drive_scene`。
- 内容回归的 `take_itemball` 也改了：它现在**收集每一个框**（满包是连续两个框），
  并在帧之间留空帧 —— 之前它只看第一帧是不是对话。

## 四、电池

app **1204** / data **305** / content **24/24**（多一条）/ playthrough 11/11；
审计三件套与 `--calibrate` 4/4 不变。

## 五、下一步（按顺序）

1. 同一个"手写捷径遮住语料"的形状值得再扫一遍：交互分支里还有哪些
   `return` 排在执行器兜底之前（`is_president` / `is_captain` / `MrFuji` 那几个是
   有理由的，但值得逐个对一遍它们的脚本是否其实能跑）。
2. 音频中间档（5–6 bit 自适应差分 + 2.7–3.2 倍率）。
3. Elite Four / Champion 的 mugshot。
