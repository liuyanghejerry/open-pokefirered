"""Versioned native song-to-authored PCM bindings, leaving native identities intact."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,hashlib,json
import studio_audio_import as audio

def path(root):return root/'assets/editor/audio-bindings.json'
def read(root):
    p=path(root);raw=p.read_bytes() if p.exists() else b'{"version":1,"bindings":{}}\n'
    return dict(table='audio-bindings',id='overview',value=json.loads(raw),revision=hashlib.sha256(raw).hexdigest())
def native(root):
    result={}
    for kind,field in [('bgm','songs'),('sfx','ses')]:
        for row in json.loads((root/'assets'/kind/'index.json').read_text())[field]:result[row['name']]=dict(row,kind=kind)
    return result

def validate(root,value,overrides=None):
    if not isinstance(value,dict) or set(value)!={'version','bindings'} or type(value['version']) is not int or value['version']!=1 or not isinstance(value['bindings'],dict):raise ValueError('音频绑定需要 version=1 和 bindings 对象')
    targets=native(root);sources={r['name']:r for r in audio.library(root)['sounds']}
    for (table,name),v in (overrides or {}).items():
        if table=='audio':
            if isinstance(v,dict) and v.get('_studio_delete'):sources.pop(name,None)
            else:sources[name]=v
    for target,source in value['bindings'].items():
        if target not in targets:raise ValueError('请选择实际存在的原生音乐或音效：'+str(target))
        if not isinstance(source,str) or not isinstance(sources.get(source),dict):raise ValueError('绑定来源需要已保存或同组导入的自制音频：'+str(source))
        if sources[source]['kind']!=targets[target]['kind']:raise ValueError('原生音乐只能绑定自制音乐，原生音效只能绑定自制音效')
    return value

def bind(root,value,target,args,overrides=None):
    if not isinstance(args,dict) or set(args)!={'source'}:raise ValueError('音频绑定需要 source，null 恢复原作')
    if args['source'] is not None and not isinstance(args['source'],str):raise ValueError('source 需要自制音频标识或 null')
    if target not in native(root):raise ValueError('请选择实际存在的原生音乐或音效')
    out=copy.deepcopy(value)
    if args['source'] is None:out['bindings'].pop(target,None)
    else:out['bindings'][target]=args['source']
    validate(root,out,overrides);return out

def validate_scopes(studio,overrides):
    if not any(table in ('audio','audio-bindings') for table,key in overrides):return
    value=overrides.get(('audio-bindings','overview'),read(studio.ROOT)['value']);validate(studio.ROOT,value,overrides)

def save(root,value,expected):
    if read(root)['revision']!=expected:raise FileExistsError('原生音频绑定已变化，请重新载入')
    validate(root,value);p=path(root);p.parent.mkdir(parents=True,exist_ok=True);tmp=p.with_suffix('.tmp')
    try:tmp.write_text(json.dumps(value,ensure_ascii=False,indent=2)+'\n');tmp.replace(p)
    finally:tmp.unlink(missing_ok=True)
    return read(root)['revision']
