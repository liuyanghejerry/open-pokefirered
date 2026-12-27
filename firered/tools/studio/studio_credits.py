"""Ordered staff pages share one revision, so inserts cannot retarget later edits."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,hashlib,json,re

CLEAR_TO=re.compile(r'\{CLEAR_TO 0x[0-9A-Fa-f]{1,2}\}')

def codes(line,charmap):
    result=[]
    while line:
        if line.startswith('PKMN'):result.extend((0x53,0x54));line=line[4:]
        else:result.append(charmap[line[0]]);line=line[1:]
    return result

def identity(key):
    if key!='overview':raise ValueError('职员表目标应为 overview')

def validate(root,value):
    if not isinstance(value,dict) or set(value)!={'pages'} or not isinstance(value['pages'],list) or len(value['pages'])>256:raise ValueError('职员表需要 pages 列表，最多 256 页；空列表直接显示片尾')
    charmap=json.loads((root/'assets/font/charmap.json').read_text());widths=(root/'assets/font/latin_widths.bin').read_bytes()
    ids=set()
    for index,page in enumerate(value['pages']):
        if not isinstance(page,dict) or not {'title','names'}<=set(page)<={'id','title','names'}:raise ValueError('每页需要 title 和 names，可保留 id')
        if 'id' in page:
            id=page['id']
            if not isinstance(id,str) or not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]{0,63}',id) or id in ids:raise ValueError('职员页标识必须合法且不重复')
            ids.add(id)
        rows=[]
        for field in ('title','names'):
            text=page[field]
            if not isinstance(text,str) or len(text)>2048:raise ValueError('职员表文本需为最多 2048 字符的字符串')
            lines=text.split('\n')
            if len(lines)>7:raise ValueError(f'第 {index+1} 页最多 7 行，空行也占位置')
            for line in lines:
                visible=CLEAR_TO.sub('',line)
                if any(c not in charmap or len(c)!=1 for c in visible):raise ValueError(f'第 {index+1} 页包含游戏字体不支持的字符或控制码')
                if sum(widths[code]+1 for code in codes(visible,charmap))>224:raise ValueError(f'第 {index+1} 页文字超过 224 像素，请换行')
            rows.append(lines)
        if any(a.strip() and b.strip() for a,b in zip(*rows)):raise ValueError(f'第 {index+1} 页职位和姓名不能占用同一行；请用空行对齐')

def normalize(root,value,previous=None):
    """Upgrade ID-less imports without using array positions as identities.

    Unchanged unique legacy text can retain its old identity. A changed or
    inserted ID-less page receives a deterministic new identity instead of
    silently retargeting a future timeline reference.
    """
    validate(root,value);result=copy.deepcopy(value)
    previous=previous.get('pages',[]) if isinstance(previous,dict) else []
    used={p['id'] for p in result['pages'] if 'id' in p}
    for page in result['pages']:
        if 'id' in page:continue
        matches=[p['id'] for p in previous if isinstance(p,dict) and p.get('id') not in used and p.get('title')==page['title'] and p.get('names')==page['names'] and p.get('id')]
        if len(matches)>1:raise ValueError('旧草稿有多个相同文本的页面，请在导入时提供明确的 id')
        if matches:id=matches[0]
        else:
            digest=hashlib.sha256(json.dumps([page['title'],page['names']],ensure_ascii=False).encode()).hexdigest()[:20];base='staff_'+digest;id=base;counter=1
            while id in used:id=f'{base}_{counter}';counter+=1
        page['id']=id;used.add(id)
    validate(root,result);return result


def read(studio,key):
    identity(key);path,raw,_,pages=studio.table_root('credits')
    pages=copy.deepcopy(pages)
    for index,page in enumerate(pages):page.setdefault('id',f'native_{index:03}')
    validate(studio.ROOT,dict(pages=pages))
    resources=dict(cards=[]);timeline=studio.ROOT/'assets/credits_timeline.json'
    if timeline.exists():
        doc=json.loads(timeline.read_text());resources['timeline_enabled']=doc.get('enabled',False);usage={}
        for index,command in enumerate(doc.get('commands',[])):
            if command.get('kind') in ('staff','legacy'):usage.setdefault(command.get('page'),[]).append(index+1)
        resources['timeline_usage']=usage
    return dict(value=dict(pages=pages),revision=studio.revision(raw),source=str(path.relative_to(studio.ROOT)),choices={},resources=resources)

def save(studio,key,value,expected,overrides=None):
    identity(key);value=normalize(studio.ROOT,value,read(studio,key)['value'])
    studio.studio_credits_timeline.validate_scopes(studio,{**(overrides or {}),('credits','overview'):value})
    path=studio.table_root('credits')[0]
    return studio.write_checked(path,(json.dumps(value['pages'],ensure_ascii=False,indent=2)+'\n').encode(),expected)
