# SUMMARY 状态、标记与 Pokérus

当前小块已完成。完整火红复刻仍在进行。

## 已实现

- Mon 保存完整 `markings:u8`、`pokerus:u8`，旧存档缺字段默认零；active 由低四位非零判定，had 由完整字节非零判定。
- SUMMARY 使用原作独立状态素材、标记调色板和治愈图标。HP0 优先 FNT，主状态优先于 active PKRS；Sleep0 与混乱不生成主状态图标。
- 普通页面状态中心 `(16,38)`、标记 `(20,91)`。普通招式详情隐藏状态和标记；直接 SELECT/FORGET 显示状态于 `(16,45)`。治愈分支按原早返回保留 `(114,92)`，可与主状态同时显示。
- 有效蛋／坏蛋仅抑制状态；非零标记、治愈点不加蛋过滤。成员切换保留旧对象到原 state11 更新；普通翻页保留对象位置，详情进出及淡出按各自回调处理。
- 单打、双打真实 EV 结算接入 had PKRS ×2，Macho Brace 再 ×2，保留总和510／单项255上限。FRLG 自然感染、传播、过期函数是空实现，本轮没有加入 RSE 行为或额外 RNG。
- 孵化、普通进化及保存回读保留两个原始字节；Shedinja 按原作清除标记并保留 PKRS。现有 PC 信息面板读取保存的标记。

## 验证

专项75、data521、app2798全部通过；app11项既有ignored未新增。Linux构建与Web wasm32检查实际退出0。二进制 SHA256 `94d59aae077770b1c9eea88f871027be36ec476dcfeb1d7c998e54c7624a6a03`。

9组Linux独立存档场景实际完成：普通详情、双打必换、TM取消／提交、Deleter取消／HM提交、进化学习、6状态成员切换、蛋／坏蛋。780张原生framebuffer与53张联系图全部本轮目视，Root另看9张原尺寸样本；40张稳定帧的10920个原RGBA不透明像素一致。driver实际0／562.65秒；9个应用进程在验证后主动SIGTERM、实际-15并reaped，不能把该清理码当正常应用退出0。

源存档 `assets/recreation-fresh-main-20261011/checkpoints-strength-v57/m27e_seeker7.json` SHA256 `9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120` 未修改。新字段、旧serde默认及诊断状态仅在私有副本设置；不把这些设置当作实际获取宝可梦／感染证明。

完整原C函数独立host编译运行，34304状态行、9216显示条件、真正零初始化2289生命周期行。Mon可表示的104单主状态行及全部256PKRS字节严格比对；任意组合status位仍是原作诊断，不宣称当前单状态模型支持。33个完整原函数正文/hash一致；设备／palette／busy叶受控，不等于ARM／VRAM／GPU／音频波形认证。

第一次专项失败揭示探针复用了HANDLEINPUT2初始化，标签不能证明真正normal入口。旧2274行冻结保存为受控诊断；新 `oracle/corrected-normal-init/` 恢复原AllocZeroed零初态，完整重新编译运行，并接实际generic、details、696成员回调测试。原数据没有覆盖改写。

全量检查还发现新的debug字段使旧state-only sight基线缺项。实际再生后逐值确认217条追踪的旧状态不变；只增加685个新字段值，保留历史非断言fb hash，smoke文件字节不变。重跑golden与完整app均通过。仅cfg(test)夹具在native后更新，重建程序SHA与native完全相同；没有据此虚称所有旧guard路径仍为当前值。最终生产guard136、全量测试guard158初末当前一致；先前专项／data及native的未使用夹具差异单列证明。

## 证据与边界

验收：`assets/recreation-summary-indicators/acceptance.json`；真实命令与退出码在各 `*-terminal.json`，原始native结果与视觉验收分开保存。`source.diff` 对本轮准确脏树快照；converter基线逆补丁重建已与前轮实际记录SHA核对，注明事后恢复。

新增PC标记编辑器、BOX／remote／enemy／联机入口、任意原STATUS u32与加密校验副作用、Enigma自定义持有效果、头像跳动及实际声波／硬件时序仍未在此小块完成。合法标记0..15有原像素对照；更高原始字节完整保存、显示安全低四位，不宣称原作非法动画索引像素等价。未提交、合并或部署。
