"""Read-only asynchronous battle and field previews rendered by the native engine."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,hashlib,json,os,re,shutil,subprocess,threading,uuid
from pathlib import Path
from urllib.parse import urlencode
import studio_move_animations as animations

JOBS={};LOCK=threading.RLock();BUILD_LOCK=threading.Lock();BUILT=None

def fingerprint(root):
 entries=[]
 for p in [root/'Cargo.toml',root/'Cargo.lock',*root.glob('crates/*/Cargo.toml'),*root.glob('crates/*/src/**/*.rs'),*root.glob('assets/**/*')]:
  if p.is_file():
   stat=p.stat();entries.append((str(p.relative_to(root)),stat.st_size,stat.st_mtime_ns))
 return hashlib.sha256(json.dumps(sorted(entries)).encode()).hexdigest()

def prepare(studio,data):
 if isinstance(data,dict) and data.get('kind')=='field':return prepare_field(studio,data)
 if not isinstance(data,dict) or set(data)-{'id','value','context','doubles','attacker','target','turn','max_frames','species','levels'}:raise ValueError('动画预览参数无效')
 key=data.get('id');studio.studio_moves.identifier(key);value=copy.deepcopy(data.get('value'));animations.validate(studio,value)
 doubles=data.get('doubles',False)
 if type(doubles) is not bool:raise ValueError('单双打设置需要布尔值')
 actor_species=data.get('species',['CHARMANDER','RATTATA','PIDGEY','MEOWTH']);levels=data.get('levels',[25]*4)
 if not isinstance(actor_species,list) or len(actor_species)!=4 or not isinstance(levels,list) or len(levels)!=4:raise ValueError('预览队伍需要固定四个种族及等级')
 for name in actor_species:studio.studio_species.identifier(name)
 if any(type(n)is not int or not 1<=n<=100 for n in levels):raise ValueError('预览等级需要1–100的整数')
 config=dict(doubles=doubles,species=copy.deepcopy(actor_species),levels=copy.deepcopy(levels))
 for name,default,maximum in [('attacker',0,3 if doubles else 1),('target',1,3 if doubles else 1),('turn',0,255),('max_frames',1200,2000)]:
  n=data.get(name,default)
  if type(n) is not int or not (1 if name=='max_frames' else 0)<=n<=maximum:raise ValueError('预览 '+name+' 范围无效')
  config[name]=n
 doc=copy.deepcopy(studio.table_root(animations.TABLE)[2])
 if not value['enabled']:
  source=key if key in doc['moves'] else value.get('template')
  if source not in doc['moves']:raise ValueError('预览原作动画需要有效的原作／模板来源')
  value=animations.expand(doc,source)
 names={n:'StudioPreview_'+n for n in value['labels']}
 for name,body in value['labels'].items():
  body=copy.deepcopy(body)
  for row in body:
   for i in animations.TARGETS.get(row[0],()):row[i+1]=names[row[i+1]]
  doc['labels'][names[name]]=body;doc['label_order'].append(names[name])
 doc['moves']['STUDIO_PREVIEW']=dict(id=0,entry=names[value['entry']])
 rows=studio.table_root('moves')[3];owner=next((r for r in rows if r['name']==key),None)
 context=data.get('context',{})
 if not isinstance(context,dict):raise ValueError('预览上下文需要对象')
 for d in context.get('drafts',[]):
  if isinstance(d,dict) and d.get('table')=='moves' and isinstance(d.get('value'),dict) and d['value'].get('name')==key:owner=d['value']
 snapshot=resources(studio,context,actor_species)
 for i,name in enumerate(actor_species[:4 if doubles else 2]):require_art(studio,snapshot,name,'back' if i%2==0 else 'front')
 config.update(db=doc,power=min(255,max(0,int((owner or {}).get('power',50)))))
 config['resources']=snapshot
 return config

def resources(studio,context,names):
 from studio_draft_links import DraftLinks
 from studio_resource_view import ResourceView
 import studio_assets,studio_species_art,studio_battle_art,studio_screen_art,studio_ui_art,studio_ui_tiles,studio_player_art
 links=DraftLinks(studio,context);overrides={k:d['value'] for k,d in links.local.items()};view=ResourceView(studio.ROOT,overrides,links.check_resource)
 assets={key:row for (table,key),row in overrides.items() if table=='assets'}
 for asset,row in assets.items():
  links.check_resource('assets',asset)
  if not links.removed(row):studio_assets.validate(row)
 for module in (studio_battle_art,studio_screen_art,studio_ui_art,studio_ui_tiles,studio_player_art,__import__('studio_tileset_animation_art')):module.validate_library(studio.ROOT,assets)
 bundles=view.bundles();species={};species_rows=[];templates={}
 for name in dict.fromkeys(names):
  row=view.row('species',name)
  if not row or links.removed(row):raise ValueError('预览角色已被移除：'+name)
  row=copy.deepcopy(row);row.setdefault('cry',name)
  for field in studio_species_art.FIELDS:row.setdefault(field,'')
  old=studio.read_record('species',name)['value']
  if old and (old.get('studio_retired') or old.get('template_species')!=row.get('template_species')):raise ValueError('预览不能恢复退役种族或更换已有种族模板')
  extra_abilities=[v.get('name') for (table,key),v in overrides.items() if table=='abilities' and isinstance(v,dict) and not links.removed(v)]
  if row.get('template_species'):studio.studio_species.validate(studio,row,bundles,extra_abilities=extra_abilities)
  else:studio.validate_record_value('species',old,row,extra_assets=bundles,extra_abilities=extra_abilities)
  if row.get('name')!=name or name=='NONE' or row.get('studio_retired'):raise ValueError('预览角色标识与记录不一致')
  species_rows.append(copy.deepcopy(row))
  if row.get('template_species'):templates[name]=row['template_species']
  fields={field:row.get(field,'') for field in studio_species_art.FIELDS}
  for field,size in studio_species_art.FIELDS.items():
   binding=fields[field]
   if not isinstance(binding,str):raise ValueError('预览图片绑定需要文本')
   if binding:
    art=view.art('species',binding)
    if not art or art['size']!=size:raise ValueError('预览图片绑定缺少兼容素材：'+name+' / '+field)
  species[name]=fields
 return dict(library=dict(version=1,tilesets=bundles),species_art=species,species_rows=species_rows,species_templates=templates)


def prepare_field(studio,data):
 import studio_field_animation
 if set(data)-{'kind','id','value','context','indoor','species','max_frames'} or data.get('id')!='overview':raise ValueError('秘传技预览参数无效')
 value=copy.deepcopy(data.get('value'));studio_field_animation.validate(studio,value)
 indoor=data.get('indoor',False);species=data.get('species','CHARMANDER');maximum=data.get('max_frames',2000)
 if type(indoor)is not bool:raise ValueError('秘传技预览场景无效')
 studio.studio_species.identifier(species)
 if type(maximum)is not int or not 1<=maximum<=2000:raise ValueError('预览 max_frames 范围无效')
 context=data.get('context',{})
 if not isinstance(context,dict):raise ValueError('预览上下文需要对象')
 snapshot=resources(studio,context,[species]);require_art(studio,snapshot,species,'front')
 return dict(kind='field',settings=value,indoor=indoor,species=species,max_frames=maximum,resources=snapshot)

def require_art(studio,snapshot,name,side):
 row=next(r for r in snapshot['species_rows'] if r['name']==name);native=row.get('template_species',name)
 index=json.loads((studio.ROOT/'assets'/('battle_fronts.json' if side=='front' else 'battle_backs.json')).read_text())
 if not row.get(side+'_sprite') and native!='UNOWN' and native.lower() not in index:raise ValueError('预览角色缺少'+('正面' if side=='front' else '背面')+'图片，请先绑定64×64图片：'+name)

def get(id):
 with LOCK:
  if id not in JOBS:raise ValueError('动画预览已过期，请重新生成')
  return copy.deepcopy({k:v for k,v in JOBS[id].items() if not k.startswith('_')})

def image(id,index):
 with LOCK:
  if id not in JOBS or JOBS[id]['running'] or JOBS[id].get('error'):raise ValueError('预览画面尚未就绪')
  job=JOBS[id];names=job['_images']
  if type(index) is not int or not 0<=index<len(names):raise ValueError('预览画面编号无效')
  return (job['_path']/names[index]).read_bytes()

def start(studio,data):
 config=prepare(studio,data)
 with LOCK:
  if sum(j['running'] for j in JOBS.values())>=2:raise ValueError('已有两个动画预览在准备，请稍候')
  for key in list(JOBS):
   if len(JOBS)<6:break
   if not JOBS[key]['running']:shutil.rmtree(JOBS.pop(key)['_path'],ignore_errors=True)
  id=uuid.uuid4().hex;path=studio.ROOT/'target/studio-animation-previews'/id;path.mkdir(parents=True)
  JOBS[id]=dict(id=id,running=True,phase='准备实际引擎预览',error=None,_path=path)
 threading.Thread(target=run,args=(studio.ROOT,id,config),daemon=True).start();return get(id)

def phase(id,text):
 with LOCK:JOBS[id]['phase']=text

def binary(root,id):
 global BUILT
 override=os.environ.get('STUDIO_PREVIEW_BINARY')
 if override:
  p=Path(override).resolve()
  if not p.is_file():raise ValueError('预览引擎不存在')
  return p
 target=root/'target/studio-audio-runtime';p=target/'debug/studio-animation-preview';signature=fingerprint(root)
 with BUILD_LOCK:
  if BUILT!=(str(root),signature) or not p.is_file():
   phase(id,'首次或资源更新：编译预览引擎')
   with (JOBS[id]['_path']/'build.log').open('w') as log:
    result=subprocess.run(['cargo','build','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--no-default-features','--features','studio-preview','--bin','studio-animation-preview'],env={**os.environ,'CARGO_TARGET_DIR':str(target)},stdout=log,stderr=subprocess.STDOUT,timeout=300)
   if result.returncode:raise ValueError('预览引擎编译失败；日志：'+str(JOBS[id]['_path']/'build.log'))
   BUILT=(str(root),signature)
 return p

def run(root,id,config):
 try:
  exe=binary(root,id);phase(id,'实际引擎渲染草稿');path=JOBS[id]['_path']
  with (path/'render.log').open('w') as log:result=subprocess.run([str(exe),str(path)],input=json.dumps(config),text=True,stdout=log,stderr=subprocess.STDOUT,timeout=90)
  if result.returncode:raise ValueError('动画渲染失败，请检查回调参数；日志：'+str(path/'render.log'))
  meta=json.loads((path/'meta.json').read_text());images=meta['images']
  if meta.get('version')!=1 or meta.get('width')!=240 or meta.get('height')!=160 or not 1<=len(images)<=2001 or any(not re.fullmatch(r'frame_[0-9]{4}\.png',name) for name in images) or not 1<=len(meta['frames'])<=2001 or any(type(i) is not int or not 0<=i<len(images) for i in meta['frames']):raise ValueError('预览引擎返回了无效画面')
  native=json.loads((root/'assets/sfx/index.json').read_text())['ses'];sounds={row['id']:row['name'] for row in native}
  for event in meta['sfx']:
   event['name']=sounds.get(event['song'],'SE '+str(event['song']))
   if event['song'] in sounds:event['audio']='/api/studio/audio?'+urlencode(dict(kind='sfx',id=sounds[event['song']]))
  with LOCK:
   JOBS[id].update(running=False,phase='预览已就绪',result={**meta,'images':['/api/studio/animation-preview-frame?'+urlencode(dict(id=id,image=i)) for i in range(len(images))]},_images=images)
 except Exception as e:
  with LOCK:JOBS[id].update(running=False,phase='预览失败',error=str(e))
