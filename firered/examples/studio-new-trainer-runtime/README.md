# 新建训练师运行时验证

复现：`python3 firered/tools/check_studio_trainer_runtime.py --output /tmp/新目录`。

在隔离项目中通过 `trainer.create` 创建并保存 ALEX，保留原有训练师；编译真实 firered-data 并验证 TrainerDb 能按新 ID 读取记录，构建两名成员的队伍，包括自定义招式和按等级生成的招式。源项目训练师表未改动。

此验证覆盖训练师加载和队伍构建，不代表 NPC 战斗剧情绑定或完整战斗试玩已完成。
