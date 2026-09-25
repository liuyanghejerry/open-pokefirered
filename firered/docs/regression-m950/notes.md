# M950 — 找回来那个丢掉的 `def`：`write_intro_gen`

日期：2026-09-25。M947/M948 两片都登记过这条：`convert.py` 的 `--gen-src` 走到
`write_intro_gen(args.gen_src.parent, args.out)` 就崩 **`NameError`**。

现场一看就明白了：**函数头那一行丢了**。它的函数体（连同一句孤零零的 docstring）
被并进了上一个函数 —— 也就是 `write_naming_gen`：

```python
    (gen_dir / "naming_gen.rs").write_text(src)
    print("naming_gen.rs written")



    """intro_gen.rs — the new-game intro's art (RGBA screens/sprites)."""
    idir = out_root / "intro"
    ...
    (gen_dir / "intro_gen.rs").write_text(src)
```

后果有两个，一大一小：

* `--gen-src` 这条路会崩（`NameError: name 'write_intro_gen' is not defined`）；
* 更要紧的是**静默的那半**：`write_naming_gen` 顺手把 `intro_gen.rs` 也写了 —— 生成位置没错，
  所以没人发现，但"谁生成哪个表"这件事已经错位了。

## 1. 改法

把那句 docstring 前面补回函数头（一行）：

```python
def write_intro_gen(gen_dir: Path, out_root: Path) -> None:
```

函数体的四个空格缩进本来就是对的（它原本就是模块级函数），`gen_dir` / `out_root`
也正好与 `write_naming_gen` 的同名参数一致，所以只需要这一行。

## 2. 验证

| 检查 | 结果 |
|---|---|
| `python3 -m py_compile convert.py` | 通过（另有一条既有的 `SyntaxWarning: invalid escape sequence '\.'`，在 972 行，与本片无关） |
| 模块加载后 `hasattr(m, "write_intro_gen")` | True（改前是 NameError 的那条路） |
| 真的调一次 `write_intro_gen(gen, assets)` | 写出 `intro_gen.rs`，2882 字节 |
| 再调 `write_naming_gen(gen2, assets)` | 只写 `naming_gen.rs`，**不再**写 `intro_gen.rs`（错位修掉） |
| 与仓库里那份 `crates/firered-data/src/intro_gen.rs` 逐字节比 | **只有 `include_bytes!` 的路径不同** —— 那是我传了绝对路径（真生成器传的是相对路径，按 `gen_dir` 现算），常量、注释、顺序全部一致；也就是说这次拆分**没有改变任何产物** |
| `cargo test -p firered-app --lib` | **1410 passed / 0 failed / 10 ignored**（本片没动 Rust 代码，作为"没碰坏东西"的哨兵） |

## 3. 为什么没有跑电池

本片只动**资产转换脚本**：电池的 21 个阶段读的是**已经生成好的**资产，不调用 `convert.py`，
所以电池的状态与 M949 那次相同（那条 oracle 偶发见 `regression-m949/notes.md` 的门控表，
单独重跑已全绿）。这一片的门控就是上面那张表。

## 4. 还剩下的

* 那条既有的 `SyntaxWarning`（`convert.py:972`，正则里的 `'\.'` 没写成 raw string）；
* `tryfaintmon_spikes` 的对手侧/双打侧那一套（`battle.rs:9471`、`12280` 与 `double_battle.rs`）；
* 脚本驱动送出台词 + 驱动时钟重标（`battle_throw` 整段 53848 px，其中 `f000..f078` 14396、
  `f079..f093` 14224）。
