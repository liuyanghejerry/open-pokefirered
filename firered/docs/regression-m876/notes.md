# 招式动画收尾与原版持续帧

`Cmd_end` 等待视觉和音效任务，再等待 SE1、SE2 的播放结束。所有任务已结束而音效仍在播放时，连续等满 90 帧后强停。`waitsound` 等待音效任务和播放器，`stopsound` 停两个播放器。实现与回归见[招式动画解释器](../../crates/firered-app/src/move_anim.rs)。

| 招式 | 原版起止帧 | 本次运行的解释器时长 | 原始记录 |
| --- | --- | ---: | --- |
| 地震 EARTHQUAKE | 24129 → 24336，共 207 帧 | 207 | [地震探针](rom_earthquake_probe.tsv) |
| 飞踢 JUMP KICK | 24121 → 24171，共 50 帧 | 50 | [飞踢探针](rom_jumpkick_probe.tsv) |
| 草笛 GRASS WHISTLE | 132 → 352，共 220 帧 | 220 | [原版招式采样](../audits/2026-09-13/move-anim-semantics/anim_len_top50.txt) |
| 吐丝 STRING SHOT | 24129 → 24354，共 225 帧 | 223 | [吐丝探针](../regression-m875/rom_stringshot_threads.tsv) |

11 月 22 日从游戏二进制导出默认招式上下文的 `--move-anim-lifetime-audit`。地震的横向摇晃已有专用回调。吐丝还需在相同战斗条件下逐帧定位两帧差异。总时长、各帧画面和音效需要分别核对。[原版采样口径](../audits/2026-09-13/move-anim-semantics/README.md) · [当前回归待办](../RECREATION_TEST_TODO.md)
