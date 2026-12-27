"""Unified script identities, preserving native file ownership and precedence."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json

FILES=('objects.json','triggers.json','map_scripts.json')

def sources(root):
    for name in FILES:
        path=root/'assets/scripts'/name
        if path.exists():
            raw=path.read_bytes()
            yield path,raw,json.loads(raw)

def records(root):
    result={}
    for _,_,doc in sources(root):
        for key,value in doc.get('scripts',{}).items():result.setdefault(key,value)
    return result

def source(root,key):
    for path,_,doc in sources(root):
        if key in doc.get('scripts',{}):return path
    return root/'assets/scripts/objects.json'

def attach(root,state,digest):
    rows={};origins={}
    for path,raw,doc in sources(root):
        if path not in state['docs']:
            state['docs'][path]=doc;digest.update(str(path).encode()+raw)
        for key,value in state['docs'][path].get('scripts',{}).items():
            if key not in rows:rows[key]=value;origins[key]=path
    state['tables']['scripts']=rows
    state['script_origins']=origins

def writes(root,state,changed,writes):
    keys={key for table,key in changed if table=='scripts'}
    if not keys:return
    objects=root/'assets/scripts/objects.json'
    # Authored-dispatch metadata remains in the object-script manifest.
    writes[objects]=state['docs'][objects]
    for key in keys:
        path=state['script_origins'].get(key,objects)
        doc=state['docs'][path]
        if key in state['tables']['scripts']:doc['scripts'][key]=state['tables']['scripts'][key]
        else:doc['scripts'].pop(key,None)
        writes[path]=doc
    for path in set(state['script_origins'].get(key,objects) for key in keys):
        doc=state['docs'][path]
        if 'compiled' in doc:doc['compiled']=len(doc['scripts'])
        if 'runnable' in doc:doc['runnable']=sum(bool(s.get('runnable')) for s in doc['scripts'].values())
