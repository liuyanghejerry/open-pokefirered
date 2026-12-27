import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
import firered_studio as studio,studio_content_tools as content,studio_credits_timeline as timeline,studio_credits_timeline_preview as preview
from test_studio_credits_timeline import TimelineTests
import studio_credits_camera_fixture as fixture
class CameraTests(unittest.TestCase):
 setUp=TimelineTests.setUp
 tearDown=TimelineTests.tearDown
 op=TimelineTests.op
 def test_manual_ai_preview_save_and_legacy_camera_omission(self):
  v=fixture.value();before=self.path.read_bytes();proposal=content.preview(fixture.plan(v));self.assertEqual(before,self.path.read_bytes());content.save_batch(proposal['drafts']);self.assertEqual(studio.read_record('credits-timeline','overview')['value'],v);del v['commands'][4]['camera'];timeline.validate(studio,v)
  r=studio.read_record('credits-timeline','overview');studio.save_record('credits-timeline','overview',v,r['revision']);self.assertNotIn('camera',studio.read_record('credits-timeline','overview')['value']['commands'][4])
 def test_invalid_keyframes_rejected_without_writes(self):
  before=self.path.read_bytes();base=fixture.value();cases=[None,{},[dict(frame=1,cx=0,cy=0,zoom=100)],[dict(frame=0,cx=0,cy=0,zoom=24)],[dict(frame=0,cx=0,cy=0,zoom=401)],[dict(frame=0,cx=True,cy=0,zoom=100)],[dict(frame=0,cx=65537,cy=0,zoom=100)],[dict(frame=0,cx=0,cy=0,zoom=100,extra=1)]]
  cases += [[dict(frame=0,cx=0,cy=0,zoom=100),dict(frame=n,cx=1,cy=1,zoom=100)] for n in [0,-1,41]]
  cases.append([dict(frame=n,cx=0,cy=0,zoom=100) for n in range(33)])
  for keys in cases:
   bad=copy.deepcopy(base);bad['commands'][0]['camera']=keys
   with self.subTest(keys=keys),self.assertRaises(ValueError):content.preview(fixture.plan(bad))
  self.assertEqual(before,self.path.read_bytes())
 def test_segment_positions_zoom_endpoints_negative_truncation_and_hold(self):
  c=fixture.value()['commands'][0];wanted={0:(104,136,100),5:(120,128,150),10:(136,120,200),20:(104,144,125),30:(72,168,50),40:(72,168,50)}
  for t,expected in wanted.items():self.assertEqual(preview.camera(c,t),expected)
  c['camera']=[dict(frame=0,cx=0,cy=0,zoom=100),dict(frame=3,cx=-2,cy=2,zoom=101)];self.assertEqual(preview.camera(c,1),(0,0,100));self.assertEqual(preview.camera(c,2),(-1,1,100))
  c['camera']=[];c.update(x=6,y=8,dx=-2,dy=1);self.assertEqual(preview.camera(c,10),(84,146,100))
 def test_exact_sampling_against_independent_infinite_pattern(self):
  from PIL import Image
  # Synthetic map: tile(0) encodes local x/y, every out-of-map block wraps the same tile.
  atlas=Image.new('RGBA',(256,16));tile=Image.new('RGBA',(16,16));tile.putdata([(x*13,y*11,(x+y)*5,255) for y in range(16) for x in range(16)]);atlas.paste(tile,(0,0))
  class Resources:
   packs=[];pages=[]
   def map(self,*args):return dict(width=1,height=1,blocks=[0],border_pattern=dict(width=1,height=1,blocks=[0])),{},atlas
  c=dict(timeline.TEMPLATES['map'],map='PalletTown',avatar='none',ground='none',camera=[dict(frame=0,cx=-7,cy=11,zoom=100)])
  for zoom in [25,50,100,200,400]:
   c['camera'][0]['zoom']=zoom;image=preview.frame(studio,dict(enabled=True,commands=[c]),0,0,resources=Resources(),check=False)
   for x,y in [(0,0),(1,1),(119,79),(120,80),(239,159),(17,53)]:
    wx=-7+(x-120)*100//zoom;wy=11+(y-80)*100//zoom;lx=wx%16;ly=wy%16;self.assertEqual(image.getpixel((x,y)),(lx*13,ly*11,(lx+ly)*5,255))
if __name__=='__main__':unittest.main()
