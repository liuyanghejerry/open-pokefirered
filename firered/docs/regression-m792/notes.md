# M792 — 圣安奴号离港：`fadenewbgm` 与离港过场

## 一、缺口是怎么找到的

M791 之后把「每张图的 `<Map>_MapScripts::`」逐条过了一遍，唯一一条**前期**的
非可跑 map script 是：

```
SSAnne_Exterior_OnFrame -> command fadenewbgm
```

也就是拿到秘技 01 之后**船离港**的那段过场（`SSAnne_Exterior/scripts.inc:9-31`：
`fadenewbgm MUS_SURF` → `delay 50` → `special DoSSAnneDepartureCutscene` →
`waitstate` → `removeobject LOCALID_SS_ANNE` → 玩家往北走九格 →
`setvar VAR_MAP_SCENE_VERMILION_CITY, 2` → `warp` 回枯叶港）。缺的正是
`fadenewbgm` 这条**指令**，于是整条 OnFrame 跑不了。

## 二、原作（照抄用）

- `ScrCmd_fadenewbgm`（src/scrcmd.c:947-954）→ `Overworld_ChangeMusicTo`
  （src/overworld.c:1096-1101）：**只有当前曲子与目标不同**才
  `FadeOutAndPlayNewMapMusic(music, 8)`；不阻塞。
- `DoSSAnneDepartureCutscene`（src/ss_anne.c:82-158）：
  `PlaySE(SE_SS_ANNE_HORN)` + 任务 `data[0] = 50`；50 帧后上尾迹 sprite，
  之后船体每帧 `x2 = -(data[2] / 5)`（1 px / 5 帧）、每 70 帧冒一股白烟；
  `x + x2 < -120` 时第二声汽笛并进收尾（40 帧），然后
  `ScriptContext_Enable()` 把脚本的 `waitstate` 放行。尾迹是 16x32 两帧
  （`FRAME(0,12)/FRAME(8,12)/JUMP(0)`），白烟 16x16 四帧（10/20/20/30 后 END）；
  两者都用地图 tileset 的 **OBJ palette 10**（`oam.paletteNum = 10`）。

## 三、端口改了什么

| 位置 | 内容 |
|---|---|
| 资产 | `assets/ss_anne/{wake,smoke}.{bin,pal}`（convert.py 的 `extract_ss_anne` + `write_ss_anne_gen`），`ss_anne_gen.rs` 出 `WAKE_TILES/WAKE_PALETTE/SMOKE_TILES/SMOKE_PALETTE` |
| 指令 | `fadenewbgm`：与当前 BGM 比较（`SfxBus` 新增 `current_bgm()`）、不同才 `fade_music(32,false)` + `bgm(id)`，不阻塞 |
| special | `DoSSAnneDepartureCutscene` → 新状态 `SsAnneDeparture`（50 帧停、slide 时钟、白烟年龄表、尾迹台阶）+ 新等待 `ScriptWait::SsAnne`（任务结束才放行脚本） |
| 画面 | 船体对象按 `x2` 左移（改写它自己的 px）；尾迹画在 `船体屏幕 x + 80`、y=109，白烟 `+49`、y=78（与治疗特效同一套屏幕坐标画法） |

范围说明：`boat_px` 是 `Option<f32>`——没有船体 sprite 的地图用「slide ≥ 1100」
（同一段 220 px）兜底，过场不会因此提前结束。

## 四、电池

- app lib **1224 passed / 0 failed / 5 ignored**（+1 新用例）
- data lib **306 passed**；内容回归 **30/30**（+1：离港过场）；通流程回归 **13/13**（500.7 s）
- 审计：`object scripts 1233 runnable（146 supported commands）`、
  **map scripts 183 runnable（182 → 183，少的正是这条 `fadenewbgm`）**、
  非可跑 gap 17 条、story_text 0 problems、校准 4/4

## 五、留着的差距

1. ~~这条过场还没有「真实按键」的端到端场景~~ —— **已补**：内容回归新增
   `ss-anne-departs-after-hm01`（30/30）：装好 `FLAG_GOT_HM01` +
   `VAR_MAP_SCENE_VERMILION_CITY = 1`、落在甲板 (33,6)，过场自己跑完（50 + 1100
   + 40 帧）、`removeobject` 让船消失、玩家被自己的 `warp` 送回枯叶港 (23,34)，
   再验证港口那一格答的是 `The ship set sail.`（var 3 的海鸥号分支）而不是船票闸。
   这一步**不进通流程**：徽章链按既定口径停在第二枚，过场的验收由内容回归承担。
2. 尾迹/白烟的调色板取的是 PNG 自带的那份（= 地图 OBJ bank 10 的副本），端口没有
   单独提取 tileset 的 OBJ 调色板；逐像素对照要等有 ROM savestate 时再核。
