"""Author the Easy Chat picker without modifying native identities or old mail text."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,re
MODES=('always','seen','league','national','hidden')
def path(root):return root/'assets/editor/easy-chat.json'
def library(root):return json.loads(path(root).read_text()) if path(root).exists() else dict(version=1,groups={},aliases={})
def identity(key):
 if not isinstance(key,str) or not re.fullmatch(r'[A-Z][A-Z0-9_]{0,63}',key):raise ValueError('词组标识需要1–64个大写字母、数字或下划线')
def native(root):
 # The live writer retains original numeric IDs and unsorted source positions.
 # The older display-only bank has a different order and swaps Pokemon groups.
 path=root/'assets/easy_chat_native/writer-groups.json'
 if not path.exists():path=root/'assets/easy_chat/words.json'
 return {('POKEMON2'if g['id']=='POKEMON_2'else g['id']):g for g in json.loads(path.read_text())}
def group_ids(root,document=None):
 doc=library(root)if document is None else document
 base=native(root);result=dict(doc.get('group_ids',{}));used=set(range(len(base)))
 for key,value in result.items():
  if key in base or type(value)is not int or not len(base)<=value<128 or value in used:raise ValueError('自制词组原生编号无效或重复')
  used.add(value)
 for key in sorted(set(doc['groups'])-set(base)):
  if key not in result:
   value=next((i for i in range(len(base),128)if i not in used),None)
   if value is None:raise ValueError('词组最多128个')
   result[key]=value;used.add(value)
 return result

def default_mode(key):return 'seen' if key=='POKEMON' else 'national' if key in ('POKEMON2','POKEMON_2') else 'league' if key in ('EVENTS','MOVE_1','MOVE_2') else 'hidden' if key=='TRENDY_SAYING' else 'always'
def entries(root):
 result={k:dict(id=k,name=g['name'],words=g['words'],availability=default_mode(k),hidden_words=[]) for k,g in native(root).items()};result.update(copy.deepcopy(library(root)['groups']));return result
def version(studio):return studio.revision(path(studio.ROOT).read_bytes())
def read(studio,key):
 identity(key);value=entries(studio.ROOT).get(key)
 return dict(value=value,revision=version(studio) if value is not None else 'new',source='assets/editor/easy-chat.json',choices=dict(availability=list(MODES)),resources=dict(cards=[]))
def text(studio,s,limit):
 if not isinstance(s,str) or not s.strip() or s!=s.strip() or len(s)>32 or any(ord(c)<32 for c in s):raise ValueError('词库文字需要1–32个单行字符，不含首尾空格')
 cm=json.loads((studio.ROOT/'assets/font/charmap.json').read_text());widths=(studio.ROOT/'assets/font/latin_widths.bin').read_bytes()
 if any(c not in cm for c in s) or sum(widths[cm[c]] for c in s)>limit:raise ValueError(f'词库文字含不支持字符或超过{limit}像素')
def conflicts(key,value,old,groups,aliases):
 before=(old or {}).get('words',[])
 for i,word in enumerate(value['words']):
  if i<len(before) and word==before[i]:continue
  if any(k!=key and word in g['words'] for k,g in groups.items()):raise ValueError('新增或修改的短语不能与其他词组重复：'+word)
  if any(word in a and (k!=key or a[word]!=i) for k,a in aliases.items()):raise ValueError('旧短语身份不能分配给其他词组或编号：'+word)

def validate_scopes(studio,overrides):
 updates={k:v for (t,k),v in overrides.items() if t=='easy-chat'}
 if not updates:return
 baseline=entries(studio.ROOT);groups=copy.deepcopy(baseline);groups.update(updates)
 if len(groups)>128:raise ValueError('词组最多128个')
 for key,value in updates.items():
  validate(studio,key,value,baseline.get(key));conflicts(key,value,baseline.get(key),groups,library(studio.ROOT).get('aliases',{}))

def validate(studio,key,value,old=None):
 identity(key)
 if not isinstance(value,dict) or set(value)!={'id','name','words','availability','hidden_words'} or value['id']!=key:raise ValueError('词组需要名称、短语、可见条件和隐藏编号')
 if value['availability'] not in MODES:raise ValueError('未知词组可见条件')
 old=entries(studio.ROOT).get(key) if old is None else old
 if old is None or value['name']!=old['name']:text(studio,value['name'],78)
 words=value['words'];before=(old or {}).get('words',[])
 if not isinstance(words,list) or not len(before)<=len(words)<=512 or any(not isinstance(w,str) for w in words) or len(set(words))!=len(words):raise ValueError('短语最多512项，不能重复或缩短；停用请使用隐藏编号')
 original=native(studio.ROOT).get(key,{})
 ids=original.get('word_ids')
 if ids:
  capacity=len(ids)+511-max(i&511 for i in ids)
  if len(words)>capacity:raise ValueError('短语数量超过此原生词组剩余的稳定编号')
 elif group_ids(studio.ROOT).get(key)==127 and len(words)>511:raise ValueError('FFFF空短语编号不可占用')
 for i,w in enumerate(words):
  if i>=len(before) or w!=before[i]:text(studio,w,79)
 hidden=value['hidden_words']
 if not isinstance(hidden,list) or any(type(i)is not int or not 0<=i<len(words) for i in hidden) or len(set(hidden))!=len(hidden):raise ValueError('隐藏短语编号需要有效且不重复的0起始整数')
 aliases=library(studio.ROOT).get('aliases',{}).get(key,{})
 for i,w in enumerate(words):
  if w in aliases and aliases[w]!=i:raise ValueError('旧短语身份不能分配给其他编号：'+w)
  if w in before and before.index(w)!=i:raise ValueError('短语编号不可重排；请原位编辑或追加')
 conflicts(key,value,old,entries(studio.ROOT),library(studio.ROOT).get('aliases',{}))
 if old is None and len(entries(studio.ROOT))>=128:raise ValueError('词组最多128个')
 return value
def save(studio,key,value,expected):
 old=entries(studio.ROOT).get(key)
 if expected!=('new' if old is None else version(studio)):raise FileExistsError('词库已变化，请重新载入')
 validate(studio,key,value,old);p=path(studio.ROOT);raw=p.read_bytes();doc=library(studio.ROOT);aliases=doc.setdefault('aliases',{}).setdefault(key,{})
 for i,w in enumerate((old or {}).get('words',[])):
  if value['words'][i]!=w:aliases[w]=i
 doc['group_ids']=group_ids(studio.ROOT,doc)
 if key not in native(studio.ROOT) and key not in doc['group_ids']:
  used=set(doc['group_ids'].values());base=len(native(studio.ROOT))
  doc['group_ids'][key]=next((i for i in range(base,128)if i not in used),None)
  if doc['group_ids'][key] is None:raise ValueError('词组最多128个')
 doc['groups'][key]=copy.deepcopy(value)
 return studio.write_checked(p,(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode(),studio.revision(raw))
