"""Independent credits foreground-window and 8.8 BG reference from original assets.
Does not call the timeline affine/scaled/layer compositors for expected pixels.
"""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,re,sys
from pathlib import Path
from PIL import Image
import firered_studio as studio
import studio_credits_scenes as scenes
import studio_credits_timeline_preview as preview
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'scripts'))
from extract_credits_timeline import extract

def main():
 parser=argparse.ArgumentParser();parser.add_argument('--output',type=Path,required=True);args=parser.parse_args();out=args.output;out.mkdir(parents=True,exist_ok=True)
 source=studio.ROOT/'target/credits-layout-source';text=(source/'credits.c').read_text();doc,proof=extract(source/'credits.c',studio.map_registry(),True);resources=preview.Resources(studio);resources.packs=[]
 atlas=Image.open(source/'white_circle.png');palette=atlas.getpalette();layout=(source/'white_circle.bin').read_bytes();plane=Image.new('RGBA',(256,256))
 for y in range(256):
  for x in range(256):
   tile=layout[y//8*32+x//8];ink=atlas.getpixel((tile%8*8+x%8,tile//8*8+y%8));plane.putpixel((x,y),(*palette[ink*3:ink*3+3],255 if ink else 0))
 cases=0;screens=[];starts=[i for i,c in enumerate(doc['commands']) if c['kind']=='mon' and c['sprite'].startswith('species:') and c['duration']==40]
 for start in starts:
  name=doc['commands'][start]['sprite'][8:];body=re.search(r'sWindowTemplates_'+name.capitalize()+r'\[\]\s*=\s*\{(.*?)DUMMY_WIN_TEMPLATE',text,re.S)[1]
  windows=[tuple(map(int,m)) for m in re.findall(r'tilemapLeft\s*=\s*(\d+).*?tilemapTop\s*=\s*(\d+).*?width\s*=\s*(\d+).*?height\s*=\s*(\d+)',body,re.S)];assert len(windows)==3
  front=resources.front(studio,name);images=[front,scenes.art_image(studio,'credits_scene_'+name.lower()+'_1',[]),scenes.art_image(studio,'credits_scene_'+name.lower()+'_2',[])]
  for stage in range(6):
   for tick in (range(16) if stage==4 else [20] if stage==0 else [0]):
    foreground=Image.new('RGBA',(240,160));count=1 if stage<2 else 2 if stage==2 else 3
    for (x,y,w,h),image in zip(windows[:count],images[:count]):
     assert image.size==(w*8,h*8);foreground.paste(image,(x*8,y*8)) # BG0 tilemap window replacement, including transparent colour zero.
    coefficient=16*(tick+1) if stage==4 else 256 if stage==5 else 0
    expected=Image.new('RGBA',(240,160),(0,0,0,255))
    for y in range(160):
     for x in range(240):
      sx=(0x8000+(x-0x78)*coefficient)>>8;sy=(0x8000+(y-0x50)*coefficient)>>8
      if 0<=sx<256 and 0<=sy<256:
       pixel=plane.getpixel((sx,sy))
       if pixel[3]:expected.putpixel((x,y),pixel)
    expected.alpha_composite(foreground)
    actual=preview.frame(studio,doc,start+stage,tick,resources=resources,check=False);assert actual.tobytes()==expected.tobytes(),(name,stage,tick)
    cases+=1
    if stage in (2,3,5) or stage==4 and tick in (0,3,7,15):
     filename=f'{name.lower()}-{stage}-{tick}.png';actual.resize((480,320),Image.Resampling.NEAREST).save(out/filename);screens.append(filename)
 report=dict(passed=True,cases=cases,source_sha256=hashlib.sha256((source/'credits.c').read_bytes()).hexdigest(),proof=proof,screens=screens,scope='Original C window rectangles and raw 256x256 affine tilemap independently sampled for four species; transparent colour-zero overwrites prior BG0 windows, all 16 affine steps and hold state. Does not prove complete ROM scheduling, map transitions, palette task timing or original BG1 ball tilemap parity.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(dict(passed=True,cases=cases)))
if __name__=='__main__':main()
