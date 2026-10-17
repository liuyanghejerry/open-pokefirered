# AI 商店迁移

隔离副本先建立 `seed-plan.json` 中的店员和旧库存，再让真实 Codex 读取记录并生成 `plan.json`。该方案同时新建库存、替换既有店员脚本、删除旧库存，原样预览及保存。正式项目地图和脚本不变。

`backend-tests.log` 覆盖 9 项库存校验，其中包括整组迁移、脚本及库存同时删除、失败回滚、不能用伪造旧值绕过引用检查。`browser/` 为真实 HTTP 的库存编辑、撤销、保存和引用拒绝回归。

复现：

```sh
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_assistant_shop.py --migrate --output firered/target/shop-migration-new
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_dialogue_runtime.py --shop-plan firered/target/shop-migration-new/result.json --output firered/target/shop-migration-runtime-new
```

输出目录须尚不存在。运行时复现会先应用种子，再应用真实模型方案。

`runtime/` 验证通过：新库存打开、药水购买扣款 300、背包增加、退出恢复行走；商店截图已目视检查。
