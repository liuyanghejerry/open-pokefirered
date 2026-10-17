真实 Studio Codex 任务验收：创建训练师、绑定像素立绘，再修改奖励倍率。模型返回方案未经改写，在隔离项目保存；队伍、立绘和倍率与要求一致，原有训练师不变。

复现：

```sh
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_assistant_trainer_art.py --output firered/target/studio-ai-trainer-art-new
```

此处验证真实 AI 内容操作。自制立绘战斗显示的独立验收见 ../studio-trainer-art/battle/，该模型方案未另跑战斗。
