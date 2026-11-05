# 金黄市训练家粉丝俱乐部：原地图脚本恢复

参考：`pret/pokefirered` `037335f4c725d7c9aecdac87066f2002b4bd7e14`，BPRE revision 0。

手写进场流程原先先摆座位、再扣粉丝；新失去的粉丝会继续坐在近桌。
它还会在 scene 0/1 改写粉丝计时。现移除该替身，恢复地图原来的
`OnTransition` 和 `OnFrame`：scene 1 只安排初见远桌并播放欢迎剧情，
scene 2 才先调用扣粉丝 special，再按结果写入成员坐标和朝向，最后生成对象。
欢迎场景的对白、走位和 scene 2 写入均由导入的原脚本执行。

地图脚本继续使用现有解释器及共用的原始字节文字打印器；本批没有将地图脚本
整体迁移到另一套执行引擎。全局生成表有 209 个闭包、206 个标为 runnable；
这是导入表的支持状态，不能单独证明完整剧情可玩。

## 原 C 对照

```sh
python3 firered/tools/compare/reproduce_fan_club_decay_original.py /path/to/pokefirered
```

生产器逐字提取完整的 `Script_TryLoseFansFromPlayTime`、`TryLoseFansFromPlayTime`、
`PlayerLoseRandomTrainerFan`、`GetNumFansOfPlayerInTrainerFanClub` 及 `Random`，
使用原成员常量、位域声明和 RNG 宏，在主机编译执行。变量访问器连接声明的输入；
原 `Random` 的符号包装只记录取数次数。范围与各函数哈希见
`assets/fan_club_decay_native/provenance.json`。

114,688 组输入包含所有 256 种粉丝旗标组合、四种低字节、14 组时间边界及八个
RNG 初态。数据函数与应用 special 分别对照原 C 的计数、计时、最终 RNG 状态和
取数次数；应用检查同时保留 RESULT、8004、队伍及背包。此证据范围为主机 C 函数。

## 应用与实际运行

* 六项新增测试覆盖原 C 对照、初见前不扣粉丝、生成对象前安排新失去的粉丝、
  真实原脚本与两段原始文本打印，以及现代／旧格式 Continue 不重跑进场。
* 连同已有成员、座位、扣减与科拿玩偶回归，14 项相关测试通过。
* Linux 默认 8 MiB 栈：旧程序实际复现首次进门提前写入计时，以及失去粉丝的少年
  仍坐在近桌。新程序完成首次欢迎、出门重访与独立进程冷读档。
  远桌对象通过实际向上走近后观察，合并门口与远桌的现场记录核对全部八名成员。
* 本地网页通过真实标题／CONTINUE、方向键进门、A 翻页、原始对白与接近走位检查，
  结束后无重复欢迎，显示 60 FPS。标题、对白和完成后的完整页面截图已目视；
  点击未触发移动，实际加载的 WASM gzip 与构建回执哈希一致。
  简单静态服务器对本地 `/api/editor/projects` 可用性探测返回 404，单独记录；
  游戏资源与运行未见其他加载错误。

运行采用声明的普通 SAVE 夹具：初见场景为名人堂后的三名初始粉丝与 25 小时；
扣减座位场景另用保有八名历史粉丝的兼容性夹具。后续通过真实输入和普通 SAVE
推进，没有运行时位置、剧情、队伍或 RNG 修改。上述夹具不代表实际累计这些
游玩小时、赢得名人堂或在单机中获得八名粉丝。

本批测试二进制、Linux 与 Web 构建使用同一份源码清单，SHA-256 为
`e3a225f0abe1962d56c6f1416cbf680b6750e89a2a74e1b5a26dccfff487378e`。
构建期间清单未变；本说明及台账在验证结束后补写。

完整应用回归：**4,303 通过、96 失败、11 ignored、2 项排除**。失败名单含重名次数
与前一轮 `lorelei-full-20261022` 完全相同；两项排除仍为本批未改动的 PC 释放穷举。
这些失败与完整游戏复刻工作仍须继续处理，未发布远端。

详细回执位于相邻验证目录
`firered-recreation-validation-20261019/fan-club-checkpoint-20261022.json`。
用户默认 SAVE、源 checkpoint 与 ROM 的字节校验保持一致。
