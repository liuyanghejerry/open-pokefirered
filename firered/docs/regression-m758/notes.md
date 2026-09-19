# M758 — 帕莱特镇的招牌小姐：她把守的那格不是"开过菜单就武装"

前期最早的一段过场（玩家出门右拐就撞上）原来有半个手写镜像，这一轮把它交回地图自己的
OnTransition。

## 一、原作怎么排的

`PalletTown_OnTransition`（PalletTown/scripts.inc:10-35）：

```
setworldmapflag FLAG_WORLD_MAP_PALLET_TOWN
call_if_set FLAG_PALLET_LADY_NOT_BLOCKING_SIGN, …_TryReadySignLady
call_if_eq VAR_MAP_SCENE_PALLET_TOWN_SIGN_LADY, 0, …_SetSignLadyPos
call_if_eq VAR_MAP_SCENE_PALLET_TOWN_SIGN_LADY, 1, …_SetSignLadyDone
```

* `SetSignLadyPos`（var == 0）：`FLAG_PALLET_LADY_NOT_BLOCKING_SIGN` 已置 →
  `setobjectxyperm LOCALID_PALLET_SIGN_LADY, 12, 2` + `setobjectmovementtype
  … MOVEMENT_TYPE_FACE_DOWN` + `setvar VAR_TEMP_2, TRUE`（`SIGN_LADY_READY`，她那一格
  (13,2) 的 arming 值）；否则把她摆在招牌边 `(5, 15)` 面朝上。
* `TryReadySignLady`：只有 `FLAG_OPENED_START_MENU` 与 var 一起才把 var 推到 1。
* `…_ChoseStarter`（大木研究所，scripts.inc:1121）在拿到御三家时
  `setflag FLAG_PALLET_LADY_NOT_BLOCKING_SIGN` —— **这才**是"她走到路口"的触发点。
* 她那格触发的场景（`…_SignLadyTrigger` → `…_SignLadyShowSign`）反过来
  `setflag FLAG_OPENED_START_MENU`：教学本身让玩家第一次打开 START 菜单。

## 二、端口原来错在哪

端口在 `enter_map` 里手写了一小段镜像：

```rust
if map_name == "PalletTown" && self.start_menu_opened
    && self.vars.get("VAR_MAP_SCENE_PALLET_TOWN_SIGN_LADY") == 0 {
    self.vars.set("VAR_TEMP_2", 1);
}
```

外加 spawn 之后一段"VAR_TEMP_2 == 1 就把她挪到 (12,2)"的手写摆放。两处都有问题：

1. **武装条件反了**：原作看御三家（`FLAG_PALLET_LADY_NOT_BLOCKING_SIGN`），镜像看
   START 菜单——玩家在拿精灵前开过一次菜单，就会把 (13,2) 那格武装起来，而她人还在
   镇另一头的招牌边，场景于是"隔空读招牌"。
2. **摆放重复**：她真正的位移是 OnTransition 的 `setobjectxyperm` /
   `setobjectmovementtype`，端口的 template 写入机制本来就会在 spawn 时兑现
   （M587 的那条路），手写那段是第二份真相。

## 三、这一轮做的

删掉那两段手写（`enter_map` 的镜像 + spawn 后的摆放块），两处都留注释说明归
`PalletTown_OnTransition`。改完的行为与原作一致：

* 没拿御三家：`SetSignLadyPos` 把她放在 `(5, 15)` 面朝上（不再乱走，`MOVEMENT_TYPE_FACE_UP`），
  (13,2) 那格未武装；
* 拿到御三家（`setflag FLAG_PALLET_LADY_NOT_BLOCKING_SIGN`）：下次进镇她就在
  `(12, 2)` 面朝下等，`VAR_TEMP_2 = 1` 把 (13,2) 武装；
* 踩上 (13,2)：两人对走 → "I copied what it said" → `signmsg` 的 TRAINER TIPS 页 →
  场景顺手 `setflag FLAG_OPENED_START_MENU` + `setvar VAR_TEMP_2, FALSE`（那一格随后安静）。

## 四、测试

`sign_lady_arms_after_the_start_menu` 按原作重写：先 `enter_map` 一次看她在招牌边
`(5, 15)`（并确认真空存档下那格是死的），再补上御三家的那个 `setflag` 后进镇，她到
`(12, 2)`、`VAR_TEMP_2` 变 1、踩上去才演。`the_sign_lady_scene_turns_the_pair_before_the_line`
的武装也改成同一个 `setflag`（原来借 `start_menu_opened`，同样是错的触发点）。

## 五、电池

- `cargo test -p firered-app --lib`：**1207 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**24/24**；通流程回归：**11/11**（m01/m02 正好走帕莱特镇这段）
- 审计：`extract_object_scripts.py --check` "up to date"；`verify_script_coverage.py`
  尾行不变（early-game 34 maps / 6 hand-written、applymovement 1977 sites 0 missing、
  story_text 191 行 0 问题）；`--calibrate` 4/4。

## 六、下一步

1. 用"地图脚本归原作"这个口径再把前期几张图的地图脚本核一遍：还有哪些 `enter_map`
   里的手写镜像在与语料的 OnTransition 抢同一份状态（这一轮与 M754/M755 撞到的是
   常磐市、帕莱特镇；`start_menu_opened`、`got_bike` 这类端口自造字段是线索）。
2. 交互分支里剩下的手写体（M750 量出约 110 条）继续按同一判据筛。
3. 队列里仍是非前期的音频中间档与 Elite Four / Champion mugshot。
