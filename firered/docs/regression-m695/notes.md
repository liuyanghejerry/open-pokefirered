# M695 — 打赢训练家时对手立绘滑回来（`trainerslidein`）

M693 把训练家战的胜利三页搬回战斗内，但原作那三页之间还有一条命令：

```
		printstring STRINGID_PLAYERDEFEATEDTRAINER1
		trainerslidein BS_ATTACKER      <- 立绘滑回来（本轮的补课）
		waitstate
		printstring STRINGID_TRAINER1LOSETEXT
```

`Cmd_trainerslidein`（src/battle_script_commands.c:5045-5055）→
`OpponentHandleTrainerSlide`（src/battle_controller_opponent.c:1151-1179）：

- 立绘精灵**重建在同一个 battler 坐标**（x = 176，y = (8 - size) * 4 + 40），
- `x2 = 96`、`data[0] = -2` → 每帧 -2 px、**48 帧**走回 `x2 = 0`，
- 停下后（`SpriteCB_TrainerSlideIn` 的 `x2 == 0`，src/battle_gfx_sfx_util.c:161-169）
  就留在屏上，陪完后面的台词。

对照开场那次滑入（`OpponentHandleDrawTrainerPic`，:1121-1149）：`x2 = -240`、
`data[0] = +2` —— 240 帧从左边滑进来，端口 M412/M413 早就实现了；这回是它的
镜像（96 px 从右边滑回来，48 帧）。

## 实现

- `Battle.win_slide: Option<u32>` = **已经滑过的帧数**（不是绝对帧号：`Battle.frame`
  只在 HP 滚动时走，不能拿来当时间轴 —— 第一版就是这么写错的）。
- 在 M693 那个 `Step::End` 的插入点：`self.win_slide = Some(0)`。
- `update` 里与其它时间轴并列每帧 +1（封顶 48）。
- 绘制：立绘的 `x2` 在滑窗期间按 `(96 - 2 * elapsed).max(0)` 算，落地后一直是 0；
  `portrait` 的取值也从「只在 Intro」放宽到「Intro 或滑窗期间」。

## 测试

`battle::tests::the_trainer_slides_back_in_for_the_win`：直接用 M693 那条路
（`Step::End(Won)` 插页）进滑窗，然后

- 滑动开始的当帧：立绘按 `x2 = 96` 算的位置（`TRAINER_PIC_X + 96`）**屏上一个
  像素都没有**；
- 48 帧后：`win_slide == Some(48)`，且立绘的**原始不透明像素**有一百多个落在
  battler 坐标上（逐像素比对颜色，和开场那条用例同一套检查）；
- 再走 40 帧：仍在原地（陪台词）。

电池：`firered-app --lib` **1158 通过**（+1）、`firered-data` 285、视觉 oracle
41/41（strict）、content regression 23/23、playthrough 11/11。

## 留作后续

- 行动菜单的**开场立绘退场**（`trainerslideout` 那半，端口已经按 t 算过）；
- 双打那条自己的收尾；
- 野生胜利的**经验脚本**（战斗内经验条 + 升级提示）—— 仍是最大的一块。
