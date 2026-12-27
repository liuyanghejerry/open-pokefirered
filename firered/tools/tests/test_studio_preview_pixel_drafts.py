import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,io,os,time,unittest
from PIL import Image
import firered_studio as studio
import studio_animation_preview as preview
import studio_content_tools as content
import studio_preview_pixel_fixture as fixture
import test_studio_new_game as setup
from check_studio_assistant_script_catalog import hashes

def render(data):
 job=preview.start(studio,data)
 for _ in range(600):
  result=preview.get(job['id'])
  if not result['running']:break
  time.sleep(.05)
 assert not result['running'] and result['error'] is None,result
 image=Image.open(io.BytesIO(preview.image(job['id'],result['result']['frames'][0]))).convert('RGBA')
 return image,result

class PreviewPixelDraftTests(unittest.TestCase):
 setUp=setup.NewGameTests.setUp
 tearDown=setup.NewGameTests.tearDown
 def config(self,drafts):return dict(id='TACKLE',value=studio.read_record('move-animations','TACKLE')['value'],context=dict(drafts=drafts),max_frames=2)
 def test_bound_pending_species_pixels_and_background_reach_native_renderer(self):
  before=hashes(self.root);proposal=content.preview(fixture.plan());drafts=proposal['drafts'];config=self.config(drafts);prepared=preview.prepare(studio,config)
  self.assertEqual(prepared['resources']['species_art']['RATTATA']['front_sprite'],next(d['value']['front_sprite'] for d in drafts if d['table']=='species' and d['id']=='RATTATA'))
  image,_=render(config);pixels=list(image.getdata());self.assertGreater(pixels.count((255,0,255,255)),100);self.assertGreater(pixels.count((0,255,255,255)),100);self.assertGreater(pixels.count((18,52,86,255)),1000)
  changed=copy.deepcopy(drafts);next(d for d in changed if d['id']=='preview_pending_art')['value']['palette'][1]='#f010e0';image,_=render(self.config(changed));self.assertGreater(list(image.getdata()).count((240,16,224,255)),100)
  self.assertEqual(before,hashes(self.root))
 def test_saved_binding_uses_only_pending_palette_without_rebuilding_embedded_assets(self):
  content.save_batch(content.preview(fixture.plan())['drafts']);before=hashes(self.root)
  asset=content.read_target('assets','preview_pending_art');asset['value']['palette'][1]='#40a020'
  image,_=render(self.config([asset]));pixels=list(image.getdata());self.assertGreater(pixels.count((64,160,32,255)),100);self.assertGreater(pixels.count((0,255,255,255)),100);self.assertGreater(pixels.count((18,52,86,255)),1000);self.assertEqual(before,hashes(self.root))
 def test_restore_native_bindings_in_draft_removes_test_pixels(self):
  drafts=content.preview(fixture.plan())['drafts']
  for d in drafts:
   if d['table']=='species':d['value']['front_sprite']=d['value']['back_sprite']=''
  image,_=render(self.config(drafts));pixels=list(image.getdata());self.assertEqual(pixels.count((255,0,255,255)),0);self.assertEqual(pixels.count((0,255,255,255)),0)
 def test_stale_deleted_missing_and_divergent_aliases_reject_without_jobs(self):
  drafts=content.preview(fixture.plan())['drafts'];before=hashes(self.root);count=len(preview.JOBS)
  for table in ['species','assets']:
   bad=copy.deepcopy(drafts);next(d for d in bad if d['table']==table)['revision']='stale'
   with self.subTest(table=table),self.assertRaises(FileExistsError):preview.start(studio,self.config(bad))
  bad=copy.deepcopy(drafts);next(d for d in bad if d['id']=='preview_pending_art')['value']={'_studio_delete':True}
  with self.assertRaises(ValueError):preview.start(studio,self.config(bad))
  bad=copy.deepcopy(drafts);row=next(d for d in bad if d['table']=='species' and d['id']=='RATTATA');row['value']['front_sprite']='studio_missing'
  with self.assertRaises(ValueError):preview.start(studio,self.config(bad))
  bad=copy.deepcopy(drafts);row=copy.deepcopy(next(d for d in bad if d['table']=='species' and d['id']=='RATTATA'));row['id']=str(next(i for i,r in enumerate(studio.table_root('species')[3]) if r['name']=='RATTATA'));row['value']['front_sprite']='';bad.append(row)
  with self.assertRaises(ValueError):preview.start(studio,self.config(bad))
  self.assertEqual(len(preview.JOBS),count);self.assertEqual(before,hashes(self.root))
if __name__=='__main__':unittest.main()
