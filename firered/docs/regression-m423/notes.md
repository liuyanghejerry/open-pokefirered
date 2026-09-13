# M423 — 对手一侧的送出：`battle_sendout` 1112px → **0px**

M422 的 `battle_sendout` 场景只剩右上角 `[160,14,198,72]`（ROM 已是送出的 SQUIRTLE、
我们还是训练家立绘）。本轮把那一段补上，场景归零。

## 实现

1. **第二条消息**：翻页问候后先播对手那条
   `sText_Trainer1SentOutPkmn`（battle_message.c:391）——
   `"{class} {name} sent\nout {mon}!"`，即我们的
   `trainer_name`（"RIVAL AAAAAAA"）+ ` sent` / `out SQUIRTLE!`；
   它打完再等 `SEND_OUT_LEAD` 帧，对手的投球才开始（与 `Go! <宝可梦>!` 同一套节奏）。
2. **立绘退场**：对手立绘在它的投球开始时以 2 px/帧向右滑出
   （`SpriteCB_TrainerSlideOut` 的镜像），`SEND_OUT_TRAINER_OUT` 帧后离屏。
3. **对手的球**：镜像抛物线——举手处 (180,60) → 落点 (172,111)，纵向 `p²` 加速。
4. **实体化**：对手的宝可梦同样从粉色剪影（`mix_silhouette`）混到本色，10 帧。
5. **白闪**：两侧任一次爆闪都会点亮 6 帧（同一段代码）。
6. **血条框按边各滑各的**：`box_entry`（我方）与新的 `foe_box_entry`（对手）；
   对手的在对手投球的 `SEND_OUT_BOX_IN` 帧起滑。野生战没有对手的投球
   （`is_trainer` 为假），对手的框改与我方同时滑入；Safari 战两边都不投球，
   仍按问候翻页即进菜单处理。
7. 调试状态新增 `battle.foe_sendout`，与 `battle.sendout` 对齐便于驱动定位。

## 验证

| 场景 | 结果 |
|---|---|
| **battle_sendout** | **1112px → 0px** |
| 其余八场景 | 0 / 0 / 0 / 0 / 0 / 4 / 0 / 0 —— 无回归 |
| `cargo test` | 683 全绿（app 530 + data 153；golden trace 因状态 schema 变更重生成） |
| 内容回归 / playthrough | 见 report（流程改动后重跑） |

测试侧调整：`skip_sendout` / `settle_intro` 的循环覆盖两次投球；血条框滑入测试拆成
"对手的 115px@5px/帧"与"我方在自己的投球时才起滑"两段；队伍球条的测试走到我方投球
再检查淡出（球条随我方的投出而退场）。

证据：`report.json`、`compare_sendout.png`（三联）、两张整帧。
