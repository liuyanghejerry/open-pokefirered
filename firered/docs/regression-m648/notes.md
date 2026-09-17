# M648 — 宝可梦中心室内进 oracle（第 34 个场景，0 px），并纠正上轮"21k px"的误判

## 一、新增场景 `pokecenter`

- ROM 侧：从 `viridian.ss1` 走主路到中心门口（每一段都用障碍当对齐锚：台阶停
  row 31、墙停 col 22、地图东缘停 col 41），踩门垫进屋（落点 (7,8)），再走到 (7,4)
  面朝柜台；连拍两张做稳定性检查（这屏没有会动的东西，除了下面那位）。
- 端口侧：`warp ViridianCity_PokemonCenter_1F 7 4` + `face up` + settle。
- 结果：**0 px 通过**（`/tmp/vo-m648b/report.json`）。

## 二、358 px 的残差是原作自己的游走 NPC

量化后的差异落在 (17,52)-(63,71)，逐块看是左侧那位戴帽子的 NPC 位置不同：
原作 `data/maps/ViridianCity_PokemonCenter_1F/map.json` 里那里是
`OBJ_EVENT_GFX_YOUNGSTER` @(2,3) **`MOVEMENT_TYPE_WANDER_AROUND`** —— 两侧随机相位
不同，和 `pallet_outdoor` 的游走 NPC 是同一类。按那个先例加了排除带
（3x3 格 + 精灵自身的 16x32 盒 = `(16, 32, 64, 80)`），场景随即 0 px。

**结论：端口这间屋子的调色板/BG 层本来是对的**，上轮那句"21k px 全差、屋子底图
与真机不同"是误判。

## 三、误判怎么来的（记下来免得再犯）

1. 上轮我是拿**端口探针的帧**（`/tmp/fd/heal_ours_f00.png`，玩家站在机器前、治疗已
   完成、底部有对话框）去比**另一个时刻的真机帧**（`heal_rom_f06`）——相位本来就
   不同，外加裁剪区域还包含对话框；
2. 更关键：oracle 的 `diff_stats` **先把两侧量化到 GBA 的 5 位**再比
   （`quantize5`，scripts 开头就写着"GBA palettes are 5 bits per channel"），而我
   手写 Python 是 8 位裸比 —— 同一对帧，oracle 报 358 px，裸比报 30932 px。
   **以后手头快查也要先量化**，否则会把 dither 级的低位差读成"整屏不同"。

## 四、验证

- oracle 全电池 **34 场景：31 pass + 3 个既有 needs_review**（223 / 371 / 228 px，
  逐像素与上一轮相同）；playthrough **11/11**。
- 场景还留在电池里：`pokecenter` 现在是宝可梦中心室内的基线，M647 恢复动画的球
  之后要和它对齐时，先跑这个场景确认底图没动。
