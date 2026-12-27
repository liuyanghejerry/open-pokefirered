"""Per-map native palette edits; raw material signatures and library art stay intact."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,re
KEY='_studio_palette_overrides'
def validate(value):
 if not isinstance(value,dict)or len(value)>13:raise ValueError('地图调色板需要0–12号色板对象')
 out={}
 for bank,colors in value.items():
  if not isinstance(bank,str)or not bank.isdecimal()or str(int(bank))!=bank or not 0<=int(bank)<13 or not isinstance(colors,dict)or not colors or len(colors)>15:raise ValueError('无效地图色板编号或颜色列表')
  out[bank]={}
  for ink,color in colors.items():
   if not isinstance(ink,str)or not ink.isdecimal()or str(int(ink))!=ink or not 1<=int(ink)<=15 or not isinstance(color,str)or not re.fullmatch(r'#[0-9a-fA-F]{6}',color):raise ValueError('颜色索引需要1–15及#RRGGBB；0保持透明')
   out[bank][ink]=color.lower()
 return out

def overrides(value):return (value.get('source_document')or{}).get('palette_overrides',{})if 'source_document'in value else value.get('palette_overrides',{})
def info(base,value):return dict(base,**{KEY:validate(overrides(value))})
def raw(base):
 data=bytearray(base['palettes'].read_bytes())
 for bank,colors in validate(base.get(KEY,{})).items():
  for ink,color in colors.items():
   offset=int(bank)*64+int(ink)*4
   if offset+4>len(data):raise ValueError('地图原生调色板数据不完整')
   data[offset:offset+3]=bytes.fromhex(color[1:])
 return data

def graphics(base,mounted):
 out=copy.deepcopy(mounted);data=raw(base)
 overrides=[dict(bank=int(bank),colors=[list(data[int(bank)*64+i*4:int(bank)*64+i*4+4])for i in range(16)])for bank in base.get(KEY,{})]
 occupied={p['bank']for p in out.get('palettes',[])}
 if occupied&{p['bank']for p in overrides}:raise ValueError('原生改色与自制素材色板分配冲突')
 out['palettes']=overrides+out.get('palettes',[]);return out

def patch(value,args):
 out=copy.deepcopy(value);doc=out['source_document']if 'source_document'in out else out;current=validate(doc.get('palette_overrides',{}))
 if args.get('restore')is True:
  if set(args)not in ({'restore'},{'restore','bank'}):raise ValueError('恢复配色只指定restore和可选bank')
  if 'bank'in args:
   bank=args['bank']
   if type(bank)is not int or not 0<=bank<13:raise ValueError('色板编号需要0–12')
   current.pop(str(bank),None)
  else:current={}
 else:
  if set(args)!={'bank','colors'}or type(args['bank'])is not int or not 0<=args['bank']<13:raise ValueError('需要bank和colors')
  bank=str(args['bank']);colors=validate({bank:args['colors']})[bank];current.setdefault(bank,{}).update(colors)
 if current:doc['palette_overrides']=current
 else:doc.pop('palette_overrides',None)
 return out

def catalog(base):
 data=base['palettes'].read_bytes()
 return [['#'+data[b*64+i*4:b*64+i*4+3].hex()for i in range(16)]for b in range(13)]
