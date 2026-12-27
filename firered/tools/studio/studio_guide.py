"""Read-only, lossless section access to the current Studio authoring guide."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import re


def sections(text):
    lines=text.splitlines(keepends=True)
    starts=[];fence=None
    for index,line in enumerate(lines):
        marker=re.match(r'^\s{0,3}(`{3,}|~{3,})',line)
        if marker:
            token=marker[1]
            if fence is None:fence=token
            elif token[0]==fence[0] and len(token)>=len(fence):fence=None
            continue
        if fence is not None:continue
        heading=re.match(r'^(#{1,6})\s+(.+?)\s*#*\s*$',line.rstrip('\n'))
        if heading:starts.append((index,len(heading[1]),heading[2]))
    if not starts or starts[0][0]>0:starts.insert(0,(0,0,'Introduction'))
    result=[]
    for i,(begin,level,title) in enumerate(starts):
        end=starts[i+1][0] if i+1<len(starts) else len(lines)
        body=''.join(lines[begin:end])
        result.append(dict(id=f's{i+1}',title=title,level=level,line=begin+1,characters=len(body),body=body))
    return result


def read(path,id=None):
    rows=sections(path.read_text())
    if id is None:return dict(source=str(path),sections=[{k:v for k,v in row.items() if k!='body'} for row in rows])
    for row in rows:
        if row['id']==id:return dict(source=str(path),**row)
    raise ValueError('Unknown guide section; run guide to read the current index')


def select_schema(schema,keys):
    if not keys:return schema
    unknown=set(keys)-schema.keys()
    if unknown:raise ValueError('Unknown schema sections: '+', '.join(sorted(unknown)))
    return {key:schema[key] for key in dict.fromkeys(keys)}
