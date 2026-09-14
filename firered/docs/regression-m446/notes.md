# M446 — 第 10 个 oracle 场景：野外列表屏

把 M444/M445 做的野外 POKéMON 页接成**正式 oracle 场景**——`visual_oracle.py` 的第 10 个
场景 `field_party`：ROM 侧与引擎侧各取一帧，逐像素比。第一次跑就掉出 55.6% 的差异，
顺着它把列表屏的四处实现问题一次性挖了出来。

## 场景怎么建

- **ROM 侧**（`rom_field_party_scene_lines`）：从 `battle_oaks_lab_rival` savestate 走完
  教程战的路 → 90 次 A 把教程战打完（大木会收场）→ `START`（这个存档里菜单光标正落在
  POKéMON 上，因为还没有图鉴）→ A → 野外列表屏，截图 + 30 帧后的稳定帧（0px）。
- **引擎侧**：清空队伍（新增 debug 命令 `reset_party`）→ 传送到大木研究所 →
  `give_pokemon CHARMANDER Lv6 IV31`（ROM 那只就是这个：教程战后 Lv6、22/22、♂）→
  START → ↓ → A → 截图。场景跑完再清一次队伍，后面的战斗场景照旧拿到自己那只。

## 对帧挖出来的四处问题（全部已修）

1. **盒内 tile 的索引 0 是透明的**：窗口 tile 的 nibble 0 不该画，背景要透出来——
   空槽整行、以及每只宝可梦框内大片像素此前都画成了调色板 0 的橄榄绿
   （`blit_slot` 现在跳过 nibble 0）；
2. **血条三行的行序反了**：原作 `DisplayPartyPokemonHPBar` 是「上 1 行取第 2 个色号、
   下 2 行取第 1 个」——即上深下亮；`hp_bar_colours` 的返回顺序与用法都改了；
3. **消息窗根本不是战斗窗口**：原作野外列表屏用的是
   `sDefaultPartyMsgWindowTemplate`（(1,17) 21x2）配 `DrawStdFrameWithCustomTile…`
   画出来的标准窗，实测外框在 (2,130)..(181,157)、两行深色 + 一行浅色 + 白场，
   文字 FONT_NORMAL 印在窗内 (0,2)、灰墨 (99,99,99) + 浅影 (214,214,206)——此前画的是
   战斗风格窗口、字号与位置都不对；
4. **CANCEL 的球被按钮盖住**：球是精灵、应当在窗口之上（画序改了）；顺带补上
   未选中槽图标的内缩（`AnimateSelectedPartyIcon`：左列 up 4px、行 left 4px）。

## 验证

- 新增场景跑通：`field_party` **980px（2.55%）**，其余九场景 0/0/0/0/0/4/0/0/0 ✔
  （校准 3/3）；`cargo test` 712 全绿（app 553 + data 159）。
- 隔离性：场景首尾各清一次队伍，战斗场景不受影响（已复测回 0/0/4/0）——
  中间版本曾把教程战那只污染成 Lv6，是这轮定位到并修掉的。
- 证据 `docs/regression-m446/`：rom/ours 两帧 + `cmp_field_party.png`（ROM / OURS /
  差异热力图三联）。

## 已知余量（980px 的构成）

- **CANCEL 按钮的画法**（约 500px）：ROM 的按钮紫色面积只有我们的一半左右（我们的
  按钮多出一圈实心紫），球的落点也还差几像素——按钮 tilemap 的贴法与调色板要再对；
- **光标槽的图标弹跳**（约 300px）：`SpriteCB_BouncePartyMonIcon` 还没做，ROM 那帧的
  图标正跳在半空；
- 其余零头是消息窗/边框的抗锯齿列。

## 下一刀

把 CANCEL 按钮与图标弹跳对上（预计能把这 2.55% 压到 0.5% 门槛以下），之后回到双打
收尾或选中槽调色板动画。
