# M914 — 玩家侧送出的**渲染级对位**：场景搭起来了，但查出下一个机制（未落地）

日期：2026-09-24。M913 的 §4 说「逐帧仍有 ≤9 px 出入，要更紧得靠渲染级 oracle 场景」。
这一片把那个场景搭起来、跑通了、把相位差量准了 —— 然后它立刻指出**下一个机制**：
球的飞行期间，真机上**看不到玩家教练立绘**，端口整块画着（~1200 px）。按纪律，红门控不
进树，所以这一片的**代码整片回退**，只留这份笔记与下次重做的配方。

## 1. 场景怎么搭（配方，重做时照抄，约半小时）

三处，都在 `scripts/visual_oracle.py`：

1. **常量与登记**：`SCENE_THROW_FIRST = 21`、`SCENE_THROW_FRAMES = 43`（= M913 那 43 帧）；
   `SCENES` 加 `"battle_throw"`；`SEQUENCE_SCENES`、`SEQUENCE_EXACT_SCENES` 各加一份；
   `SCENE_SEQ_FRAMES["battle_throw"] = SCENE_THROW_FRAMES`。
2. **真机侧**：`rom_battle_throw_scene_lines(state, shots)` —— 前置与
   `rom_sendout_scene_lines` 逐字相同（12 次 `hold A 4`+`wait 84`），然后
   **`wait 179`** + 43 条 `shot shots/rom_battle_throw_fNN.png`；
   派发处再加一句 `png = shots / f"rom_battle_throw_f21.png"`（`rom_scene` 末尾要求有一张
   代表帧）。**`wait 179` 是量出来的**：那套前置跑完落在绝对帧 21560（由
   `rom_sendout_scene_lines` 的 `wait 261 → 帧 21822` 反推），而球的出场是帧 21740。
3. **端口侧**：`rust_enter_rival_battle` 的送出段改成「走一次时钟、按需取窗」：
   `clock = [-66]`（t=0 在 tap 后 66 帧）、`walk_to(t)` 只在目标更大时 `g.step`，
   然后 `SCENE_THROW_FIRST..+43` 每帧 `capture_frame` + `g.step(1)`
   （`capture_frame` 本身不推进帧），最后 `walk_to(147)`。

## 2. 量出来的两件事

* **相位**：m420 那套映射（`sendout_t` 0 = 帧 21712，玩家教练开始滑出）比球自己的第一帧
  **早 7 帧** —— 第一次跑（`wait 172`）时真机第 0 帧**根本没有球**，端口的球已经停在手上；
  `wait 179` 之后两边球心逐帧只差 2–4 px。也就是说 M913 的锚点（白闪 −14、粉剪影起点
  → 释放 = s0401 → 端口 t = 真机 s − 334）是对的，`battle_sendout` 那一场之所以仍能
  0 px，是因为它抓的 t=110 落在材质化之后、暗场之前，那段状态本来就稳。
* **残差是教练立绘**：`wait 179` 之后剩下的是 ~1200 px 的常量差，bbox 覆盖左侧到整个
  血条带；并排看 f21 —— 真机那颗球在 (53, 57) 附近、**左边空无一人**，端口的球在
  (55, 55) 附近、**左边整块红/棕的教练立绘**。

## 3. 为什么它不是「改一行」：原作这台的机制

`SpriteCB_TrainerSlideIn`（src/battle_gfx_sfx_util.c:161-169）：

```c
    if (!(gIntroSlideFlags & 1))
    {
        sprite->x2 += sprite->data[0];          // data[0] = -2
        if (sprite->x2 == 0) sprite->callback = SpriteCallbackDummy;
    }
```

教练立绘建的时候 `x2 = DISPLAY_WIDTH`（:2201-2203），**只在 `gIntroSlideFlags` 的
bit 0 为 0 时滑**：脚本的 `intro_slide` 命令里 `HandleIntroSlide` 起那台
`BattleIntroSlide*`（src/battle_intro.c:95-119、:135+，室内走 `BattleIntroSlide3`），
而 `PlayerHandleIntroSlide` 顺手 `gIntroSlideFlags |= 1`（battle_controller_player.c:2704）
把它**冻在半路**，直到 `BattleIntroSlide*` 走到某个相位再 `&= ~1` 放开。

所以「真机那边教练不在」= 它的立绘被冻在屏外/半路，而不是「滑出去」——全库**没有**
`SpriteCB_TrainerSlideOut` 这个符号（端口注释里那句是错的）。要修就得连
`BattleIntroSlide`（扫描线 + `gBattle_BG1_X/Y` 推移 + win0）一起做，那是**另一台机制**，
量它得单独抓那一段真机帧。

## 4. 这一片的状态

* 代码**整片回退**（`git checkout -- firered/scripts/visual_oracle.py`）：树保持全绿，
  没有红门控进树；上面 §1 的配方 + §2 的读数 + §3 的作用点足够下次直接重做。
* 真机帧仍在：`/tmp/m912`（521 帧，含玩家侧整段抛出）、这一片的场景输出在
  `/tmp/m914/oracle5`（含 43 帧并排）。
* **下一片（M915）建议**：`BattleIntroSlide` + 教练立绘的冻结/放开 —— 做完再接回
  `battle_throw` 场景（它那时应当直接绿），顺手把 M913 §4 里 ≤9 px 的弧线尾部一起收。
