# M675 — 命名屏：光标按下的挤压动画与「满名自动走到 OK」

按键时原作的光标 sprite 会挤压一下，名字打满后还会自己走到 OK 按钮 —— 两个
都在前期剧情（起名）里每局都会看到。

## 一、挤压动画（`sAnims_Cursor`，src/naming_screen.c:2342-2366）

```c
static const union AnimCmd sAnim_Loop[]       = { ANIMCMD_FRAME(0, 1), ANIMCMD_JUMP(0) };
static const union AnimCmd sAnim_CursorSquish[] = { ANIMCMD_FRAME(4, 8), ANIMCMD_FRAME(8, 8), ANIMCMD_END };
```

三张 cursor 贴图（`cursor.png` / `cursor_squished.png` / `cursor_filled.png`，
各 16x24）在 ROM 里是**背靠背装载**的，所以 tileOffset 4 / 8 指的就是后两张的
开头：

- `GFXTAG_CURSOR`（0x80 字节 = 16x16）= `cursor.png` 的前 16x16 = 空心方框；
- `GFXTAG_CURSOR_SQUISHED` = 压扁的方框（内部填 2 号色的 "o"）；
- `GFXTAG_CURSOR_FILLED` = 同样大小但内部填满。

`KeyboardKeyHandler_Character`（:1495）每次按到字键都 `SquishCursor()`，动画
结束（`animEnded`）后 `SpriteCB_Cursor` 回到 `sAnim_Loop`。

## 二、满名自动走到 OK（`STATE_MOVE_TO_OK_BUTTON`）

`AddTextCharacter` 返回 textFull 时（名字满了）：
`SetInputState(DISABLED); state = STATE_MOVE_TO_OK_BUTTON`。
`MainState_MoveToOKButton`（:680）等 `IsCursorAnimFinished()`，然后
`MoveCursorToOKButton()` = `SetCursorPos(GetColumnCount(), 2)` —— 光标落到
按钮列最下面那颗 OK，再 `SetInputState(ENABLED)`。

端口实现为 `move_to_ok`：输入全屏蔽，等 16 帧动画走完，把光标放到
`(column_count, BUTTON_OK)`。

## 三、驱动脚本

七个 A 之后光标已经在 OK 上了，所以 `frlg.py` 的 `m01_boot`/`end_name_entry`
与 `visual_oracle.py` 的三处 intro 驱动都改成：

```
press_sequence(["a"] * 7)   # 打满并触发自动走位
step(30)                    # 等挤压动画
press_sequence(["a"])       # 在 OK 上确认
```

## 四、测试

新增 `a_full_name_squishes_the_cursor_onto_ok`：七次按键各自起动画、第 16 帧
落回空心方框、同一帧光标出现在 `(column_count, BUTTON_OK)`；`box_name_entry_keyboard`
补上「满名后要先等动画」这一步。整包 1142 通过。

## 五、真机对照（挤压的形）

`naming_screen.ss1` 载入后 tap A，每 2 帧截一帧；端口侧驱动到同一屏、按一次 A
后连拍。把光标格 (30..48, 78..98) 的**形状**（与键格底色不同的像素位图）取出
比较，忽略闪烁调色板带来的明暗差异：

| 阶段 | 真机帧 | 端口帧 |
|---|---|---|
| 压扁（`cursor_squished`） | 4 张（8 帧） | 7 帧 |
| 填满（`cursor_filled`） | 4 张（8 帧） | 8 帧 |
| 回到空心（`cursor`） | 之后全部 | 之后全部 |

形状 id 两边一致；逐像素（含闪烁亮度）最小差 0 px。
