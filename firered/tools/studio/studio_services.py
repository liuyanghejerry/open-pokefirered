"""Healing/respawn content backed by the runtime's heal-location table."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import re
import copy

def path(root):return root/'assets/heal_locations.json'
def attach(root,state,digest):
    source=path(root);raw=source.read_bytes();doc=json.loads(raw)
    state['docs'][source]=doc;state['tables']['heal_locations']=doc['locations'];digest.update(str(source).encode()+raw)
def template(state,id):
    value=copy.deepcopy(state['tables']['heal_locations'][id]);value['recovery_script']='';return value

def validate(id,value,state):
    if id.startswith('HEAL_LOCATION_'):raise ValueError('复活点标识填写后缀，不含 HEAL_LOCATION_')
    if not re.fullmatch(r'[A-Z][A-Z0-9_]*',id):raise ValueError('复活点标识需要大写字母、数字和下划线')
    if not isinstance(value,dict) or not {'map','x','y','center','respawn','healer'}<=set(value) or set(value)-{'map','x','y','center','respawn','healer','recovery_script'}:raise ValueError('复活点字段无效')
    def position(name,x,y):
        info=state['registry'].get(name)
        if info is None:raise ValueError('复活点地图不存在')
        layer=state['overlays']['maps'].get(name,{})
        if type(x) is not int or type(y) is not int or not 0<=x<layer.get('width',info['width']) or not 0<=y<layer.get('height',info['height']):raise ValueError('复活点坐标超出地图')
    position(value['map'],value['x'],value['y'])
    respawn=value['respawn']
    if not isinstance(respawn,list) or len(respawn)!=2:raise ValueError('复活坐标需要 X/Y 两个整数')
    position(value['center'],*respawn)
    healer=value['healer']
    if healer is not None and (not isinstance(healer,str) or healer not in {o.get('local_id') for o in state['events'][value['center']].get('objects',[])}):raise ValueError('复活点治疗者不在目标地图')
    script=value.get('recovery_script')
    if script is not None and (not isinstance(script,str) or script and script not in state['tables']['scripts']):raise ValueError('复活后脚本不存在')
