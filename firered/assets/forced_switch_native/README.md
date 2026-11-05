# 强制换人的原作对照

在仓库根运行 `python3 firered/tools/compare/reproduce_forced_switch_original.py`。
使用 C 编译器在临时目录执行，逐字节比较 CSV，退出时删除可执行文件。
从固定原作重新提取时显式传入 `--write --reference <pokefirered 源码目录>`。

`commands.inc` 和 `random.inc` 保留原作三个函数的完整函数体；来源版本及
哈希见 `provenance.json`。`trace.csv` 的 1,152 行覆盖普通训练家双打的四个
目标位置、可战斗成员不足、蛋/空槽/倒下成员、等级拒绝和原始六槽随机筛选，
比较结果槽位、RNG 状态与调用次数。宿主只提供队伍读取和控制器记账接口。

`accuracy.c` 复用已有的原作命中命令夹具，把宿主的招式表槽设为 Normal、
零威力、100 命中和 `EFFECT_ROAR`。每个修正组合穷举 100 种首个 Random 值，
`accuracy.csv` 保留 720 个组合的 1,140 个命中/未命中边界，涵盖复眼、活力、
沙隐、光粉、悠闲薰香和能力等级。它验证共享命中计算，未执行完整 Roar 脚本。

Rust 验证位于 `double_battle/tests/roar.rs`，另有正常按键驱动的替补回归。

`controllers.c` 使用 `player_switch_in.inc` / `opponent_switch_in.inc` 中原样提取
的 7 个换人回调，来源与函数哈希见 `controllers-provenance.json`。3,584 行
`controllers.csv` 覆盖四个目标槽、各可达阶段和 256 组标志，比较回调切换、
闪光标志与服务调用顺序，包括叫声查询的短路条件。运行
`python3 -B firered/tools/compare/reproduce_switch_in_original.py` 可重现。
此 C 宿主记录服务请求，不模拟精灵球、闪光任务或音频；Rust 的
`battle_sendout/switch_in_tests.rs` 另用实际资源与回调验证这些流程能完成。
保留替身的分支仅纳入 C 回调对照；实际入场接口只准入清除替身的换人，
尚未接入接棒的特殊动画。双打 Game 接线的实际按键回归位于
`game/double_battle_frame_tests.rs`，覆盖连续换人、文字/效果等待与资源释放。

`faint.c` 使用 `faint_{sprite,player,opponent}.inc` 原样提取的 7 个回调，函数与
文件哈希见 `faint-provenance.json`。`faint_coordinates.h` 从同版原作提取种族常量
和图像坐标；662 帧覆盖四槽、一般种族、不同未知图腾和漂浮泡泡形态。比较控制器
返回、精灵位置、图像擦除行、血条隐藏和矩阵释放。宿主模拟资源服务，不输出音频。
运行 `python3 -B firered/tools/compare/reproduce_faint_original.py` 可重现。
Rust `battle_sendout/faint_tests.rs` 使用实际精灵池、图像缓冲和控制器逐帧比较；
`healthbar_tests.rs` 复用已有 HP 原作轨迹验证 OBJ 图块、数字显示与数据写入隔离。
Game 回归另覆盖撒菱濒死、经验、亲密度、玩家选人、连续两次濒死和无替补时返回。

这组夹具不验证完整 ROM、联机或完整强制换人脚本的逐帧时序。
CSV 和来源代码是可复用测试输入，不保存逐次运行报告、截图或二进制。
