# M751 — 跑鞋助手也交回原作脚本；`FLAG_SYS_B_DASH` 成为那个"字段与旗标同一处"

M750 那张表里的一条：常磐市的跑鞋助手。

## 一、原作那条

```
PewterCity_EventScript_RunningShoesAide::     (data/maps/PewterCity/scripts.inc:654)
	lock / faceplayer / setvar VAR_TEMP_1, 0
	call PewterCity_EventScript_AideGiveRunningShoes
	release / end
```
`…AideGiveRunningShoes`（:683-726）是整场戏：`SE_PIN` + 惊叹号 + 他走过来、
三个框、`playfanfare MUS_OBTAIN_KEY_ITEM`、"Received the RUNNING SHOES"、
`signmsg` 的说明框、他走开、`delay 30`、妈妈的信、`removeobject LOCALID_PEWTER_AIDE`、
**`setflag FLAG_SYS_B_DASH`**、`setvar VAR_MAP_SCENE_PEWTER_CITY, 2`。
脚本与三条"助手走过来"的触发行（`…TriggerTop/Mid/Bottom`）在端口里都是 runnable。

## 二、改法

1. 交互分支先让执行器接手（和 M749 的球、M750 的化石同一形状），手写的
   `running_shoes_aide_scene` 留作兜底（触发行走的还是它）。
2. **`set_flag` 里加一处同步**：`FLAG_SYS_B_DASH` 一置位，端口的
   `running_shoes` 字段跟着真 —— 原作里那一句就是"拿到跑鞋"的全部，
   而端口的冲刺判定读的是自己的字段。这样语料脚本和端口自己的场景两条路都成立。

## 三、测试

`running_shoes_aide_then_dash`：断言改成"把整场戏驱动完"再查（跑鞋在**戏的末尾**
才到手：他先说话、走位、号角，最后 `setflag`），其余断言（助手离场、之后按 B 冲刺）
不变。

## 四、电池

app **1204** / data **305** / content 24/24 / playthrough 11/11。
