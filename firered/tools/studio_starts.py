"""New-game entry configuration, separate from player save/review positions."""
import copy
import json
import studio_layouts

DEFAULTS={'version':1,'profiles':{
    'firered':dict(enabled=False,map='PalletTown_PlayersHouse_2F',x=6,y=6,facing='down',heal_location=None),
    'johto':dict(enabled=False,map='Johto_NewBarkTown',x=8,y=10,facing='down',heal_location=None),
}}
def path(root):return root/'assets/editor/start-points.json'
def attach(root,state,digest):
    source=path(root);raw=source.read_bytes() if source.exists() else b''
    doc=json.loads(raw) if raw else copy.deepcopy(DEFAULTS)
    if doc.get('version')!=1 or set(doc.get('profiles',{}))!={'firered','johto'}:raise ValueError('出生点配置格式无效')
    state['docs'][source]=doc;state['tables']['starts']=doc['profiles'];digest.update(str(source).encode()+raw)

def validate(root,id,value,state):
    if id not in ('firered','johto') or not isinstance(value,dict) or not {'enabled','map','x','y','facing','heal_location'}<=set(value) or set(value)-{'enabled','map','x','y','facing','heal_location','party','bag','money'}:raise ValueError('出生点需要 firered / johto 配置和完整字段')
    if type(value['enabled']) is not bool or value['facing'] not in ('up','down','left','right'):raise ValueError('出生点启用状态或朝向无效')
    name=value['map'];info=state['registry'].get(name) if isinstance(name,str) else None
    if not info:raise ValueError('出生点地图不存在')
    if id=='johto' and not name.startswith('Johto_'):raise ValueError('城都试玩出生点需要城都地图')
    layout=state['overlays']['maps'].get(name,{})
    if 'blocks' not in layout:layout=studio_layouts.effective(root,name,info)
    x,y=value['x'],value['y']
    if type(x) is not int or type(y) is not int or not 0<=x<layout['width'] or not 0<=y<layout['height']:raise ValueError('出生点坐标超出地图')
    if value['enabled']:
        if (layout['blocks'][y*layout['width']+x]>>10)&3:raise ValueError('出生点位于不可通行格')
        events=state['events'][name]
        if any(e.get('x')==x and e.get('y')==y for group in ('objects','warps') for e in events.get(group,[])):raise ValueError('出生点不能与 NPC 或出入口重叠')
    heal=value['heal_location']
    if heal is not None and (not isinstance(heal,str) or heal not in state['tables']['heal_locations']):raise ValueError('出生点绑定的复活点不存在')

    money=value.get('money')
    if money is not None and (type(money) is not int or not 0<=money<=999999):raise ValueError('初始资金需要 0–999999 或 null')
    items={item['name']:item for item in state['tables']['items']}
    party=value.get('party')
    if party is not None:
        if not isinstance(party,list) or len(party)>6:raise ValueError('初始队伍最多 6 位，null 表示沿用默认')
        species={r['name'] for r in state['tables']['species'] if r['name']!='NONE'}
        moves={r['name'] for r in state['tables']['moves'] if r['name']!='NONE'}
        for mon in party:
            if not isinstance(mon,dict) or not {'species','level'}<=set(mon) or set(mon)-{'species','level','moves','held_item'}:raise ValueError('初始队员字段无效')
            if not isinstance(mon['species'],str) or mon['species'] not in species or type(mon['level']) is not int or not 1<=mon['level']<=100:raise ValueError('初始队员物种或等级无效')
            selected=mon.get('moves')
            if selected is not None and (not isinstance(selected,list) or len(selected)>4 or any(not isinstance(m,str) or m not in moves for m in selected) or len(set(selected))!=len(selected)):raise ValueError('初始招式需要最多 4 个有效且不重复的招式，null 表示按等级学习')
            held=mon.get('held_item')
            if held is not None and (not isinstance(held,str) or held not in items or held=='NONE'):raise ValueError('初始携带道具不存在')
    bag=value.get('bag')
    if bag is not None:
        if not isinstance(bag,list) or len(bag)>186:raise ValueError('初始背包格式或数量无效')
        counts={};pockets={}
        for row in bag:
            if not isinstance(row,dict) or set(row)!={'item','quantity'} or not isinstance(row.get('item'),str) or row['item'] not in items or row['item']=='NONE':raise ValueError('初始背包道具不存在')
            if type(row['quantity']) is not int or not 1<=row['quantity']<=999:raise ValueError('初始背包数量需要 1–999')
            if row['item'] in counts:raise ValueError('初始背包道具不能重复')
            counts[row['item']]=row['quantity']
        # The runtime adds cases automatically for their pockets.
        for name in list(counts):
            pocket=items[name].get('pocket')
            if pocket in ('TM_CASE','BERRY_POUCH'):counts.setdefault(pocket,1)
        limits={'ITEMS':42,'KEY_ITEMS':30,'POKE_BALLS':13,'TM_CASE':58,'BERRY_POUCH':43}
        for name in counts:
            pocket=items[name].get('pocket');pockets[pocket]=pockets.get(pocket,0)+1
        if any(count>limits.get(pocket,186) for pocket,count in pockets.items()):raise ValueError('初始背包超过口袋容量（包含自动附带的收纳盒）')
