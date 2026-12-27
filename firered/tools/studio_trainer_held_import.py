"""Audit/restore only absent native held items on unchanged trainer parties."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parent; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,copy,hashlib,json,os,shutil,tempfile
from pathlib import Path
CORE=('species','level','iv','moves')

def reconcile(current,reference,known_items):
    result=copy.deepcopy(current);changes=[];conflicts=[];overrides=[]
    if len({r['id'] for r in current})!=len(current) or len({r['id'] for r in reference})!=len(reference):raise ValueError('duplicate trainer identities')
    by={r['id']:r for r in result}
    for native in reference:
        row=by.get(native['id']);expected=native['party']
        if row is None or not isinstance(row.get('party'),list) or len(row['party'])!=len(expected) or any(not isinstance(a,dict) or any(a.get(k)!=b[k] for k in CORE) for a,b in zip(row.get('party',[]),expected)):
            if any(m.get('held_item','NONE')!='NONE' for m in expected):conflicts.append(dict(trainer=native['id'],reason='missing or edited party; no slot identity guessed'))
            continue
        for slot,(mon,want) in enumerate(zip(row['party'],expected)):
            name=want.get('held_item','NONE')
            if 'held_item' in mon:
                if mon['held_item']!=name:overrides.append(dict(trainer=row['id'],slot=slot,configured=mon['held_item'],native=name))
                continue
            if name=='NONE':continue
            if name not in known_items:raise ValueError('unknown native held item '+name)
            mon['held_item']=name;changes.append(dict(trainer=row['id'],slot=slot,species=mon['species'],held_item=name))
    return result,changes,conflicts,overrides

def write_versioned(path,before,payload):
    temporary=None
    try:
        with tempfile.NamedTemporaryFile(dir=path.parent,prefix=path.name+'.held-import-',delete=False) as out:
            temporary=Path(out.name);out.write(payload);out.flush();os.fsync(out.fileno())
        shutil.copymode(path,temporary)
        if path.read_bytes()!=before:raise FileExistsError('trainer source changed; no overwrite')
        temporary.replace(path)
    finally:
        if temporary is not None:temporary.unlink(missing_ok=True)

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--reference',type=Path,required=True);p.add_argument('--trainers',type=Path,default=Path(__file__).resolve().parents[1]/'assets/trainers.json');p.add_argument('--output',type=Path,required=True);p.add_argument('--apply',action='store_true');a=p.parse_args();a.output.mkdir(parents=True,exist_ok=False)
    raw=a.trainers.read_bytes();reference=json.loads(a.reference.read_text());items=json.loads((a.trainers.parent/'items.json').read_text());current=json.loads(raw)
    result,changes,conflicts,overrides=reconcile(current,reference,{r['name'] for r in items if not r.get('studio_retired')})
    (a.output/'trainers.before.json').write_bytes(raw);payload=(json.dumps(result,indent=1)+'\n').encode()
    if a.apply and changes:write_versioned(a.trainers,raw,payload)
    report=dict(passed=not conflicts,applied=a.apply,changed=len(changes),changes=changes,conflicts=conflicts,preserved_explicit_overrides=overrides,before_sha256=hashlib.sha256(raw).hexdigest(),after_sha256=hashlib.sha256(a.trainers.read_bytes()).hexdigest(),scope='Only absent held_item on exact native party core matches; explicit values and authored/edited parties preserved.')
    (a.output/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps({k:v for k,v in report.items()if k not in ('changes','conflicts','preserved_explicit_overrides')}));raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
