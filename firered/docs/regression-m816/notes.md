# M816 — 抓到手之后的账：图鉴那句、队伍满进电脑、捕获计数

## 缺口

这一轮先做了一次**盘点**：三个只读调查（场地机制 / 过场与菜单 / 早期战斗规则）各自
对着原作与端口逐条读代码，结论是脚本层的前期缺口已经为零（`early-game scripts: none
missing`），剩下的是机制。挑中的第一件是**捕获流程的收尾**：

原作的 `BattleScript_SuccessBallThrow`（data/battle_scripts_2.s:72-95）在
"Gotcha! … was caught!" 之后还有三件事：

1. `incrementgamestat GAME_STAT_POKEMON_CAPTURES`（SAFARI BALL 跳过）；
2. `trysetcaughtmondexflags` —— 只有**新物种**才继续印
   `sText_PkmnDataAddedToDex`（"{谁} 的资料被加入图鉴。"）并 `displaydexinfo`；
3. `givecaughtmon`（`GiveMonToPlayer` → `SendMonToPC`，src/pokemon.c:3686-3740）——
   队伍满员时把宝可梦放进**当前电脑盒子**（满则顺延并绕回），并印
   `gCaughtMonStringIds` 那一行（"…was transferred to Someone's PC.\pIt was placed
   in BOX “{盒子}.”"，`FLAG_SYS_NOT_SOMEONES_PC` 起来后是 BILL'S PC）。

端口三件都没有，而且**第三种最糟**：`Battle::finish` 里队伍满就直接把刚抓到的
宝可梦丢掉（`if party.len() < 6 { party.push(caught) }`，没有 else）。

## 落地

- `battle.rs`：`finish` 不再吞掉放不下的宝可梦——把它留在 `caught` 里并置
  `caught_to_pc`（PC 盒子归场地层所有，由它去送）；另加 `caught_in_safari`
  （`pending.safari` 时置起，用于计数那条规则）。
- `game.rs`：
  - `send_caught_mon_to_pc(mon)`：照 `SendMonToPC` 的规矩从当前盒子起找空位、满则
    顺延绕回（14 盒 × 30），放好后印 `pc_transfer.inc:1-8` 那条（"Someone's PC" /
    `FLAG_SYS_NOT_SOMEONES_PC` 时 "BILL'S PC"，盒名带 `“”`——端口字体有这两个字形）；
    全满时明说"PC is full"，不假装送进去了。
  - 战斗收尾处按原作顺序记数、判新物种、送电脑，并把那两行放进战后那条 banner
    （`pending_dex_line` / `pending_pc_line`）。早期对手战那条分支同样处理。

## 测试

- `game.rs::a_full_party_sends_the_caught_mon_to_the_pc`（新）：六人满队抓一只
  RATTATA → 队伍仍是 6、**电脑盒子多了一只且就是它**、banner 里先有
  "…data was added to the POKéDEX" 再有 "was transferred to … BOX “…”"、
  `GAME_STAT_POKEMON_CAPTURES` +1。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1229 passed / 0 failed / 5 ignored**（+1） |
| `cargo test -p firered-data --lib` | **307 passed** |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13**（479.0 s，439 场战斗 / 12 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems |

## 盘点结论（本轮调查，供后续挑活）

已排除的旧结论：`HIDDEN_POWER` 早就按个体值算威力/属性（`crates/firered-data/src/
battle.rs:1256-1278`）；双打的回合末顺序也已按原作两张表实现
（`double_battle.rs` 的 `residual`：INGRAIN → ABILITIES → ITEMS1 → LEECH_SEED →
POISON …）。**先前那份审阅里的这两条是过时信息。**

仍开着的前期项（按"玩家多快会碰上"排）：
1. **开场动画**（`src/intro.c`：版权 → GF 标志 → 草 → Gengar/Nidorino 对打 →
   标题）整段没有，`assets/intro/` 里也没有相应美术 —— 每人开局第一眼就看的东西。
2. **捕获时的起名问句**（`trygivecaughtmonnick`，"给抓到的 {谁} 起名字吗？"）还没有，
   需要一个战斗内的 YES/NO + 接起名画面；本轮先把账目做对。
3. **`displaydexinfo`**（新物种那条**图鉴页面**动画）在同一处，仍缺。
4. **跑步/骑车的地图许可**：原作按 `allow_running` / `allow_cycling` 拒绝（室内、
   道馆、中心都不能跑），端口只看"有跑鞋没跑鞋"；`assets/maps/*/meta.json` 里的
   两个字段端口一个都没读。
5. **NPC 移动类型**：`MOVEMENT_TYPE_WALK_BACK_AND_FORTH`（25 号路 Chad、圣安奴号
   甲板水手不会走动）与 `FACE_DOWN_AND_LEFT` / `FACE_UP_AND_LEFT`（几只初始朝向错）。
6. **升级时的进化过场**（战斗内升级触发的进化现在是直接变、只留一行提示）。
7. **经验在战斗中逐只结算**（端口是战后一次性结算）与**战败已得经验不退还**。
8. 草丛覆盖与沙沙声（`FLDEFF_TALL_GRASS`）、落地尘土、地图天气调色板、
   `MOVEMENT_TYPE_INVISIBLE` 的《宝可梦 Journal》对象。
