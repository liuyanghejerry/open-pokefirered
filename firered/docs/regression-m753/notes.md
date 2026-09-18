# M753 — 博物馆向导：核过了，保留手写（不改）

M750 那张表里剩下的分支，先核最容易的一条：常磐市博物馆门口的向导。

## 核对

- 原作 `PewterCity_EventScript_MuseumGuide`（data/maps/PewterCity/scripts.inc:431-449）：
  `msgbox …DidYouCheckOutMuseum, MSGBOX_YESNO` → YES 走 `…CheckedOutMuseum`
  （"Weren't those fossils from MT. MOON amazing?"），NO 走 `…ReallyYouHaveToGo`
  + `playbgm MUS_FOLLOW_ME` + **按 `VAR_FACING` 选四条引路**（North/South/West/East）
  + `…ThisIsTheMuseum` + 向导退场的 `applymovement` + `fadedefaultbgm`。
- 端口的 `PewterCity_EventScript_MuseumGuide` 分支：同样的 YES/NO，同样的两句台词，
  NO 走 `pending_choice = MuseumGuide` → 自己那套 `CutsceneStep` 引路（M560），
  并有测试 `museum_guide_and_the_old_amber` 钉住"两人一起走、向导最后回馆、他的对象旗标置位"。

## 结论：保留

台词逐字对得上，走位由端口的过场机制播放且**有自己的测试覆盖**；把它换成执行器只是
换实现，不会带来可见差异（还会丢掉那四条按朝向分支的现成覆盖），所以这一条**记录为
"核过、保留"**，不动代码。

## 剩下待核（同一判据）

Oak 的四个助手、教学老人、妈妈、比尔、24 号道路火箭队 —— 逐条比"执行器能不能整条跑 +
手写版有没有少做原作的事"，结论同样记进 docs。

（电池沿用上一轮：app 1204 / data 305 / content 24/24 / playthrough 11/11；本轮无代码改动。）
