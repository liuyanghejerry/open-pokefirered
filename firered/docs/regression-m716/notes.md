# M716 — 场地毒的昏倒语改回原作的对话框；双打的入场句照原作

两处小的对齐（都是审计笔记里挂着的小项）。

## 一、场地毒那只倒下的昏倒语是**对话框**

`Task_TryFieldPoisonWhiteOut`（src/field_poison.c:53-84）对每只"中毒且被打空"的
mon 调 `FaintFromFieldPoison` 之后 **`ShowFieldMessage(gText_PkmnFainted3)`**
（`"{STR_VAR_1} fainted…"`），并且**等这个框被关掉**
（`if (IsFieldMessageBoxHidden()) tState--;`）才继续 —— 也就是玩家得按 A。

端口 M710 里把它做成了无输入的 notice 横幅（当时的折中）。这一轮改成真框：

- `TryFieldPoisonWhiteOut` 先写 `VAR_RESULT`（框关掉之后脚本游标往下走，
  不会重跑这个 special），再把 `"{mon} fainted…"` 放进 `dialogue`、
  `run.wait = ScriptWait::Box`。
- 玩家按 A 之后脚本继续：`VAR_RESULT` TRUE → 白屏文本那条；FALSE →
  `releaseall` + `end`。

**踩坑记录**：第一版把 `VAR_RESULT` 写在框之后、靠"框关掉会重跑 special"的假设
——实际 `ScriptWait::Box` 是"等完就往下走"，于是整队倒了却不白屏（
`whiteouts` 仍是 0）。探针打出 `run=None whiteouts=0` 才定位到。

## 二、双打的入场句照原作

`new_trainer` 原来拼 `"{trainer} want to battle!"`，原作不分单双打都是
`sText_Trainer1WantsToBattle` = `"{CLASS} {NAME}\nwould like to battle!"`
（src/battle_message.c:388）。改成两行的原句。

## 三、顺带核掉两条**陈旧**的审计项（不动代码，留个记录）

1. **回合末顺序**：审计说"双打先扣中毒、再回剩饭"。现在的双打
   `ent_battler_chain` 已经是 `ENT_ITEMS1`（剩饭）→ `ENT_LEECH_SEED` →
   `ENT_POISON` 的原作顺序（src/battle_util.c:722-741）。已按审计里那个反例补
   了一条回归测试 `the_end_turn_heals_before_it_poisons`：满血上限 160、当前
   5 HP、中毒 + 剩饭 → 剩饭回到 15、中毒扣 20 → 0 倒下（不是"被剩饭救活到 10"）。
2. **觉醒力量的威力/属性**：M569 起就用攻击者自己的个体值
   （`firered_data::battle::hidden_power(ivs)`），不是固定 60。
3. **视觉工具的退出码**：M681 起缺省严格（有 `needs_review` 场景即返回 1）。

## 四、电池

- `cargo test -p firered-app --lib`：**1170 通过**、0 失败、5 ignored。
- content regression：**23/23**（报告 `content_report.json`）。
- playthrough：**11/11 pass**，553 战、10 次白屏、555.3 s
  （报告 `playthrough_report.json`）。

## 五、还没做的

- 战斗**开场**过渡（wipe/swirl 那些效果；端口只有野生的两次灰闪）。
- 双打的 `trainerslidein` 立绘（双打目前根本不画训练家立绘）。
- `lines.json` 里 178 条日文条目（上游同源，需以 (U) 版 ROM 为源）。
