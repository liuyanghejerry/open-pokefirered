# M856 — CRY 那一拍"比真机早 5 帧"的那 5 帧

## 缺口

M851 记下、M851-B 复量、一直没查清的那条：标题屏上按 A → `TITLESCREENSCENE_CRY` →
叫喊 + 90 帧 + 淡到白。从按键到"第一格白"：真机 **99 帧**（no_save 层：按键标签 1750、
第一格 1849）、端口 **94 帧**（1844）、源码直读 92-93。差的那 5 帧在哪儿？

## 一、逐帧账：内存探针（`tools/mgba/cry_probe.lua`）

照 M855 的探针形状写的，逐帧 dump：`gTasks[]` 里 `Task_TitleScreenMain` 那条的
`func`/`data[0..3]`（`data[0]` 场景号、`data[1]` tState、`data[2]` CRY 的计数器）、
`gSprites` 里斩击那条、`gMain.vblankCounter2`。`gTasks` 是 **COMMON_DATA、在 IWRAM**
（src/task.c:7；M855 的 `gMain` 也在那儿），按"16 条 0x28 字节、+0 是 ROM 回调、
+4 是 0/1"扫出来 = **0x03005090**；主任务先按 `data[0] == 3`（RUN）认一次，之后按
回调指针跟踪。

真机（`M856_MODE=dump M856_FROM=1740 M856_FRAMES=130 M856_TAP=1750`）：

| 扫描帧 | 场景 / tState / data[2] | 说明 |
|---|---|---|
| 1750 | 3 / 1 / 0 | 驱动 `tap A` 那一帧（游戏还没看见） |
| **1751** | **5（CRY）/ 0 / 0** | `JOY_NEW` 被看见、`SetTitleScreenScene(CRY)` |
| 1752 | 5 / 1 / 0 | case 0：`PlayCry_Normal` + `DeactivateSlashSprite` |
| 1753..1847 | 5 / 1 / 1..90 | case 1 数 `data[2]` |
| **1848** | 5 / **2** / 90 | 数满 → `BeginNormalPaletteFade(…, 0, 0, 16, RGB_WHITE)` |
| **1849** | 5 / 2 / 90 | 第一格白（no_save 层量到的 `rom_first_step`） |

**那 5 帧就在 1753..1847 这一段里**：这一段有 **95 个扫描帧**，而 `data[2]` 只涨了
**90** 次 —— 数一下没涨的帧：**1765、1784、1803、1822、1841**，间隔清一色 19。
就是 M855 查出来的那件事：ROM 每隔 ~19 个扫描帧空掉一帧（那一帧里精灵回调没跑、
整个画面重复）。**这 5 帧是 ROM 自己的帧节奏，不是端口少走的路**。

端口侧（临时的逐帧打印，一条不留在提交里）：

| 帧（`--boot` 的标号） | 端口 |
|---|---|
| 1751 | 建 `CryScene`（`is_just_pressed(A)` 也是这一帧 —— `--boot-input` 的排班与 ROM 的 `JOY_NEW` 同相） |
| 1752 | case 0（叫喊 + 停斩击） |
| 1753..1842 | case 1 数 90 帧 |
| 1843 | 起白淡出 |
| 1844 | 第一格白 |

**逐格对得上**：两边都是"按键 +1 看见、+2 进 case 0、+92 起淡出、+93 第一格白"
（端口 94 = 93 + 按键那一帧），真机多出来的正好是它在这段空掉的 5 帧 + 没有任何别的。
源码直读的 92-93 是把"按键被看见"那一帧算漏了（驱动 `tap` 与游戏 `JOY_NEW` 差 1 帧，
两边都有）。

**结论：端口不用改**（`title.rs` 这一轮一行都没动）。M851 的怀疑（按键晚看见 / `gPaletteFade`
起跳不落像素 / 斩击停用多花几帧 / 任务优先级）逐条排除：按键相位两边一致；`gPaletteFade`
起跳那一帧确实只 apply 系数 0（看不见），但那一步端口也有；斩击在 1752 就停在 `sState 2`
（端口同一帧）；任务优先级只影响"谁先看到"，不影响帧数。

## 二、`main_menu_compare.py` 的 no_save 层：从报表收紧成门控

原来只报 `rom_first_step`/`ours_first_step`/`port_early_by_exact`，现在：

1. 在 `NOSAVE_BURST = (1838, 1872)` 上给两边各抓一段**逐帧连拍**（ROM 一发 `wait 0;shot`
   连拍、端口一帧一次 CLI），量出**每一格**（`FADE_STEPS` 八格）第一次出现的帧 ——
   栅格只能量到 ±1，门控要逐帧。
2. **扣掉 ROM 在这段里空掉的帧**：白淡出爬升段里每一格停两帧是铁的，出现三帧就是多
   出来的一帧（实测 **1858** 那一格），用 `dominant()` 找出来；起跳之前空掉的那几帧
   则由 `NOSAVE_STEP_OFFSET` 常数吸收。
3. 门控两条：
   * **工作帧上逐格同帧** —— 扣掉空帧之后，两边的八格都落在 0/2/4/6/8/10/12/14
     （实测 `work_steps` 两边完全相同，差 0）；
   * **起跳那一格的扫描标号差 = 固定偏移 `NOSAVE_STEP_OFFSET = -5`** —— 那 5 帧就是
     按键到淡出之间 ROM 空掉的帧数（1753..1847 里 5 个，加爬升段里的 1 个，后面的
     格子就是 -6；脚本里把整条 offsets 也报出来）。

实测（2026-09-21）：

| 项 | 数字 |
|---|---|
| 按键标签 / 第一格（ROM / 端口） | 1750 / **1849** : 1750 / **1844** |
| 逐格标号差 | `24..156`: **-5**，`189..255`: **-6**（爬升段里空了一帧） |
| 爬升段里多出来的帧 | **1858** |
| 工作帧上的八格 | 两边都是 0,2,4,6,8,10,12,14 —— **差 0** |

菜单第一帧（`rom_menu_first_grey` 1890 / `ours_menu_first_grey` 1888，差 -2）仍旧**只报**：
那一头差的是端口对 `LoadGameSave` 的固定建模（22/30 帧）与 ROM 那一段实际耗时之间的
差，不是同一个口径，见 notes-m851 的还欠。

## 三、电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1282 passed / 0 failed / 8 ignored**（端口一行没改，基线照旧） |
| `cargo test -p firered-data --lib` | **311 passed** |
| `python3 scripts/boot_compare.py --output /tmp/m856b-boot` | verdict: **pass**（54 帧全 0） |
| `python3 scripts/title_compare.py --output /tmp/m856b-title` | verdict: **pass**（startup 0；restart 最坏 0、replay 全 0；settled_frames 门控过） |
| `python3 scripts/main_menu_compare.py --output /tmp/m856b-menu --rom-sav /private/tmp/m851b/rom.sav` | verdict: **pass**（menu 两态各 0；**no_save 层门控过**：工作帧八格差 0、起跳偏移 -5、爬升段空帧 1858；handover 0） |
| `python3 scripts/content_regression.py` | **37/37 pass** |
| `python3 scripts/playthrough_frlg.py --output /tmp/m856b-playthrough` | **pass**（13/13 里程碑、467 场战斗、6 次白屏、505.6 s） |

## 四、还欠的 / 不确定

* **no_save 层的门控带一个固定偏移**：-5 是"按键到淡出之间 ROM 空掉的帧数"，它由 ROM
  的帧节奏决定，`--rom-sav` 那条路可复现（探针量了两次、栅格与逐帧两种口径一致），
  但**换一条 ROM 路径（比如带存档那条）时这个数要重量**。脚本里它是常数
  `NOSAVE_STEP_OFFSET`，report 里同时给出逐格的 offsets，方便核对。
* **斩击那条精灵没在探针里认出来**（`gSprites` 里它的 `data[0..2]` 与我的过滤条件撞到
  了别的精灵，dump 里是 0/0/0）。它对这 5 帧没有影响 —— 帧账已经闭合（95 = 90 + 5），
  但探针那一栏现在没意义，要查斩击得另配签名。
* **菜单第一帧那一头（-2）**还是只报不门控，理由见上。
* `title_compare.py` 的 settled / settled_frames 两档没动（M855 的事）。
