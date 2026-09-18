# M692 — Pewter 博物馆的化石画框（一条 `special` + 两件原作图）

华蓝市博物馆一层那两块化石，端口此前只会打出台词 —— 原作是**画框**：
`OpenMuseumFossilPic` 把化石的 64×64 图放进一只 8×8 tile 的窗口
（src/script_menu.c:1151-1177），`CloseMuseumFossilPic` 再收回去（:1179-1186）。
这是 M688 那张依赖表里「一条 special 解锁一段可见内容」的又一例，而且是前期地图。

## 一、素材（新的一族）

画框用的**不是**宝可梦的战斗图，而是 `graphics/script_menu/aerodactyl_fossil.png`
与 `kabutops_fossil.png`（各 64×64，4bpp，自带 16 色板）。转换器新增
`extract_museum_fossil_pics` + `write_script_menu_gen`：

```
assets/script_menu/aerodactyl_fossil.bin   2048 B（64×64 4bpp）
assets/script_menu/kabutops_fossil.bin     2048 B
assets/script_menu/fossil_pal.bin          96 B（2×16 色，按窗口框那套 5→8 位展开）
crates/firered-data/src/script_menu_gen.rs 生成的常量子模块
```

## 二、运行时

- `special OpenMuseumFossilPic`：`VAR_0x8004` 指的物种（SPECIES_AERODACTYL /
  SPECIES_KABUTOPS）决定用哪张图，`VAR_0x8005`/`VAR_0x8006` 是窗口的格坐标；
  不是这两只就什么都不做（原作返回 FALSE）。
- `special CloseMuseumFossilPic`：收框。
- 渲染：`field_fossil_pic` 与 `showmonpic` 的 `field_mon_pic` 并排，同一种
  8×8 窗口（`draw_user_window`）+ 同一套 hatch 位图缩放；新写一个
  `blit_hatch_4bpp`（4bpp 图 + 自己的 16 色板，索引 0 透明）——原来的
  `blit_hatch_mon` 吃的是展开后的 RGBA。

脚本本身一行没改（`lockall` → 三个 `setvar` → 两个 special → `msgbox` →
`releaseall`），两个化石都是 bg event，所以按 A 就直接由执行器跑。

## 三、测试

`game::tests::the_museum_fossil_runs_the_roms_picture_box`：

- 站 (4,5) 面朝上（化石在 (4,4)）按 A → `field_fossil_pic ==
  Some(("AERODACTYL", 10, 3))`（脚本自己的坐标）；
- 台词是原作那句（"AERODACTYL Fossil…"）；
- **画面**：画一帧，窗口内（(40,40) 起 64×64）非白像素 > 500 —— 图确实画上去了；
- 翻页把框收回去，脚本收尾。

覆盖率：trigger 466 → **468** runnable（两块化石），object 1218 / map 178 不变。

电池：`firered-app --lib` **1155 通过**（+1）、`firered-data` 285、视觉 oracle
41/41（strict）、content regression 23/23、playthrough 11/11。

## 下一块

`special ListMenu`（西尔佛电梯 + 华蓝徽章大叔 + Day Care 一族）——M691 留下的那个。
