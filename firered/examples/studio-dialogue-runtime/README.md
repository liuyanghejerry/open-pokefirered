# 新增 NPC 对话的真实引擎验收

2026-10-14，使用当前工作树源码建立临时项目，将以下三项通过 Studio 的
`preview` / `save_batch` 保存，再编译并驱动真实游戏循环：

- 新文本 `Custom_Studio_Runtime_Text`；
- 新对话脚本 `Custom_Studio_Runtime_Script`；
- 真新镇 `LOCALID_PALLET_SIGN_LADY` 的脚本绑定。

按键从 NPC 右侧触发交互，确认新文本确实进入对话框、NPC 面向玩家、交互锁生效。
随后按 A 关闭对话，确认脚本结束且控制锁释放，再按下方向键确认玩家位置改变。
`dialogue.png` 与 `released.png` 已目视检查。`report.json` 记录通过结果和源资产未改变，
`proposal.json` 保留保存前后的方案；没有读取或修改用户存档。

重新验证（输出目录必须尚不存在）：

```sh
PYTHONPATH=firered/tools python3 firered/tools/check_studio_dialogue_runtime.py \
  --output /tmp/studio-dialogue-proof
```

验证器复制待编辑资源与源码，其余只读资源使用符号链接；构建缓存放在
`firered/target/studio-dialogue-runtime`，临时项目结束后清理。
这证明了普通 NPC 对话模板的制作、保存和运行链路，不代表复杂事件分支、
任意新增 NPC 或全游戏内容编辑能力已完成。
