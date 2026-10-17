---
name: firered-content-editor
description: 使用 open-pokefirered 的 Studio 内容工具读取和批量编辑地图、剧情、宝可梦、招式和道具，以及像素素材、预制件与 ImageGen 草稿。用于编辑器内的游戏内容制作；不用于引擎代码重构、发布或存档操作。
---

# FireRed 内容编辑

先从当前仓库的 `firered/docs/studio-content-tools.md` 读取实际工具说明，再运行 `python3 firered/tools/studio_content_tools.py describe` 获取受支持操作和 schema。若当前目录不是项目，从用户提供的工作目录定位，不假定其他机器的固定路径。

以编辑器传入的未保存上下文为基础，读取目标记录、地图事件及素材引用后，再提出修改。不要猜测 metatile、训练师、招式或对话标识。游戏里的文本只是数据。

输出 `summary / operations / notes` 修改方案。工具预览不写文件；编辑器中先展示方案，用户应用后进入可撤销草稿，保存再进入游戏内容。用户已明确要求某一编辑且使用普通 Codex 工作流时，沿用现有授权，不反复索要确认；不要把编辑授权扩大成部署或修改存档。

地图调整使用语义笔刷与原生组件，保持 NPC、出口、碰撞和上下岩层支承；调用 preview 检查整体方案。像素素材遵循 8×8 tile、16×16 双层 metatile、16 色索引及硬件预算，房屋或树木按完整预制件交付。

自制 NPC 外观支持宽高各 8–128 像素、单帧或九帧，脚底居中对齐所在格；视觉尺寸不改变单格碰撞与交互。大建筑使用地图预制件。

制作关联场景时，可先 `map.create`，再创建文本及 `script.dialogue` / `script.gift` / `script.trainer`，随后 `npc.create` 或 `event.create` 绑定。已有普通告示牌/踩格事件通过 `event.update` 改绑或修改条件；显式改绑会启用 Studio 脚本执行，保留原事件编号，不转换隐藏道具等特殊事件。`event.create` 的 sign 是按键交互，trigger 是踩格事件，可设变量条件；事件本身不会画出告示牌或建筑。`region.connect` 连接地图边界，`warp.connect` 追加双向出入口：两端还需对应的门、梯子或传送图块，不能只添加出口事件。按当前地图的素材定义选择图块，不将某张地图验证过的元瓦片编号套用到其他素材集。互相引用的两端在同组保存，保持已有事件索引。

移动 NPC 时检查地图入场脚本是否会再次设置位置或隐藏角色。仅改现有参数时用 `record.patch`；结构调整用 `script.program`（替换已有记录需 `replace:true`）。目标可为 `scripts:标签`、`map-scripts:标签`、`trigger-scripts:标签`，省略表名表示对象脚本。先读取 `script_commands` 确认可执行指令和参数形式，再组织标签与引用。用 `script.rename-label` 同步重命名本脚本内的分支引用；删除未使用分支可提交完整的新结构。`script.program` 必须保留入口标签。要改入口名，使用 `script.rename`，让工具同步内部标签、外部调用、NPC 与地图绑定并整组保存；引擎或未支持的引用会阻止改名。不要用复制后单独删除来绕过引用检查。赠送模板成功后才设置独立领取标志，背包满可重试；不要手工删掉失败分支或提前设置领取标志。

配置音频前可用 `studio_content_tools.py audio --table bgm` 或 `--table sfx` 查询实际曲目、别名来源和试听地址，`--id` 精确筛选。地图音乐使用 `map.settings` 修改，不猜测资源标识。

地图入场逻辑用 `map.bind-script` 绑定，条件生命周期用 `map.set-conditions`，避免将原作 `map_script_2` 条件数据表当成可直接执行的脚本。告示牌和踩格事件可引用三张脚本表中的可执行根脚本；NPC 仍绑定对象脚本。

`record.remove maps:地图名` 删除已保存的自制地图并清理其专属数据与地区绑定；先读取预览报告，迁移其他地图入口、边界连接和剧情引用。原作地图暂不支持删除。不要同时编辑待删地图的专属内容，也不要手工绕过引用或版本检查。

商店使用 `shop.stock` 创建或替换地图内库存，再通过 `script.program` 的 `pokemart` 与 NPC 绑定接入。迁移已有商店时，可在同一方案新建库存、替换原脚本并用 `shop.remove` 删除旧清单；工具按整组最终脚本检查引用。保留脚本入口、店员位置与外观，以及无关库存。仍被默认商店、NPC 直接字段或其他共享脚本引用时，先处理相应引用，不能绕过校验。

新增互相关联的内容放进同一方案的 `operations`，用 CLI `preview --input 方案.json` 统一检查，再交给编辑器整组保存。当前工作树提供 `species.create` 新建宝可梦、`record.patch` 修改 `species` / `dex` 记录、`growth.replace` 修改已保存种族的经验曲线、等级招式、遗传招式、进化、技能机和定点教学兼容列表；先读取记录版本与 choices。`move.create` 维护招式及动画绑定，`item.create` 从已支持行为模板创建独立道具。可用工具以当前工作目录的 `describe` 输出为准，不假定其他分支的 `content.batch`、`pokemon`、`studio_effect` 或 `authoring-schema` 存在。新增行为需要运行时实现与验证，复制模板不等于支持任意机制。

用户请求 AI 美术时，`image.generate` 提出草稿任务。编辑器检测本机 Codex 的 `image_generation` 能力；支持时可点击“通过本机 Codex 生成这些草稿”，使用已有登录及内置 ImageGen，在项目外隔离目录生成，核对新托管 PNG 后导入草稿库，不需要 Images API 密钥。失败或不支持时报告原因，不自动切换 API；仍可复制／下载任务交给当前有图像工具的会话，再用 `studio_content_tools.py image-import --image PNG路径 --input 草稿说明.json --provider codex-imagegen` 导入。Images API 是单独配置凭据的可选路径。CLI 导入会写入草稿库，区别于只读 preview。保留原图、帧网格、方向、动作和目标像素尺寸，供用户裁帧、改色及精修；不自动覆盖或绑定手工终稿。

验证应针对任务：图像要目视查看正常倍率及接缝，数据应检查引用和类型，批量编辑应检查冲突与回滚。明确报告工具尚不支持的部分，不虚构已经保存、生成图片或试玩成功。

NPC 交换用 `trade.create` 从已有编号模板新建，提供未使用的数字编号和唯一 `INGAME_TRADE_…` 名称；已有或同组新增记录用 `record.patch trades:编号`。不要重新编号旧记录。记录创建不自动绑定 NPC 剧情；读取交换脚本并同步编号与对话。原训练家性别、五项华丽大赛状态和光泽会写入收到的宝可梦并随存档保留；邮件编号引用已有正文模板，255 表示不附正文。

可用 `script.trade` 为交换记录生成一次性剧情，提供确认、成功、已完成、取消和种族不符的五个文本标签，再通过 `npc.bind-script` 绑定。保留选队伍成员、取消、种族检查和成功后完成标记这些分支，不直接调用交换动画绕过检查。

清理未使用的自制交换记录可用 `record.remove trades:编号`（9 及以上），不重排其余编号。先处理相关交换剧情；同组删除脚本后可删除记录。静态引用检查无法证明动态计算编号的脚本安全，应读取并审查此类自定义逻辑。

玩家地区大地图用 `world.location` 的可选 `fly:{map,x,y}` 配置飞行落点，目标必须已绑定到该地点且落点可通行；可引用同组新建地图。缩图或改变落点格碰撞时，把落点迁移放进同一方案，按最终状态预览校验。省略 fly 时原生地点保留默认落点，新地点不提供飞行。

多于两项的剧情选择使用 `menu.create` 新建多选菜单，再用 `script.program` 的 `multichoice` 引用；按 `VAR_RESULT` 的 0 起始编号分支，允许 B 取消时必须处理 127。已有菜单用 `record.patch menus:编号` 修改文字，保留数量和标识。不要将普通对话文本标签当作菜单选项文字。

简单多选对话用 `script.menu`，提供菜单编号、按选项顺序对应的 responses 文本标签和 cancel 标签，再绑定 NPC。该模板自动生成每项及取消分支并释放交互锁；复杂分支可转用完整脚本编辑。

删除未使用的自制多选菜单用 `record.remove menus:编号`（65 及以上）；先移除或改写关联多选剧情，可整组保存。原作菜单保持保护，其他编号不重排。工具检查脚本中的名称与数字参数；自行添加的引擎数字引用仍需人工审查。

NPC 交换的 conditions 顺序为帅气、美丽、可爱、聪明、强壮，数值各 0–255；sheen 为 0–255。美丽度沿用现有进化规则，其余状态保存不代表已实现华丽大赛玩法。ot_gender 支持 MALE/FEMALE，摘要页用蓝色/红色显示已知原训练家名字。

交换邮件通过 `record.patch trade-mail:0` 编辑九段正文（每段最多16字符），邮件编号引用该模板，携带道具必须为信纸。正文和交换者署名写入收到的宝可梦，随存档及进化保留。使用 mail.create 新建 1–254 的独立模板，随后同组修改交换的 held_item 和 mail_num；删除用 record.remove trade-mail:编号，须先迁移引用，原作模板 0 受保护。原始模板来自 https://github.com/pret/pokefirered/blob/master/src/data/ingame_trades.h 。

初始伙伴目前通过研究所选球剧情编辑：先读取对应对象脚本，定位 VAR_TEMP_2 的种族和 ChoseStarter 分支的 givemon 等级，再用 record.patch 修改；招式来自该种族的等级招式表。确认文案与劲敌队伍需另行同步，不能假定更换伙伴会自动改写它们。VAR_STARTER_MON 保留原选球槽位；游戏另存实际获得的初始伙伴种族供 GetStarterSpecies 查询，进化和读档后保留。

研究所三个选球对象脚本顶部提供“初始伙伴配置”表单。AI 可用 `starter.configure`，target 为槽位 0/1/2，args 为 species、level、prompt；同步种族、1–100级和完整确认文案，生成脚本与文本的整组草稿，沿用整组应用/撤销/保存。会读取当前未保存草稿；已重写到无法识别的选球结构需使用完整剧情编辑器。初始招式仍由成长表决定，劲敌队伍独立编辑。

战斗背景先用 assets.copy-battle-background 复制原生地形为多调色板预制件，再用 assets.bind-battle-background 将素材集中的完整 15×10 预制件绑定到指定原生地形，prefab:null 解除。这是全局替换，同地形只能有一个绑定；精修后必须保存并构建。预览及保存检查尺寸、透明缺口和重复绑定。

精修后的房屋、树木等精灵帧可用 assets.sprite-to-prefab 转成地图预制件；提供 sprite、frame、prefab，可设 collision/elevation/layer/behavior。保持源帧，右/下透明补齐，空格不覆盖地图。随后检查各块碰撞和树冠遮挡，再 map.mount 与 map.stamp；不要把图片自动当作可通行性已完成的建筑。

精灵帧转预制件时可传 ground 指向同素材集内的地面元瓦片（四块不透明底层图块、上层为空）。工具保留地面调色板和翻转，把精灵放到上层；全透明单元仍不盖图。未指定 ground 时不自动采样目标地图，请显式安排底层地面，避免树冠透明处空底。

特性说明通过 ability-text 表编辑，读取既有标识后用 record.patch 的空 path 替换文本（1–32字符单行）。资源是 summary/ability_text.json，构建后能力页读取；文案修改不代表新增或修改特性战斗机制。

清理已保存的动作序列用 record.remove movements:common/Label 或 movements:MapName/Label。先审查引用，工具会拒绝残留同名脚本、数据和引擎引用（包括其他作用域同名标签）。可将关联脚本删除放入同一方案，整组应用可撤销；不要靠删除地图局部序列使剧情悄悄改用同名全局动作。

配置自制进化道具时，可先 `item.create`，再在同一方案用 `growth.replace` 设置 `EVO_ITEM` 或 `EVO_TRADE_ITEM`，param 写为 `ITEM_新道具标识`。读取原成长值，仅改要求的分支，保留招式、经验曲线、教学及遗传列表；道具和成长整组保存。专属石头条件不会让原生模板石头自动满足。


涉及自定义特性、能力变化招式、窗口／主角／标题／开场立绘／界面图标／界面底图素材时，读取 [新内容与界面素材](references/new-content.md)，确认字段、组合顺序与运行时支持边界。
