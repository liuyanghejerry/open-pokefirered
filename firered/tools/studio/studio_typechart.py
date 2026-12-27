"""Editable attack-type rows backed by the runtime's sparse type chart."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json

def types(studio):
    return [name for name,index in json.loads((studio.ROOT/'assets/pokedex.json').read_text())['types'].items() if index!=255]

def rows(studio,document):
    names=types(studio);result={attack:{defense:10 for defense in names} for attack in names}
    for attack,defense,multiplier in document:
        if attack in result and defense in result[attack]:result[attack][defense]=multiplier
    return result

def validate(studio,value):
    if not isinstance(value,dict) or set(value)!=set(types(studio)):raise ValueError('属性相克行必须包含全部防守属性')
    if any(type(v) is not int or v not in (0,5,10,20) for v in value.values()):raise ValueError('属性倍率必须为 0、5、10、20（分别为 0、½、1、2 倍）')

def read(studio,key):
    path,raw,doc,records=studio.table_root('typechart')
    if key not in records:raise ValueError('未知攻击属性')
    return dict(value=records[key],revision=studio.revision(raw),source=str(path.relative_to(studio.ROOT)),choices={},resources=dict(cards=[]))

def save(studio,key,value,expected):
    path,raw,doc,records=studio.table_root('typechart')
    if studio.revision(raw)!=expected:raise FileExistsError('属性相克表已改变，请重新载入')
    if key not in records:raise ValueError('未知攻击属性')
    validate(studio,value)
    # Keep unrelated rows and their order intact; implicit entries mean neutral.
    result=[row for row in doc if row[0]!=key]
    result.extend([key,defense,multiplier] for defense,multiplier in value.items() if multiplier!=10)
    return studio.write_checked(path,(json.dumps(result,ensure_ascii=False,indent=2)+'\n').encode(),expected)
