"""Explicit pixel clusters for a rear three-quarter Spring Finch, not resized art."""
import json
from pathlib import Path
from PIL import Image, ImageDraw
HERE=Path(__file__).resolve().parent
P={'O':'#401810','D':'#406830','M':'#709848','L':'#c8d860','H':'#f0f098','C':'#fff0d0','S':'#f0d0a0','B':'#f88840','T':'#804020','W':'#ffffff'}
layers=[]
def layer(name,polygons,lines=()):
 im=Image.new('RGBA',(64,64));d=ImageDraw.Draw(im)
 for color,points in polygons:d.polygon(points,fill=P[color])
 for color,points in lines:d.line(points,fill=P[color],width=1)
 lut={tuple(bytes.fromhex(c[1:]))+(255,):k for k,c in P.items()}
 rows=[''.join(lut.get(im.getpixel((x,y)),'.') for x in range(64)) for y in range(64)]
 layers.append(dict(name=name,rows=rows))
layer('Tail leaves',[
 ('O',[(5,48),(16,50),(27,60),(27,63),(13,63),(8,58)]),
 ('L',[(7,50),(15,52),(24,60),(24,62),(14,61),(10,56)]),
 ('M',[(10,53),(16,55),(24,62),(18,62),(13,58)]),
 ('O',[(3,57),(11,56),(24,62),(24,63),(7,63)]),
 ('H',[(5,58),(11,58),(19,62),(8,62)]),
])
layer('Body and rump',[
 ('O',[(27,30),(42,30),(49,37),(52,45),(53,56),(51,63),(18,63),(16,58),(17,48),(22,39)]),
 ('M',[(28,32),(40,32),(47,38),(50,46),(51,56),(49,63),(20,63),(18,57),(19,48),(24,39)]),
 ('D',[(37,37),(46,39),(50,48),(51,56),(49,63),(29,63),(34,56),(36,48)]),
 ('L',[(26,36),(30,34),(33,36),(30,43),(25,47),(21,50),(22,43)]),
 ('C',[(48,41),(50,47),(51,56),(49,62),(46,63),(48,55)]),
 ('S',[(48,51),(48,58),(46,63),(43,63),(45,59)]),
])
layer('Head rear silhouette',[
 ('O',[(24,16),(34,14),(43,17),(48,21),(51,27),(53,28),(51,32),(49,36),(43,40),(32,39),(24,35),(20,30),(19,24),(21,20)]),
 ('M',[(24,18),(34,16),(42,19),(46,22),(49,28),(49,33),(44,37),(34,37),(25,33),(22,29),(21,24)]),
 ('L',[(24,19),(31,17),(36,18),(36,20),(29,22),(25,26),(22,26),(22,23)]),
 ('D',[(40,20),(46,24),(49,29),(48,34),(43,37),(34,37),(29,34),(36,34),(41,30),(43,25)]),
])
layer('Leaf crest',[
 ('O',[(29,20),(23,17),(20,13),(17,8),(17,3),(21,3),(26,6),(30,11),(32,16),(35,19)]),
 ('L',[(19,5),(22,5),(26,8),(29,12),(30,16),(28,18),(24,15),(22,11),(20,8)]),
 ('M',[(22,7),(25,9),(28,13),(30,17),(28,18),(25,15),(24,12)]),
 ('H',[(19,5),(21,5),(23,7),(22,9),(20,8)]),
 ('O',[(31,18),(32,13),(35,9),(40,6),(43,6),(42,11),(39,16),(36,20)]),
 ('L',[(33,17),(34,13),(37,10),(41,8),(40,12),(37,17),(35,18)]),
 ('M',[(34,16),(37,13),(40,10),(38,15),(35,18)]),
])
layer('Far cheek and beak',[
 ('O',[(46,24),(49,25),(51,29),(56,30),(59,33),(56,35),(51,34),(49,37),(45,38),(45,33)]),
 ('C',[(47,26),(49,28),(49,32),(48,35),(46,36),(46,32)]),
 ('S',[(48,33),(48,35),(46,36),(46,34)]),
 ('B',[(51,31),(55,31),(57,33),(53,33),(51,32)]),
 ('O',[(48,29),(49,29),(49,31),(48,31)]),
])
layer('Near wing feather clusters',[
 ('O',[(21,36),(28,35),(34,38),(38,43),(40,49),(42,55),(44,60),(42,63),(32,62),(24,58),(18,52),(16,45),(17,40)]),
 ('M',[(21,38),(28,37),(33,40),(36,44),(38,50),(40,56),(42,60),(40,61),(33,60),(25,56),(20,51),(18,45),(19,41)]),
 ('L',[(21,39),(26,38),(28,39),(25,41),(23,44),(20,44),(19,42)]),
 ('D',[(29,41),(32,43),(34,48),(38,54),(40,59),(36,58),(30,53),(24,50),(21,46),(24,47),(28,47)]),
 ('H',[(21,49),(25,52),(29,54),(33,57),(37,58),(40,60),(38,61),(32,59),(27,56),(23,54)]),
 ('D',[(21,54),(26,58),(31,61),(35,62),(32,62),(25,59)]),
], [('M',[(29,50),(32,52),(34,53)]),('L',[(20,41),(21,40),(23,40)])])
source=dict(width=64,height=64,palette=P,frames=[dict(name='rear-three-quarter',duration_ms=100,layers=layers)])
(HERE/'source.pixels.json').write_text(json.dumps(source,indent=2)+'\n')
# Studio uses the same designed pixels; no resampling, quantization or binding.
composite=Image.new('RGBA',(64,64))
for l in layers:
 im=Image.new('RGBA',(64,64))
 for y,row in enumerate(l['rows']):
  for x,c in enumerate(row):
   if c!='.':im.putpixel((x,y),tuple(bytes.fromhex(P[c][1:]))+(255,))
 composite=Image.alpha_composite(composite,im)
composite.save(HERE/'designed.png');composite.resize((384,384),Image.Resampling.NEAREST).save(HERE/'designed-preview.png')
colors=list(P.values());lut={tuple(bytes.fromhex(c[1:]))+(255,):i+1 for i,c in enumerate(colors)}
asset=dict(version=1,id='spring-finch-back',name='Spring Finch / rear pixel draft',palette=['#000000']+colors+['#000000']*(15-len(colors)),tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='finch-back',name='Spring Finch back',width=64,height=64,fps=6,frames=[[lut.get(pixel,0) for pixel in (composite.getpixel((x,y)) for y in range(64) for x in range(64))]])])
(HERE.parent/'finch-back-indexed.json').write_text(json.dumps(asset,indent=2)+'\n')
