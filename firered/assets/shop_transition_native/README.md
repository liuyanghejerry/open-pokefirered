# 商店切页原作 C 对照

运行 `python3 tools/compare/reproduce_shop_transition_original.py`，需要固定的
`/tmp/open-pokefirered-audit-reference`，提交由脚本检查。

原作函数逐字提取为 `.inc`，来源和 SHA256 见 `provenance.json`。`oracle.c`
是可编译宿主单元，唯一指针宽度适配是将 GBA 的回调指针 `u32` 转换为
Linux 的 `uintptr_t`；原始 `.inc` 不改写。host-prefix 提供 palette.h 的
字段布局与 CPU／PLTT 内存服务；shop-host 只替代外部资源服务与输入读口。

原始 BeginNormalPaletteFade、UpdateNormalPaletteFade、UpdatePaletteFade、
TransferPlttBuffer、BlendPalette／BlendPalettes 和结束等待全部运行。
原始 Task_HandleShopMenuBuy、Task_GoToBuyOrSellMenu、CB2_InitBuyMenu、
CB2_BuyMenu、VBlankCB_BuyMenu、Task_BuyMenu、ExitBuyMenu、Task_ExitBuyMenu
驱动72帧：进入、等待淡入后的第一次列表输入、取消、等待淡出、交给场地。

`cases.csv` 保存回调、装载阶段、active、CPU与PLTT两组颜色、资源持有和
输入调用次数。Rust 集成测试使用实际 Game::update 对照这些帧，并保留原脚本
调用栈和暂停状态。另有 SELL 分配边界、过渡期按键、实际绘制和重新进入测试。

边界：室内普通天气，分配成功，宿主复制同步完成（下一回调无 DMA 积压）。
不证明完整 VRAM／OAM、内存不足、带积压的 DMA、所有天气或实际 ROM 整帧。
