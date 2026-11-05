# 原作按摩亲密度对照

`reproduce.py --reference <pokefirered 源码目录>` 从固定原作提交读取
`AdjustFriendship` 函数和 `sFriendshipEventDeltas` 原文，以 O0/O2 分别编译运行。
`report.json` 记录提交、源文件/函数/翻译单元和结果哈希。

`friendship.bin` 是 24,576 个结果字节，顺序见 report：全 256 个亲密度、
12 种原作球、是否持安抚之铃、是否同一相遇地区、是否为蛋。
Rust 测试逐项对照，并分别验证原始地区编号和缺少编号的旧存档文字地点。

边界：MonData 读写、道具持有效果和当前地区使用带断言的类型化叶函数；
不证明原作 ABI、内存布局、任务系统或 Enigma Berry 自定义持有效果。
