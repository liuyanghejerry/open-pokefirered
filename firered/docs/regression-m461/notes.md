# M461 — 队伍页消息窗的圆角：field_party 57→53px、菜单 32→28px

M460 把队伍页的等级改成 `{LV_2}` 连字之后，剩下的零头集中在两处：**CANCEL 按钮**
（x184..239、y136..152 那一块）和**消息窗的四个角**。

## 消息窗的角（已修）

ROM 的"标准窗框"（`DrawStdFrameWithCustomTileAndPalette`）四角是**切掉的**——逐点量：

| 位置 | ROM | 我们（修前） |
|---|---|---|
| (2,130)、(181,130)、(2,157)、(181,157) | 页面底色（(33,107,99) / (74,173,165)） | 窗框深色 (99,115,123) |
| (2,131)、(181,131) | 窗框深色 ✓ | 窗框深色 ✓ |

即**只有最外角那一个像素**是背景。`draw_message_window` 改成跳过四个角像素后：
`field_party` **57 → 53px**、`field_party_menu` **32 → 28px**。

## CANCEL 按钮的零头（记档）

剩下的 `field_party` 53px 的 bbox 恰是按钮自己的矩形 (184,136)..(239,152)。逐点对拍
（把 `cancel_button.bin` 的表项 + `bg_tiles` 的像素按 bank 1 调色板展开，与 ROM 帧逐像素比）
发现：**图案一模一样，但整体差 1 像素**——例如按钮最右一列（tile 12）行 0：

```
ours: D D D t t t t t
rom : D D t t t t t t      （D=深色，t=页面青）
```

试着把按钮原点 ±1 像素：+1 → 70px、-1 → 182px，**都更差**，说明不是整块平移；而按钮
**左半边**（球 + 胶囊左端）在原点 (184,136) 上是吻合的。怀疑是 `CopyToBgTilemapBufferRect_
ChangePalette(1, sCancelButton_Tilemap, 23, 18, 7, 2, 17)` 之后 **BG1 的滚动量**不是 8 的
整数倍（页面的 BG0 不动、只有覆盖层 BG1 动），或按钮窗口（`sCancelButtonWindowTemplate`：
bg 0、(24,17) 6x2）在 BG0 上盖出的底色条纹相位与我们不同。下一轮继续。

## 电池

`cargo test` 725 全绿；十五场景全部 pass（两个队伍场景数值下降）、校准 3/3、
内容回归 11/11、playthrough m01–m05。
