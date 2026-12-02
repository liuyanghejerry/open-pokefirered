# language: zh-CN
功能: 火红 BPRE v1.0 原生 128 KiB GBA Flash SRAM (.sav) 双向存档互通与 mGBA 实机互读回归
  对照 pret/pokefirered 的 save.c、pokemon.c、pokemon_storage_system.h 与 global.h，
  端到端验证 32 扇区 128 KiB Flash SRAM 双槽轮换与坏块回退、加密金钱游戏币树果粉与五口袋背包、
  队伍与 14 箱 PC 盒（含丰缘内部物种编号、蛋、闪光、奖章、病毒、PP 提升）、三份图鉴已见表镜像、
  殿堂专有扇区、双培育屋与游走神兽，以及 firered-app 与 mGBA 原版 ROM 的实机双向存档互读。

  场景: 真实原版存档导入、双槽轮换环形扇区与校验损坏自动回退备份槽
    当 执行原生 GBA 存档互通回归用例 "gsav01,gsav02"
    那么 所选原生 GBA 存档互通回归用例应全部通过

  场景: 队伍与十四箱电脑盒、五口袋加密背包、三处图鉴已见镜像、殿堂及培育屋游走神兽双向保真
    当 执行原生 GBA 存档互通回归用例 "gsav03,gsav04,gsav05,gsav06,gsav07"
    那么 所选原生 GBA 存档互通回归用例应全部通过

  场景: 命令行导入导出工具及 firered-app 与 mGBA 原版火红 ROM 双向实机存档互读
    当 执行原生 GBA 存档互通回归用例 "gsav08,gsav09,gsav10"
    那么 所选原生 GBA 存档互通回归用例应全部通过
