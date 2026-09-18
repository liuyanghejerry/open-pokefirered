# M739 — 把"前期范围"写进审计：早期地图的脚本一条都不能缺

目标一直写着"先做前期剧情用到的功能特性"，但审计里没有这条约束：语料的 26 条缺口
散在七之岛与通关后内容里，靠人工看一眼才知道"前期不缺"。这一轮把它变成**每次都会
跑的检查**。

## 一、这一轮做了什么

- `scripts/verify_script_coverage.py`：
  - 新增 `EARLY_MAPS`（34 张：Pallet Town 到华蓝，含沿途道路与室内）；
  - `check()` 里加"早期范围内的脚本必须可执行"的判定：不可执行的、且**没有**被端口
    手写路径覆盖的，直接进 `problems`（审计失败）；
  - 端口手写的例外单独列一张表并**写清理由**（这一轮只有一条：
    `PalletTown_PlayersHouse_2F_EventScript_PC` —— 卧室 PC 走端口自己的字段路径
    M654，语料标签只是搭车；另一条 `Route25_SeaCottage_EventScript_Computer`
    在 game.rs 里已有对应，自动归入手写）；
  - 校准从 3 个注入故障加到 **4 个**：新加的那个把一条早期脚本标成"有缺口"，
    必须被抓住 —— 否则这条新检查等于没接线。
- `public` 输出里多一行：`early-game scripts: none missing (34 maps in scope,
  2 hand-written)`。

## 二、审计结果

- 早期 34 张地图的脚本：**一条不缺**（2 条按手写记录在案）。
- 全语料仍有 26 条缺口，全在中后期/通关后内容（七之岛、联合房间、神秘礼物、
  事件岛、钓鱼尺寸记录、招式删除/教学、四天王的粉丝计数等）。
- 校准备注，`--calibrate`：**4/4 注入故障被抓到**。

## 三、电池

- `verify_script_coverage.py` 通过（`--calibrate` 4/4）。
- `extract_object_scripts.py --check` 通过。
- 本轮只改审计脚本，Rust 侧未动，app 1196 / data 305 / content 23/23 /
  playthrough 11/11 沿用上一轮结果。
