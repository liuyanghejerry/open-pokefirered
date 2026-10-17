# 完整剧情金额

addmoney、removemoney、checkmoney 不再通过 u16 截断金额。独立 u32 解析支持十进制、0x/0X十六进制；保留本引擎已有的 VAR_ 金额扩展（变量值仍是16位）。钱包上限999999，加法饱和、扣款最低为0；忽略标志可省略或使用0–255、TRUE/FALSE。

原作金额读取依据：[pret ScrCmd_addmoney / removemoney / checkmoney](https://raw.githubusercontent.com/pret/pokefirered/master/src/scrcmd.c)，三个指令使用 ScriptReadWord。实际代码仍以本仓库为准，不把参考源码当作运行证明。

验证：

- backend.log：3项后端测试，金额／标志合法与非法输入、完整结构AI保存、传统原作参数修改及失败不写盘。
- flow.log：9项原有剧情结构、目录、分支与引用测试。
- native-currency.log：原作金钱／硬币窗口流程回归。
- ai/result.json、ai/report.json：真实 Codex 生成完整五项关联方案（地图、两段文字、剧情、NPC），不改写方案，保存到隔离资源。奖励100000仅一次、检查70000、十六进制扣费0x11170；不足可重试，完成不重复结算。
- browser/report.json、script-editor.png：真实后端手动保存100000单参数金额、非法4294967296拒绝且保留源内容、撤销、0xFFFFFFFF与TRUE保存刷新、参数形式与语义提示。
- runtime/report.json、test.log：3项编译游戏测试。两项执行真实AI方案的成功与不足分支、可见金钱窗口、交互锁释放、文件存档及重复交互不再结算；第三项执行 currency-cases.json 中18组单独编排的边界、忽略和变量操作。边界夹具另存，不宣称它们由AI生成。
- current-build/report.json：当前本地构建的浏览器试玩、刷新原地恢复和FireRed启动。

图片目视确认：成功后35000，不足分支保留65536，提示与金额一致。所有测试使用独立地图、资源副本及存档文件，不写用户存档或正式地图。

范围边界：这组验证不等于所有原作经济来源、商店、战斗奖金或任意动态剧情均已重演；变量扩展不改变原作32位立即数的含义，也不把所有脚本变量扩展成32位。整体内容编辑目标继续单独审查。
