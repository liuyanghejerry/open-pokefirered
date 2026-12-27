"""Unsaved region previews preserve native pixels and never persist content."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64,copy,io,json,unittest
from PIL import Image
import firered_studio as studio
import studio_content_tools as content
import studio_regions as regions
import studio_ow
import test_studio_new_game as fixtures
from check_studio_assistant_script_catalog import hashes

def image(result):return Image.open(io.BytesIO(base64.b64decode(result['image'].split(',',1)[1]))).convert('RGBA')
class RegionDraftTests(unittest.TestCase):
 setUp=fixtures.NewGameTests.setUp
 tearDown=fixtures.NewGameTests.tearDown
 def layout(self):
  op=dict(tool='map.create',target='Custom_Region_Draft',args_json=json.dumps(dict(template='PalletTown',width=12,height=10,fill=0x3001)))
  return content.preview(dict(operations=[op]))['drafts'][0]['value']
 def test_new_map_npc_and_pixel_drafts_without_saving(self):
  before=hashes(self.root);v=self.layout();a=image(regions.draft_thumbnail('Custom_Region_Draft',v));self.assertEqual(a.size,(192,160))
  bundle=dict(version=1,id='region_draft',name='Region draft',palette=['#000000','#ff00ff']+['#111111']*14,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='person',name='Person',width=16,height=32,frames=[[1]*512],fps=6)])
  events=dict(objects=[dict(x=5,y=5,graphics_id='OBJ_EVENT_GFX_'+studio_ow.name('region_draft','person').upper())])
  b=image(regions.draft_thumbnail('Custom_Region_Draft',v,events,[bundle]));self.assertEqual(b.getpixel((80,64)),(255,0,255,255));self.assertNotEqual(a.tobytes(),b.tobytes());self.assertEqual(before,hashes(self.root));self.assertNotIn('Custom_Region_Draft',studio.map_registry())
 def test_existing_changed_tiles_and_event_only_snapshot(self):
  before=hashes(self.root);r=content.read_target('maps','PalletTown');v=r['value'];a=image(regions.draft_thumbnail('PalletTown',v,dict(objects=[])));m=studio.read_map('PalletTown');old=v['blocks'][0]&1023
  for tile in m['valid']:
   changed=copy.deepcopy(v);changed['blocks'][0]=(changed['blocks'][0]&~1023)|tile;b=image(regions.draft_thumbnail('PalletTown',changed,dict(objects=[])))
   if a.crop((0,0,16,16)).tobytes()!=b.crop((0,0,16,16)).tobytes():break
  else:self.fail('No distinct native tile')
  self.assertNotEqual(old,tile)
  # Native foreground covers the blocked tile; use visible ground for the event-only edit.
  occluded=image(regions.draft_thumbnail('PalletTown',events=dict(objects=[dict(x=5,y=5,graphics_id='OBJ_EVENT_GFX_BOY')])));self.assertEqual(occluded.tobytes(),a.tobytes())
  self.assertEqual((v['blocks'][10*v['width']+8]>>10)&3,0)
  events=dict(objects=[dict(x=8,y=10,graphics_id='OBJ_EVENT_GFX_BOY')]);event_only=image(regions.draft_thumbnail('PalletTown',events=events));self.assertNotEqual(event_only.tobytes(),a.tobytes());self.assertEqual(before,hashes(self.root))
 def test_export_border_does_not_shift_region_preview(self):
  v=self.layout();a=image(regions.draft_thumbnail('Custom_Region_Draft',v));v['border_pattern']=dict(width=1,height=1,blocks=[1]);b=image(regions.draft_thumbnail('Custom_Region_Draft',v));self.assertEqual(a.size,b.size);self.assertEqual(a.tobytes(),b.tobytes())
 def test_cave_source_snapshot_and_event_composition(self):
  name='Custom_Draft_Cave';studio.create_map(name,'MtMoon_1F',20,18,0,'cave')
  before=hashes(self.root);v=content.read_target('maps',name)['value'];result=regions.draft_thumbnail(name,v,dict(objects=[]));self.assertEqual((result['width'],result['height']),(v['width']*16,v['height']*16));self.assertEqual(before,hashes(self.root));self.assertEqual(image(result).tobytes(),image(regions.draft_thumbnail(name,events=dict(objects=[]))).tobytes())
  bad=copy.deepcopy(v);bad['source_document']['id']='wrong_project'
  with self.assertRaises(ValueError):regions.draft_thumbnail(name,bad)
 def test_reject_invalid_new_map_and_blocks_without_writes(self):
  before=hashes(self.root);v=self.layout()
  for bad in [dict(v,template_map='MISSING'),dict(v,width=0),dict(v,blocks=[65536]*120)]:
   with self.assertRaises(ValueError):regions.draft_thumbnail('Custom_Region_Draft',bad)
  self.assertEqual(before,hashes(self.root))
if __name__=='__main__':unittest.main()
