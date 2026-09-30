# M1036 —— 计数闸门补丁落地：脚本读到的是"上一帧末"的计数

起点 `b034c5ff`（M1035 的提交）。改动全部留在工作树（**未提交、未 push**）。

> **一句话结论**：M1035 写好的闸门补丁（`GateCounters` / `deferred_deaths` /
> `gate_view`，`waitforvisualfinish` / `end` / `waitsound` 改读"上一帧末"的计数）
> 已落地，**69 支单测逐支重钉**（57 支是纯帧数 +1，12 支钉的正是"闸门开在那一帧"
> 的语义、按新语义重写）；4 招差分里 **ROCK_TOMB 279 728 → 196 519（−83 209，
> −29.8%）** —— M1035 §3 预言的"四个 y 组各 2 帧 × ~10k px"**逐帧归零**；
> oracle 15 + 全 79 场景跑完，`battle_turn` 的窗口按**真机自己的动画长度**从 23
> 帧长到 24 帧，`battle_move_anim_stringshot` 变红被追到一条**既有的一帧账**
> （`gWebThreadSpriteTemplate` 多活一帧：真机 `gSprites` dump 每个丝精灵的
> in-use 段都是 **42 帧**，端口是 43），修掉之后全 79 场景只剩
> `battle_transition_trainer` 的 2 px 旧账。

---

## 1. 落地：改了哪些文件

| 文件 | 一句话理由 |
|---|---|
| `crates/firered-app/src/move_anim.rs` | 应用 M1035 的补丁（`GateCounters` / `deferred_deaths` / `gate_view` 三处闸门改读法）+ 69 支单测重钉 + `m1035_trace` 探针测试标 `#[ignore]` + §4 的丝精灵一帧修复 + 收尾：`[`MoveAnim::gates`]` 的坏链接、`deferred_deaths: …` 与 `se_until:` 挤在一行的排版、`counted_sprite_alive` 只剩测试在用（补丁后 bin 里成了死代码，标 `#[cfg(test)]`，bin 的警告数回到基线 1 条） |
| `scripts/move_animation_differential.py` | 补丁自带**模型同步**（`PyInterpreter` 的 `deferred[0..2]` + `gate_view()` 三处），另加 §4 丝精灵那 `- 1` 的同步（第 1 层逐招对拍会当场抓 Rust↔模型的任何不一致） |
| `scripts/visual_oracle.py` | `battle_turn` 的窗口 `SCENE_TURN_FRAMES` **23 → 24**（真机自己的 SCRATCH 动画是 29 帧，端口补丁前 28、补丁后 29 —— 窗口跟着长一帧，结构断言照旧不放宽） |

补丁的三处机制（M1035 §5 的原样落地）：

* `tick()` 里 `tick_tasks()` **之前**清零 `deferred_deaths`；`tick_tasks()` 把本帧
  **被回调销毁**的 counted sprite / visual task / sound task 数进去；
  `gate_view()` = 活着的 + 本帧已销毁的 = **上一帧末的计数**。
* `waitforvisualfinish` / `end` / `waitsound` 三处读 `gate_view()`。
* **不能整份快照**：脚本自己在同一帧 `createvisualtask`/`createsprite` 加上的计数
  必须立刻可见（真机 f7 里 `Cmd_createvisualtask` 当场 `gAnimVisualTaskCount++`、
  同一帧的 `waitforvisualfinish` 就被卡住），所以只有"死亡"被延后一帧。
* `sMonAnimTaskIdArray`（monbg）**没有**延后：`Task_ClearMonBg` 的释放帧是 M1023
  对着探针钉过的，不在本片动。

---

## 2. 69 支单测重钉（逐支）

**判据**（每一支都按它过一遍，不是整批 +1）：补丁改的是**闸门放行的帧**，所以

* 断言 = **脚本自己的帧数 / 尾随 SE 落在第几帧 / `!is_done()` 循环的长度** ⇒
  **+1**（闸门晚一帧放行的定义）；
* 断言 = **精灵/任务的寿命、位置、序列**（包括"第几帧还在"） ⇒ **一个字不动**；
* 断言 = **同一帧里脚本与任务的关系**（"闸门就在那一帧开""第二个任务就在它后面
  建"）⇒ **重写语义**。

### 2.1 纯帧数 +1（57 支）

尾随 SE 的帧（`spawn_end_frame` / `run()` 的总帧数）：「闸门晚一帧」直接体现在
这里，精灵自己的寿命断言全部原样保留、继续通过。

`absorption_orb_counts_down_args3` (12,32)→(13,33) ·
`blend_battle_anim_pal_is_args_driven` 5→6 ·
`blend_exclude_and_blend_particle_share_the_step2_formula` (15,15)→(16,16) ·
`bow_mon_variant_lifetimes` (14,8,14,2)→(15,9,15,3) ·
`cross_chop_hands_sweep_out_hold_and_cross` 52→53（左/右两只手各一处）·
`cross_impact_frames_and_placement` 22→23 ·
`deep_inhale_runs_its_affine_table` 66→67 ·
`endure_sparks_rise_for_their_anim_table` 26→27 ·
`eruption_launch_rocks_releases_seven_rocks` 80→81 ·
`fist_foot_counts_args2` 12→13 ·
`fist_foot_random_pos_counts_down_on_its_battler` 21→22、11→12 ·
`flying_sand_crescent_crosses_the_screen` 39→40、32→33 ·
`granting_stars_drift_up_and_expire` 62→63 ·
`grass_whistle_runs_its_notes_out` **219→220**（真机自己的 220：M876 §5 的欠条当场平掉）·
`grow_and_shrink_runs_its_affine_table` 50→51 ·
`hardware_fade_task_holds_until_the_fade_ends` (43,43,19)→(44,44,20) ·
`hit_splat_lives_for_its_affine_animation` 尾帧 (11,12,12,12)→(12,13,13,13)（可见帧数 10/11/11/11 不动）·
`horizontal_shake_scrolls_the_terrain_and_puts_it_back` `1+100+96+1` → `+1` ·
`jump_kicks_hand_and_foot_flies_onto_the_target` 12→13 ·
`karate_chops_hand_is_the_jump_kick_machine_without_the_flip` 12→13 ·
`loopse_pans_first_immediately_then_every_wait_plus_one` 23→24（SE 三次的帧不动）·
`lunge_sprite_lives_two_legs` 19→20 ·
`m572_unlocked_sprite_templates_hold_their_tables` 8 行各 +1 ·
`m582_batch_holds_its_ported_lifetimes` 12 行各 +1（丝精灵那一行先 44→45，§4.4 的
寿命修复又把它放回 **44**）·
`metallic_shine_is_three_sweeps` 97→98 ·
`move_seismic_toss_bg_counts_to_120` 122→123 ·
`pain_split_movement_counts_to_thirteen` 15→16 ·
`persistent_splat_stays_up_for_args4` (11,12,19)→(12,13,20) ·
`poison_stings_needle_flies_from_the_attacker_to_the_target` 22→23（针的 21 帧航迹逐帧不动）·
`powder_particles_fall_wave_and_expire` 7→8 ·
`rest_letter_z_drifts_and_expires` 61→62 ·
`shake_target_based_on_move_power_or_dmg_is_args_driven` (21,5)→(22,6) ·
`shake_target_in_pattern_is_args_driven` (8,2)→(9,3) ·
`simple_palette_blend_lives_while_fade_active` 15→16（**精灵仍在第 15 帧死**）·
`skull_bashes_setup_slides_the_attacker_and_back` 9→10 ·
`slide_mon_to_offset_walks_the_mon_in_four_calls` 6→7 ·
`slide_mon_to_original_pos_lerps_the_offset_away` 6→7 ·
`slide_off_screen_walks_the_target_off` 50→51、28→29 ·
`sliding_kicks_foot_walks_itself_over_the_target` 9→10、11→12 ·
`sludge_projectile_arcs_from_the_attacker` 41→42 ·
`status_cleared_effect_runs_the_scrolling_mask` 91→92 ·
`stretch_target_up_runs_its_affine_table` 23→24 ·
`string_wrap_blinks_and_expires` 51→52（闪烁相位 `[v,v,I,I,I,…]` 与 50/51 帧的存活不动）·
`volt_tackle_bolt_off_screen_variant` 23→24 ·
`volt_tackle_bolt_pairs_fly_until_the_last_one_dies` 20→21 ·
`volt_tackle_orb_grows_then_slides_off` 57→58 ·
`waitplayse_fires_on_wait_plus_one` 7→8（SE 自己的帧 7 不动）·
`water_gun_droplets_fall_from_the_target` 57→58 ·
`water_guns_projectile_arcs_to_the_target` 41→42 ·
`wavy_music_note_lives_until_it_leaves_the_screen` 75→76 ·
`wind_up_lunge_sums_its_three_legs` (14,18)→(15,19) ·
`wish_star_crosses_the_screen_and_sheds_starlets` 65→66 ·
`yawn_cloud_walks_to_the_target_and_flashes_out` 66→67 ·
`a_running_task_restarts_the_se_countdown` 112→113（**眼睛闪光仍是 22 帧**，90 帧的
急停从第 23 帧起算：`end` 的闸门第一次看到计数为 0 的那一帧）·
`anim_task_splash_ends_after_the_last_hop` 228→229（六跳仍是 228）·
`translate_mon_elliptical_counts_laps_before_it_dies` 63→64 ·
`waitforvisualfinish_polls_until_tasks_clear` 11→12。

### 2.2 语义重写（12 支）

这 12 支钉的**正是"闸门开在那一帧"**，不是数字巧合 —— 改的是断言的结构与注释：

| 测试 | 原来的语义 | 新语义 |
|---|---|---|
| `anim_task_electric_bolt_runs_eleven_calls` | 第 11 拍的销毁与脚本的 `end` **同帧** | 销毁在任务 pass 里，闸门在**下一帧**才看到 ⇒ 加一拍 `tick()`，`is_done()` 在第 12 帧，帧数 11→12 |
| `anim_task_rotate_mon_sprite_to_side_walks_low_kicks_foe` | 12 拍走完 `is_done()` | 12 拍后先断言 `!is_done()`（"闸门还没看见"），再走一帧；`a.frame` 12→13 |
| `anim_task_rotate_mon_to_side_walks_pecks_rotation` | 结尾 `tick()` 返回 false 时 `drawn` 冻在 `-768`（旧端口在 `end` 那一帧提前收工） | 现在脚本多活一帧，那一帧画的正是第 6 拍的 `ResetSpriteRotScale`（`Some(0)`）；`a.frame` 6→7 |
| `anim_task_shake_battle_terrain_toggles_and_restores` | 第十次翻转"同帧"放行脚本、第二个任务立刻在它后面建 | 第十次翻转后先断言 `visual_tasks` 为空，**下一帧**才建第二个任务；y 序列 `-2,-2,-2,-2,0` 与末尾的 `end` 各顺延一帧 |
| `rotate_mon_sprite_to_side_hands_a_mode_0_leg_to_the_next_task` | 第一个腿的闸门当帧放行 ⇒ `delay 5` 与第二个任务的位置 | 全链顺延一帧：末尾多走一帧再收 `rots`/`ys`（两段序列本身逐值不动），结尾 `is_done()` 前加一帧 |
| `shake_mon_half_wave_matches_the_rom` | `while !is_done()` 的序列 = 任务自己的寿命 | 序列末尾多一项 = **脚本自己的那一帧**（不写任何值）；`a.frame` 11→12 |
| `shake_mon_amp_y_walks_the_same_half_wave_one_frame_late` | 同上（x/y 两条 + InPlace 那条） | 同上，三个序列各补一个尾项，`a.frame` 11→12 |
| `shake_mon2_amp_y_mirrors_x_frame_for_frame` | `frames == 9`（五次翻转 + 清零） | 9→10（多出来的是脚本的闸门帧，两条轴仍逐帧同号） |
| `shake_mon_in_place_walks_around_the_current_offset` | 序列 = 任务寿命 | 序列补尾项 `0`（`drawn` 同步补） |
| `translate_mon_elliptical_matches_the_rom_frame_for_frame` | 7 项 = 任务的 7 拍，末尾 `mon_shake == (-24,6)` | 8 项（第 8 项是脚本的闸门帧，`(0,0)`），`mon_shake` 变成 `(0,0)`（那一帧画的是上一帧的清零）；`a.frame` 7→8 |
| `translate_mon_elliptical_respect_side_mirrors_the_foe_only` | 三条 7 项序列 | 各补一个尾项（`0`） |
| `anim_task_splash_walks_mud_sports_y2` | `dy.len() == 76`、`a.frame == 76` | 77/77：两跳仍是 76 帧，最后一项是脚本自己的闸门帧 |

**新增的诊断**：补丁里的 `m1035_trace` 测试**保留**，标 `#[ignore]`（它逐帧打印
240 行、按 `M1035_MOVE` 选招），跑法写在它的文档注释里
（`cargo test -p lib m1035_trace -- --ignored --nocapture`）。它是本片 §4 断案的
工具，不是噪声：默认 `cargo test` 不跑它（ignored 计数 10 → 11）。

---

## 3. 4 招差分（`--frames 240`，同一份 savestate）

命令（本片最终源码上重跑）：

```
python3 scripts/move_anim_sweep.py --moves ROCK_TOMB,TAIL_WHIP,LOW_KICK,ROLLING_KICK \
    --frames 240 --states /tmp/m1027/sweep_before/states --output /tmp/m1036/sweep2
```

工具的 `--align 1` 口径（"真机第 j 张 ↔ 端口第 j-1 帧"）；两趟（补丁刚落地 /
丝精灵修复后的最终源码）**逐值相同**：

| 招式 | 真机帧 | 端口帧 补丁前 → 补丁后 | 总差 补丁前 → 补丁后 | 变化 |
|---|---:|---|---:|---|
| ROCK_TOMB | 173 | 159 → 161 | 279 728 → **196 519** | **−83 209（−29.8%）** |
| TAIL_WHIP | 76 | 77 → 77 | **0 → 0** | 0（该招本来就逐帧 0） |
| LOW_KICK | 32 | 32 → 32 | 4 353 → 8 429 | +4 076（见下） |
| ROLLING_KICK | 51 | 47 → 50 | 9 492 → 10 124 | +632（见下） |

**ROCK_TOMB 的 −83 209 就是 M1035 §3 的预言**：四个 y 组（rom 36–40 / 56–60 /
76–80 / 96–100）各 5 帧，补丁前每组"首帧 + 末帧"各 ~10k px、中间 3 帧已经是 0，
补丁后**每组五帧的相位部分全部归零**：

```
rom 36/40: 9994 → 318      rom 56/60: 10248 → 778
rom 76/80: 10756 → 1305    rom 96/100: 10599 → 1153
```

剩下的 318 / 778 / 1305 / 1153 px 是 M1035 §4 记的那条**落石自己的抛物线没建模**
（端口把石头画在落点上）——**下一片的入口**，不是相位。此外 rom 26 的 444 → 0、
尾巴 124–141 段的 ~1 000/帧 → 0（同一相位账）。

**另外两招为什么"变大"**：闸门晚一帧之后，端口**整条被闸门驱动的时序**后移一帧，
而工具的 `--align 1` 是**给精灵通路**（当帧就画）定的常数，立绘通路（`drawn_offsets`
慢一 tick）的天然口径是 `--align 0`（M1031 §4.4.1 / M1032 §4.3 早就记下"两个通路的
正确对齐常数天然差 1，改口径等于把所有冻结数字重算一遍"，本片不重算）。把两招按
**立绘通路自己的口径**看：

| 招式 | `--align 0` 补丁前 → 补丁后 | 说明 |
|---|---:|---|
| LOW_KICK | 7 538 → **3 462** | 返回腿（rom 25–28）从"端口早一帧"变成逐帧对上（M1031 §4.4.2 的欠条） |
| ROLLING_KICK | 31 319 → **22 068** | 同上（M1032 §4.3 的"端口 47 vs 真机 51"补丁后是 50） |
| ROCK_TOMB | 374 918 → **292 153** | 两个口径都降 |
| TAIL_WHIP | 29 744 → 29 744 | 该通路本就不在窗口里（`--align 1` 下逐帧 0） |

即：**两条通路上"被闸门放行的命令"现在都落在真机自己的帧上**，工具那一个常数
只能同时服务一条通路 —— 逐招的"变动"就是这条。逐帧证据（`report.json` 的逐帧
表 + 两侧 PNG）在 `/tmp/m1036/sweep{,2}/`。

---

## 4. oracle：单跑 + 全 79

### 4.1 15 场景（M1034 的那一张）

最终源码上单独跑过一次（`/tmp/m1036/oracle15/`，墙钟 186 s）：**15/15、逐张
0 px、`strict_ok`、`calibration_ok`、`needs_review=[]`**

```
bedroom 0 · battle_turn 0 · battle_move_anim 0 · _pound 0 · _sting 0 · _watergun 0
_growl 0 · _jumpkick 0 · _stringshot 0 · _earthquake 0 · _earthquake_terrain 0 ·
_fissure 0 · battle_throw 0 · battle_oak_page 0 · battle_transition 0
```

**第一趟**（补丁刚落地、丝精灵修复前）这一组跑不下来：`battle_turn` 先红在一条
**结构断言**上（`the animation outlived the window`，`frame 28`），见 §4.3；同一趟
的 79 场景里 `battle_move_anim_stringshot` 也红了（§4.4）。两处都判过"真机那一帧
是不是闸门已放行"之后按真机改的，**没有放宽任何阈值**。

### 4.2 全 79 场景（最终源码）

**79/79 全部 pass、`strict_ok=true`、`calibration_ok=true`、`needs_review=[]`**，
唯一的非零像素仍是 `battle_transition_trainer` 的 **2 px**（旧账，落在排除带里，
`diff_pixels` 记 0）。证据 `/tmp/m1036/oracle_all2/report.json`（墙钟 869 s）。

**第一趟（补丁刚落地、丝精灵修复前）不是这样**：`[strict] 1 scene(s) need review:
battle_move_anim_stringshot (0.9062%)` —— 那一趟的 report 留在
`/tmp/m1036/oracle_all/`，是 §4.4 断案的起点；`battle_turn` 那一趟也先红在结构
断言上（§4.3）。

### 4.3 `battle_turn` 的窗口 23 → 24：真机自己的动画就是 29 帧

那条结构断言钉的是"窗口走完正好停在动画最后一帧，再走一帧就结束"，它红了：

* 真机 SCRATCH 的动画 = **29 帧**（M1023 §10 记的"端口 28、真机 29"）；
* 补丁把端口的最后一帧补上了（28 → 29）——正是闸门晚放行的那一帧
  （端口第 28 帧 = 真机 f138）；
* 于是窗口跟着长一帧（23 → 24，端口 5..28 = 真机 f115..f138），**断言不放宽**，
  照 M1023 的先例走。改完 `battle_turn` 与 `bedroom` 一起逐帧 0 px。

### 4.4 `battle_move_anim_stringshot` 348 px：判断 → 真机那一帧**闸门已放行**，端口有一条既有一帧账

`needs_review` 的 bbox 是 `[144,35,208,57]` = 敌箱立绘上那三条丝带（`AnimStringWrap`
每三拍翻一次 `invisible`，三条同相）。本片按作业单要求的顺序先**查真机**：

1. `python3 scripts/move_anim_sweep.py --gateprobe --moves STRING_SHOT … --watch
   02037ED4,02037EDC,02037EE0`（`/tmp/m1036/gate_string/`）给出真机的逐帧计数：

   ```
   frame 129  vtc=0        ← 最后一个被计数的精灵在 f129 内死掉
   frame 130  脚本 ptr 前进 081D14C2 → 081D14D4   ← 闸门在 f130 放行（读的正是 f129 末的 0）
   frame 130/136/142  三次 createsprite（丝带）
   ```

   即真机的三条丝带建在 **130 / 136 / 142**，隐藏段是 **138..140**（与
   `MOVE_ANIM6_*` 的注释一致）。
2. 端口**补丁后（丝精灵修复前）**的丝带建在 **131 / 137 / 143**（`m1035_trace`
   逐帧表），隐藏段 139..141 ⇒ 第 138 帧一侧有丝、一侧没有 = 348 px。**修复后**
   端口与真机同拍：**130 / 136 / 142**（`/tmp/m1036/trace_string_full.tsv`；
   修复前那一份留在 `trace_string_before_threadfix.tsv`）。
3. 差的那一帧**不在闸门上**（闸门两端的语义已经一致），而在**丝精灵自己的寿命**：
   `--monprobe` 的真机 `gSprites` dump（`/tmp/m1036/probe_string/rom/
   STRING_SHOT.sprites.tsv`）里**每一个** `gWebThreadSpriteTemplate` 的 in-use 段
   都是 **42 帧**、`data[0]` 从 **41** 走到 0：

   ```
   slot 36..77  42 帧 d0=41…0      slot 75..116 42 帧      slot 78..119 42 帧
   slot 81..122 42 帧              slot 84..125 42 帧      slot 87..128 42 帧   …（全表 42）
   ```

   而端口的 `Countdown { left: (|dx|<<8)/args[2] }` = 42 让它活了 **43** 帧。
   根因：**真机的精灵在创建帧就跑过一次自己的回调**（`CreateSpriteAndAnimate`
   把 sprite 交给同一帧的 `AnimateSprites`，M1031 §1.5 量过这条），所以真机的
   `data[0]` 在创建帧已经是 41；端口的 `Countdown` 第一拍在创建帧的**下一帧**。
4. 判断：真机第 138 帧**是闸门已放行之后的帧**，端口必须与它逐像素同画；348 px
   的账是"丝精灵多活一帧"这条**既有的**（补丁前被"闸门早一帧"抵消掉了 —— 两个
   错误互相掩盖，M1031 §4.4.2 / M1032 §4.3 记的就是前半条）。
5. 处置：把该模板的倒计时起点减一（真机创建帧自己那一拍），Rust 与 Python 模型
   同时改（`move_animation_differential.py` 两处），并把 `gSprites` dump 的 42 帧
   写进两边的注释。改完 `battle_move_anim_stringshot` **0 px / pass**，`gWebThread-
   SpriteTemplate` 的使用面只有 `Move_STRING_SHOT` 与 `Move_SPIDER_WEB` 两条标签
   ——本片正好在探针数据里（STRING_SHOT）。

---

## 5. 门控（全部在最终源码上重跑）

| 门 | 命令 | 结果 | 证据 |
|---|---|---|---|
| 单测 app | `cargo test -p firered-app --lib` | **1507 passed / 0 failed / 11 ignored**（基线 1507/0/10 + 本片把诊断测试标 `#[ignore]`） | `/tmp/m1036/app_final.log` |
| 单测 data | `cargo test -p firered-data --lib` | **321 passed / 0 failed** | `/tmp/m1036/data_final.log` |
| 四层自检 | `python3 scripts/move_animation_differential.py --selftest` | **四层全 PASS**：第 1 层 `356 moves, frames + SFX identical`（Rust↔模型同步的证据）、第 2 层 30 招对 .s、第 3 层 347 ids、第 4 层 `576 sites implemented, 155 missing / 109 names (111 moves)`（与基线同） | `/tmp/m1036/selftest.log` |
| 4 招差分 | `move_anim_sweep.py --moves ROCK_TOMB,TAIL_WHIP,LOW_KICK,ROLLING_KICK --frames 240` | §3（`sweep/` 与 `sweep2/` 逐值相同） | `/tmp/m1036/sweep2/` |
| oracle 15 | `visual_oracle.py --scenes bedroom,battle_turn,…` | **15/15、逐张 0 px、`strict_ok`** | `/tmp/m1036/oracle15/report.json` |
| oracle 全 79 | `visual_oracle.py` | **79/79 pass、`strict_ok`、`needs_review=[]`**，唯一非零 = `battle_transition_trainer` 2 px（旧账，在排除带内） | `/tmp/m1036/oracle_all2/report.json` |
| 内容回归 | `python3 scripts/content_regression.py --output /tmp/m1036/content` | **37/37 pass**、exit 0 | `/tmp/m1036/content/report.json` |
| 全 356 招 audit | `target/release/firered-app --move-anim-audit …` | §6（247 招的帧数/SE 变动，**没有一招变短**） | `/tmp/m1036/audit_{before,after}.json` |
| **完整电池（21 阶段，父代理复核跑）** | `bash scripts/battery.sh --out /tmp/m1036/battery` | **全部阶段 PASS、29 分 53 秒**；`oracle` 875 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` 289 s / **17/17**（battles 498 / whiteouts 9，只报）、`move_anim` 四层 PASS | 证据 `/tmp/m1036/battery/`，日志 `/tmp/m1036/battery-run.log` |

**构建时间线**：`sweep2` / `oracle_all2` / `content` / `audit_after` / 单测 / 自检
都在**同一份最终源码**上（`move_anim.rs` sha256 `699448c8…`、`move_animation_
differential.py` `012515f7…`、`visual_oracle.py` `6329f40d…`，见
`/tmp/m1036/sha_final.txt`）；`audit_before` 那一趟把两处源码 `git checkout --`
回 HEAD、跑完立刻 `cp` 回来并 `shasum -c` 验过。`--selftest` 排在最后
（M1025 §7.2：它会把 release 二进制打回无 feature 版），所以现在
`target/release/firered-app` 是**无 feature** 的那一份 —— 后续如果要用驱动器跑
真机，脚本会自行重建。

---

## 6. 全 356 招 audit 的变动清单

命令（两趟都跑在 `--profile release` 的 `--move-anim-audit` 上，`before` 那趟把两处
源码回退到 HEAD 再重建）：

```
target/release/firered-app --move-anim-audit /tmp/m1036/audit_before.json   # HEAD
target/release/firered-app --move-anim-audit /tmp/m1036/audit_after.json    # 最终源码
```

| 口径 | 数 |
|---|---|
| 招总数 | 356 |
| **有变动的招** | **247**（帧数 245、只有 SE 帧动的 2：`BUBBLE`、`TWISTER`） |
| 一字不动 | 109 |
| 帧数增减的分布 | `+0:111 · +1:132 · +2:59 · +3:35 · +4:8 · +5:5 · +6:4 · +7:1 · +9:1` |

**两个"只许有预期内"的硬检查**（脚本逐招比 `audit_before`/`audit_after`）：

* **没有一招变短**（`min(Δ) = 0`）—— 闸门只会更晚放行，绝不可能提前；
* **SE 事件的条数一条都没变**，**没有一个 SE 的帧变早、也没有一个 SE 换了 cue**
  （最大位移 +7 帧，`VOLT_TACKLE`）。

外加本片 §4.4 的丝精灵修复：`STRING_SHOT 220 → 223`、`SPIDER_WEB 177 → 178`
（`gWebThreadSpriteTemplate` 只挂这两条标签，DIR 里也查过：`assets/move_anims.json`
的 `StringShotThread`/`SpiderWebThread`）。其余 245 招的每一处位移都是"被计数闸门
放行的命令晚一帧"这一条，逐招可查（`audit_{before,after}.json` 逐招 `frames`+`sfx`）。

**SE 位移最大的几招**（帧数 Δ / 最大 SE 位移）：

| 招 | Δ 帧数 | 最大 SE 位移 |
|---|---:|---:|
| `VOLT_TACKLE` | +9 | +7 |
| `DOUBLE_EDGE` | +7 | +3 |
| `THUNDERBOLT` / `LEECH_LIFE` | +6 | +4 |
| `SKULL_BASH` / `OVERHEAT` | +6 | +3 |
| `THUNDER_SHOCK` / `MEGA_DRAIN` / `GIGA_DRAIN` / `FRUSTRATION` / `ABSORB` | +5 | +3 |

---

## 7. 坑 / 与作业单预期不符

1. **"闸门晚一帧"在工具的两个通路口径上方向相反**（§3）：精灵通路（`--align 1`）
   的冻结数字会"变大"，立绘通路（`--align 0`）变小。总数不是判据，**逐帧表**才是。
2. **两个一帧账会互相掩盖**（§4.4）：端口"闸门早一帧" + "丝精灵多活一帧"合起来
   在 STRING SHOT 上**刚好抵消**，所以那条账在补丁前是隐形的。补丁把闸门摆正，
   它才现形 —— 冻结场景变红时先查真机那一帧的闸门状态，正是为了走这条链。
3. `--selftest` 会把 release 二进制打回无 feature 版（M1025 §7.2），本片把它排在
   所有驱动器之后。
4. mGBA 全程串行：oracle 与 sweep 不并发跑。

---

## 8. 遗留 / 下一批入口

1. **落石自己的抛物线**（M1035 §4）：端口把石头画在落点上（`offset()` 恒 0），
   真机是 `y2 = -52…+11` 的 9 帧弧线 —— ROCK_TOMB 剩下的 318/778/1 305/1 153 px
   与 rom 160/161 的 1 995 px 都是它。
2. **BG3 的滚动在真机是"下一帧上屏"**而端口同帧画：本片没动渲染器；x/y 每帧都在
   翻转的招（`AnimTask_HorizontalShake` 的地形模式等）真做起来时这一条仍是独立
   的一帧差。
3. **`Countdown` 家族的"创建帧那一拍"没有逐支对过真机**：本片只按 `gSprites`
   dump 修了 `gWebThreadSpriteTemplate`（42 帧）；同一个机器还挂在黑烟、火苗、
   岩屑、针叶、气泡、星星、呼吸、吸收球等模板上，它们的寿命断言目前仍是**端口
   自证**（`spawn_end_frame`）。要清这条，需要每支一张真机 `gSprites` dump。
4. `battle_transition_trainer` 那 2 px 旧账与本片无关，仍挂着。
5. 同一族还没量的闸门：`waitbgfadeout/in`、SE 那道闸（M1023 §8.1 的欠条）。

---

## 9. 证据（`/tmp/m1036/`）

| 路径 | 内容 |
|---|---|
| `app_lib_before.txt` | 补丁刚落地时的 69 支红（逐支的断言与报错） |
| `failures.json`、`test_ranges.json` | 上面那份的机器可读版（逐支的失败行号） |
| `sweep/`、`sweep2/` | 4 招差分（补丁后 / 丝精灵修复后的最终源码），含两侧 PNG 与逐帧 `report.json` |
| `oracle15/`、`oracle_all/`、`oracle_all2/`、`oracle_ss/`、`oracle_turn/` | oracle 各趟（`oracle_all` 是丝精灵修复前那一趟，留着做 §4.4 的对照） |
| `probe_string/`、`gate_string/` | STRING_SHOT 的真机 `gSprites` 逐帧 dump 与 `--gateprobe` 逐帧闸门表 |
| `trace_string_full.tsv` / `trace_string_before_threadfix.tsv` | 端口 STRING_SHOT 的逐帧时间线（`m1035_trace` 的输出；最终源码 / §4.4 修复前） |
| `audit_before.json` / `audit_after.json` | §6 的全 356 招 audit 两端 |
| `content/`、`selftest.log`、`app_final.log`、`data_final.log` | 其余门控 |

**没有**提交、**没有** push；**没有**跑 `scripts/battery.sh`；**没有**跑 `cargo fmt`；
mGBA 全程串行；没有碰 `.kimi-code/local.toml` / `save.json` / `playthrough*`。
