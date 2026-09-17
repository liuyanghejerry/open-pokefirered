# M630 — 命名屏接进 oracle（第 31 个场景），三处对齐：不透明键盘窗 + 深灰字影

M616–M625 把命名屏用手工对比做到 4455 px，但一直没进 oracle（对比要手搓
`/tmp/fd/port_naming.py`）。这一轮先把它变成常驻场景，再顺着量出来的差修掉两块。

## 一、场景怎么来的

- ROM 侧：setup 驱动（`for i in range(146)` 的 A 连打）在性别问题之后会经过命名
  屏；加了 i=60..88（每 2 档）的 `save` 扫掠（`save` 不耗帧，后续 savestate 不受
  影响），探针帧里 **i=64** 起键盘窗（flat blue 9220 px）出现，且输入行还是空的
  ——就取 i=64 做 `naming_screen.ss1`。
- 端口侧：这个场景必须跑在**自己的 server 的第一次 new game** 上——命名屏只在名字
  还空着时挂进来（`page == n && player_name.is_empty()`），所以不能先跑
  `m01_boot`（它会把玩家命名掉）。走到性别问题后按 A 回答，键盘窗就起来了；随后
  抓 32 帧（光标闪烁一轮）交给相位对齐。

## 二、量出来的三处

真机帧（i64）与端口首帧：**4265 px → 773 px（2.0%）**。

1. **键盘窗是不透明的**（4265 → 1845）：原作把键盘窗画在 window 层
   （`PrintKeyboardKeys`：`FillWindowPixelBuffer` + 行字符串），所以窗沿和字母
   都不和背景混；端口原来把 `keyboard_1/2` 两层各按 8/16 混（`BLDALPHA`），窗沿
   于是变成了混合色 ✗。改成：混层照旧（那是翻页动画的底），但**激活页的键盘带
   （x 17..182、y 75..150）从该页美术不透明地贴一遍**——`keyboard_1.bin` 里的
   窗沿像素 (99,140,165)/(156,206,231)/(181,222,247)/(74,115,140) 与真机逐值
   相同。
2. **键盘字母的影是深灰**（1845 → 1404 → 773）：`sKeyboardTextColors` 是
   `{…, TEXT_COLOR_WHITE, TEXT_COLOR_DARK_GRAY}` —— 白墨 + **(99,99,99)** 影，
   端口原来用对话框那套 (214,214,206) 浅灰影 ✗，每个字母右边多一列 ✗。
3. 剩下的 773 px：顶部条 531（"↔MOVE ⒶOK ⒷBACK" 的图标/字距）、键光标约 150
   （`SpriteCB_Cursor` 的闪烁是 48 帧周期、颜色 0..16 渐变，端口还是静态半透明）、
   右侧按钮约 90。

## 三、端口改了什么

- `NameEntry::draw`：激活页键盘带不透明贴图（保留两层 8/16 混层做翻页底），
  键面字母照旧按 `sPageColumnXPos` 列印在带上，影色改 (99,99,99)。
- oracle：新增第 31 个场景 `naming_screen`（`ANIMATED_SCENES`、自己的 server）；
  setup 扫描留在 i=60..88，`naming_screen.ss1` 固定在 i=64。

## 四、回归

- `cargo test -p firered-app`：**1110 通过 / 0 失败 / 5 忽略**。
- oracle 新增第 31 个场景 `naming_screen`：**4265 → 773 px（2.0%）**，本轮余下的
  三项（顶部条 531、键光标约 150、右侧按钮约 90）都在场景里看得见，不再是"手工
  对比过的印象"。
- 全电池（`--strict`）：**31 场景 28 pass**；`needs_review` 三个 = 两个既有
  （`battle_move_anim` 223、`battle_move_anim_growl` 371）+ 新的 `naming_screen`
  773（这是它现在的真实成绩，留着当下一轮的靶子）。
- `content_regression.py`：**23/23 通过**。
- `playthrough_frlg.py`：**11/11 里程碑通过**（553 场战斗，497 s）。

## 五、下一轮

- 命名屏：顶部条 531 px（keypad 图标与 FONT_SMALL 的字距）、键光标的闪烁
  （`SpriteCB_Cursor`：48 帧周期、颜色 0..16 的渐变）、右侧按钮 90 px。
- `starter_yesno` 残 20 px；地图名横幅的滑动相位真机帧。
