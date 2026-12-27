"""Static field composition follows game.rs: map, objects, non-Covered tops."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64,io
from PIL import Image

def decode(url):return Image.open(io.BytesIO(base64.b64decode(url.split(',',1)[1]))).convert('RGBA')
def objects(image,npcs,foreground=None):
 # Native equal-row ties put earlier object/OAM entries in front.
 for npc in sorted(reversed(npcs),key=lambda n:n['y']):
  if npc.get('missing'):continue
  sprite=decode(npc['image']);image.alpha_composite(sprite,(npc['x']*16-(npc['width']-16)//2,npc['y']*16+16-npc['height']))
 if foreground is not None:image.alpha_composite(foreground)
 return image

def foreground(studio,info,value):
 atlas,_=studio.atlas(info,value.get('extra',[]),foreground=True,mounts=value.get('custom_tilesets',[]));layers=studio.metatile_layers(info,value.get('extra',[]),value.get('custom_tilesets',[]));w,h=value['width'],value['height'];image=Image.new('RGBA',(w*16,h*16));tiles={}
 for i,block in enumerate(value['blocks']):
  mt=block&1023
  if layers.get(mt,0)==1:continue
  if mt not in tiles:tiles[mt]=atlas.crop((mt%16*16,mt//16*16,mt%16*16+16,mt//16*16+16))
  image.alpha_composite(tiles[mt],(i%w*16,i//w*16))
 return image
