# M765 — 给刚对齐的前期场景补真输入验收（内容回归 24 → 27 条）

M764 之后前期 scope 的账平了（34 张图、没有缺的脚本）。这一步换到**验收**上：M762–M764
三轮新对齐的三个场景此前只有单元测试，内容回归（真输入、真按键、走调试协议）一条都没
覆盖。这一轮给它们各补一条用例。

## 一、三条新用例

| 用例 | 起点 | 断言 |
|---|---|---|
| `bedroom-pc-flickers-on-and-opens-the-storage` | 卧室 2F (1,2) 朝上 | 按 A 后：`mode` 从对话走到 `pc`、框里出现 "booted up"、存储屏吃掉场地；B（「Continue BOX?」）→ Down + A（NO）→ 关机链跑完、`mode` 回到 `overworld` |
| `school-blackboard-grid-menu` | 常磐学校 (5,2) 朝上 | `mchoice` 起来且 `rows == 6`、光标 0；Right → 1、Down → 4（三列一行）；A 在 FRZ 上读出 "frozen" 那段、列表再回来；B 取消、`mchoice` 消失 |
| `berry-crush-rankings-screen` | 华蓝 5 号民居 (3,2) 朝上 | `mode` 变成 `berry`（新加的那个 mode）、A 关掉、脚本收场回到 `overworld` |

端口的唯一改动是给调试状态加了一个 mode：`berry_rankings` 起来时 `mode == "berry"`，
否则驱动脚本看不见"屏幕上有一张榜"（`pc_menu` 早就有了 `"pc"`）。

## 二、写这三条时撞到的两件事（值得记）

1. **`multichoice` 与框共存的场景不能用 `interact()`**：黑板的"读哪一条"框在格子菜单
   起来时**还挂着**，而 `multichoice` 按端口的设计也报 `mode == "dialog"`——所以
   `interact()`（它等到"控制权还回来"才返回）会一直等下去并报
   `interaction did not return control`。驱动这种场景要用 `dtext` + `g.tap("a")` 自己
   翻页，把"格子还在不在"当相位判断，而不是交给 `interact`。
2. **答完菜单要等它自己那一帧**：按 A 选 FRZ 之后，`mchoice` 在同一帧还可能读得到；
   如果循环的第一件事就是"看到 mchoice 就 break"，会把说明文整段漏掉。先等
   `mchoice` 消失，再翻页等它回来。

这两条都写在用例注释里了——它们是"菜单 + 框"这类场景的通用坑。

## 三、电池

- `cargo test -p firered-app --lib`：**1211 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**27/27**（原 24 条全过，三条新的也一次到位——除了上面那两个坑）
- 通流程回归：**11/11**
- 审计三件套不变（本轮没动语料/资产）。
