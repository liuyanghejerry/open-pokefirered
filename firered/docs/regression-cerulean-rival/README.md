# 华蓝宿敌、金珠桥与验证工具（2026-10-22）

完整复刻仍未完成。本批已实际击败华蓝宿敌，取得名人搜集器，普通菜单保存后
冷读档并重走触发点，无重复战斗或礼物，正常进入二十四号道路，随后通过金珠桥。
下方两次败北和观察失败均保留，未用载入旧档抹掉消耗。

## 实际存档链

起点 `cerulean-center-finished-native-20261022/cerulean-rested-save.json`，SHA256
`f5a0d766759b3dfea848d9d4298cb2af00fbb907500db11b161f08e49334e2c7`。
初始仅 20 级火恐龙、四份伤药、3840 元。第一次实际败在最后的小拉达，
保留经验、升至 21 级、四份伤药消耗及扣款，回华蓝中心后钱 3504。

正常商店补给后，在四号道路用三颗球捕获 8 级小拉达，图鉴捕获登记及统计 +1。
捕获中另消耗两份伤药；独立冷读档的完整队伍、HP、PP 和背包相等。
早期直接培养时小拉达曾倒下，后续实际中心治疗恢复，没有预置 HP。

第二次在原商店购买两份好伤药后仍败北，保留 22 级火恐龙、10 级小拉达、
好伤药消耗及扣款后的 0 元。这份状态继续采用正常换人分经验与免费中心治疗。
两次明确换人战的经验由 611 → 651 → 691，伙伴保持存活；此后培养与途中野战
共 94 场，达到小拉达 16／火恐龙 25。小拉达实际学会必杀门牙。

再次正常触发原宿敌队伍、打赢并完成原礼物与离场脚本。本轮培养／胜利尝试
没有新增全队倒下；前两次败北并未从历史中移除。取得一份名人搜集器，
`FLAG_GOT_FAME_CHECKER` 与 `VAR_MAP_SCENE_CERULEAN_CITY_RIVAL=1` 正确，钱 288。
胜利 checkpoint SHA256
`146fbb52288d08fd2e289e1544250f14162d88dfe6ee5524f73df9adc2185519`。

## 普通保存、冷读档与北侧连接

独立冷 Continue 保留完整队伍和背包。通过实际 START/SAVE、确认及覆盖保存，
观测到 SAVING／saved the game 文本，保存计数 3 → 4。

原验证器错误监控 `--save` 指定的调试导出文件；CLI 文档已说明该参数是调试
`save` 命令的导出位置。菜单实际写入隔离工作目录的固定 `save.json`，并非未写盘。
原观察失败回执保留，正确槽另行校验：菜单写出文件 SHA256
`6b6ef63318eae378ac95ff2d34119f25b7697b13fc89694e6f57921a86dccddd`。
从该实际菜单存档再次冷启动，队伍／HP／PP／背包与剧情变量保持一致，重走
`(23,6)` 没有再次开战或发礼物，随后正常越过北侧连接至 `Route24 (11,39)`。

冷画面、重复触发点、连接后的截图已目视。保存成功文本由运行观察记录证明，
本批没有捕获其完整显示截图；不将其称作保存提示的像素验收。

## 金珠桥

从该真实存档回中心治疗，再实际通过五名训练家与招募者火箭队员，新增击败：
BUG_CATCHER_CALE、LASS_ALI、YOUNGSTER_TIMMY、LASS_RELI、CAMPER_ETHAN、
TEAM_ROCKET_GRUNT_6。获得恰好一块金珠，钱 1920，火恐龙 27 级，无新增败北。
重走该道路去正辉家时金珠仍只有一块。后续二十五号道路与正辉见
[`../regression-bill-native/README.md`](../regression-bill-native/README.md)。

## 回执与限制

回执根目录：仓库相邻 `../firered-recreation-validation-20261019/`。

- `cerulean-rival-genuine-native-20261022/`：首次把保留的介绍窗口误认输入所有者。
- `cerulean-rival-resumed-native-20261022/`：原进程退出／端口关闭的接管失败。
- `cerulean-rival-retry-native-20261022/`、`cerulean-rival-whiteout-preserved-20261022/`：第一次真实败北与同进程保存。
- `route4-partner-after-real-loss-20261022/`：真实捕获。
- `cerulean-rematch-super-potion-genuine-20261022/`：短练、购买好伤药与第二次败北。
- `switch-training-rival-genuine-20261022/`：同进程继续培养及宿敌胜利。
- `cerulean-rival-cold-route24-native-20261022/`：菜单保存路径观察失败与正确槽校验。
- `cerulean-ordinary-cold-route24-native-20261022/`：普通菜单存档的冷读档／触发点复查。
- `nugget-bridge-genuine-native-20261022/`：六场桥上战斗和金珠。

修正验证器的战斗输入交接与分页；传输修正见
[`../regression-debug-transport/README.md`](../regression-debug-transport/README.md)。
本批没有修改伤害、对手、队伍或游戏规则，也未重跑完整 Rust 回归。
主线仍须推进小霞、后续城镇、支线与活动；本批没有新增 Web 宿敌验收或逐像素／
原 ARM 全帧对照，不能称为完整复刻完成。
