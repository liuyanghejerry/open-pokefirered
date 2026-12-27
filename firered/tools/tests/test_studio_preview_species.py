import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,hashlib,io,json,time,unittest
from PIL import Image
import firered_studio as studio,studio_animation_preview as preview,studio_content_tools as content,studio_field_animation as field
import studio_native_species_art_fixture as art
import test_studio_new_game as setup
from check_studio_assistant_script_catalog import hashes

def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
def new_plan(bound=False):
 operations=[]
 if bound:
  bundle=art.bundle();bundle['id']='preview_new_species_art';bundle['palette'][1]='#e521bc';operations.append(op('assets.replace',bundle['id'],value=bundle))
 operations.append(op('species.create','PREVIEW_NEW_MON',template='RATTATA',changes=dict(base_hp=80,display='NEW MOUSE')))
 if bound:operations.append(op('species.bind-art','PREVIEW_NEW_MON',slot='front',asset='preview_new_species_art',sprite='front'))
 return dict(operations=operations)

class PreviewSpeciesTests(unittest.TestCase):
 setUp=setup.NewGameTests.setUp
 tearDown=setup.NewGameTests.tearDown
 def run_job(self,species,drafts=()):
  before=hashes(self.root);job=preview.start(studio,dict(kind='field',id='overview',value=field.defaults(),species=species,indoor=True,context=dict(drafts=list(drafts))))
  for _ in range(1200):
   job=preview.get(job['id'])
   if not job['running']:break
   time.sleep(.05)
  self.assertFalse(job['running']);self.assertIsNone(job['error']);self.assertEqual(before,hashes(self.root));return job
 def pixels(self,job):return [Image.open(io.BytesIO(preview.image(job['id'],i))).convert('RGBA').tobytes() for i in range(len(job['result']['images']))]
 def frames(self,job):
  images=self.pixels(job);return [hashlib.sha256(images[i]).hexdigest() for i in job['result']['frames']]
 def test_native_outside_reference_four_and_pending_stats(self):
  job=self.run_job('PIKACHU');self.assertEqual(job['result']['actor']['species'],'PIKACHU')
  record=studio.read_record('species','PIKACHU');record.update(table='species',id='PIKACHU');record['value']['base_hp']=100
  pending=self.run_job('PIKACHU',[record]);self.assertEqual(pending['result']['actor']['max_hp'],85);self.assertNotEqual(job['result']['actor']['max_hp'],pending['result']['actor']['max_hp']);self.assertEqual(self.frames(job),self.frames(pending),'stats do not alter immutable native art')
 def test_unsaved_new_species_uses_native_template_and_stats(self):
  drafts=content.preview(new_plan())['drafts'];before=hashes(self.root);new=self.run_job('PREVIEW_NEW_MON',drafts);self.assertEqual(new['result']['actor'],dict(species='PREVIEW_NEW_MON',display='NEW MOUSE',level=25,max_hp=75));self.assertIsNone(studio.read_record('species','PREVIEW_NEW_MON')['value']);native=self.run_job('RATTATA');self.assertEqual(self.frames(new),self.frames(native));self.assertEqual(before,hashes(self.root))
 def test_pending_own_front_image_and_saved_new_species_no_engine_rebuild(self):
  drafts=content.preview(new_plan(True))['drafts'];new=self.run_job('PREVIEW_NEW_MON',drafts);self.assertGreater(max(p.count(bytes.fromhex('e521bc')+b'\xff') for p in self.pixels(new)),100)
  content.save_batch(drafts);saved=self.run_job('PREVIEW_NEW_MON');self.assertEqual(self.frames(saved),self.frames(new));self.assertEqual(saved['result']['actor'],new['result']['actor']);self.assertIn('PREVIEW_NEW_MON',studio.read_record('field-animation','overview')['choices']['species'])
 def test_copy_card_then_recolor_keeps_string_provenance_and_transparent_zero(self):
  plan=dict(operations=[op('assets.copy-resource','preview_copy',table='species',id='RATTATA',card=0),op('assets.recolor','preview_copy',colors={'1':'#e521bc'})]);before=hashes(self.root);proposal=content.preview(plan);bundle=proposal['drafts'][0]['value'];self.assertIsInstance(bundle['source_resource'],str);self.assertEqual(bundle['palette'][1],'#e521bc');self.assertEqual(bundle['palette'][0],'#000000');self.assertEqual(before,hashes(self.root))
  plan['operations'][1]=op('assets.recolor','preview_copy',colors={'0':'#e521bc'})
  with self.assertRaisesRegex(ValueError,'透明'):content.preview(plan)
 def test_missing_native_front_requires_binding_and_bound_castform_previews(self):
  with self.assertRaisesRegex(ValueError,'缺少正面图片'):preview.start(studio,dict(kind='field',id='overview',value=field.defaults(),species='CASTFORM'))
  bundle=art.bundle();bundle['id']='preview_castform_front';bundle['palette'][1]='#e521bc';drafts=content.preview(dict(operations=[op('assets.replace',bundle['id'],value=bundle),op('species.bind-art','CASTFORM',slot='front',asset=bundle['id'],sprite='front')]))['drafts'];job=self.run_job('CASTFORM',drafts);self.assertEqual(job['result']['actor']['species'],'CASTFORM');self.assertGreater(max(p.count(bytes.fromhex('e521bc')+b'\xff') for p in self.pixels(job)),100)
 def test_invalid_stale_retired_and_divergent_records_do_not_start(self):
  drafts=content.preview(new_plan())['drafts'];before=hashes(self.root);count=len(preview.JOBS)
  cases=[]
  stale=copy.deepcopy(drafts);stale[0]['revision']='stale';cases.append(('PREVIEW_NEW_MON',stale))
  invalid=copy.deepcopy(drafts);invalid[0]['value']['base_hp']=-1;cases.append(('PREVIEW_NEW_MON',invalid))
  retired=copy.deepcopy(drafts);retired[0]['value']['studio_retired']=True;cases.append(('PREVIEW_NEW_MON',retired))
  cases += [('MISSING_MON',[]),('NONE',[])]
  for species,context in cases:
   with self.subTest(species=species),self.assertRaises((ValueError,FileExistsError)):preview.start(studio,dict(kind='field',id='overview',value=field.defaults(),species=species,context=dict(drafts=context)))
  self.assertEqual(len(preview.JOBS),count);self.assertEqual(before,hashes(self.root))
if __name__=='__main__':unittest.main()
