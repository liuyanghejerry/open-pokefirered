功能: 宝可梦进化、升级学招与定点教学回忆遗忘（Evolution & Move Learning）验收
  校验火红 BPRE v1.0 进化分支与技能学习系统的核心契约：
  B键取消等级进化而进化石不可取消、未开全国图鉴跨世代进化中途终止、土居忍士分裂脱壳忍者及遗忘与回忆。

  场景: 神奇糖果升级进化可按B键中途取消而火之石进化不可取消
    假如 构造一份自定义存档
    而且 存档队伍加入 15 级 BULBASAUR 携带招式 TACKLE,GROWL
    而且 存档队伍加入 20 级 GROWLITHE 携带招式 EMBER,BITE
    而且 存档背包持有 1 个 RARE_CANDY
    而且 存档背包持有 1 个 FIRE_STONE
    而且 存档起始位置在 PalletTown 的 (6,8)
    当 从该存档启动游戏
    而且 玩家对第 0 号 BULBASAUR 使用 RARE_CANDY 并在进化动画中按住B键取消同时对第 1 号 GROWLITHE 使用 FIRE_STONE 连按B键
    那么 第 0 号宝可梦保持 16 级 BULBASAUR 而第 1 号宝可梦成功进化为 ARCANINE

  场景: 未解锁全国图鉴时大嘴蝠亲密度升级进化中途出现问号终止而解锁后土居忍士分裂出脱壳忍者
    假如 构造一份自定义存档
    而且 存档队伍加入 25 级 GOLBAT 亲密度为 250 携带招式 WING_ATTACK,BITE
    而且 存档背包持有 1 个 RARE_CANDY
    而且 存档起始位置在 PalletTown 的 (6,8)
    当 从该存档启动游戏
    而且 玩家在未开启全国图鉴时对第 0 号 GOLBAT 使用 RARE_CANDY 升级观察进化中止
    那么 第 0 号宝可梦等级升至 26 但物种仍保持为 GOLBAT
    当 开启全国图鉴存档携 19 级 NINCADA 使用 RARE_CANDY 升级进化
    那么 队伍拥有 20 级 NINJASK 与 1 点HP上限的 SHEDINJA

  场景: 浅红市遗忘爷爷可忘除秘传招式而拒绝仅剩单一招式的宝可梦
    假如 构造一份自定义存档
    而且 存档队伍加入 30 级 LAPRAS 携带招式 SURF,ICE_BEAM
    而且 存档队伍加入 10 级 MAGIKARP 携带招式 SPLASH
    而且 存档起始位置在 FuchsiaCity_House3 的 (4,5)
    当 从该存档启动游戏
    而且 玩家找浅红市遗忘爷爷忘除 LAPRAS 的 SURF 再尝试忘除 MAGIKARP 仅有的 SPLASH
    那么 LAPRAS 招式列表不再包含 SURF 且 MAGIKARP 仍保留唯一招式 SPLASH
