import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,io,time,unittest,base64
from PIL import Image
import firered_studio as studio,studio_animation_preview as preview,studio_content_tools as content,studio_assistant_visuals as visuals
from test_studio_preview_species import new_plan,op
import test_studio_new_game as setup
from check_studio_assistant_script_catalog import hashes

class BattlePartyPreviewTests(unittest.TestCase):
 setUp=setup.NewGameTests.setUp
 tearDown=setup.NewGameTests.tearDown
 def config(self,**kwargs):return dict(dict(id='TACKLE',value=studio.read_record('move-animations','TACKLE')['value']),**kwargs)
 def job(self,data):
  before=hashes(self.root);job=preview.start(studio,data)
  for _ in range(1200):
   job=preview.get(job['id'])
   if not job['running']:break
   time.sleep(.05)
  self.assertFalse(job['running']);self.assertIsNone(job['error']);self.assertTrue(job['result']['terminated']);self.assertEqual(before,hashes(self.root));return job
 def image(self,job):return Image.open(io.BytesIO(preview.image(job['id'],job['result']['frames'][0]))).convert('RGBA').tobytes()
 def test_pending_species_at_all_active_slots_and_both_sides(self):
  plan=new_plan(True);plan['operations'][0]['args_json']=plan['operations'][0]['args_json'].replace('#0000ff','#13cafe');plan['operations'].append(op('species.bind-art','PREVIEW_NEW_MON',slot='back',asset='preview_new_species_art',sprite='back'));drafts=content.preview(plan)['drafts'];levels=[5,33,80,100];before=hashes(self.root)
  for doubles in [False,True]:
   for slot in range(4 if doubles else 2):
    species=['CHARMANDER','RATTATA','PIDGEY','MEOWTH'];species[slot]='PREVIEW_NEW_MON';job=self.job(self.config(doubles=doubles,attacker=slot,target=(slot+1)%(4 if doubles else 2),species=species,levels=levels,context=dict(drafts=drafts)));actors=job['result']['actors'];self.assertEqual([r['species'] for r in actors],species[:4 if doubles else 2]);self.assertEqual([r['level'] for r in actors],levels[:4 if doubles else 2]);self.assertEqual(actors[slot]['display'],'NEW MOUSE');self.assertGreater(self.image(job).count(bytes.fromhex('13cafe' if slot%2==0 else 'e521bc')+b'\xff'),100)
  self.assertEqual(before,hashes(self.root));self.assertIsNone(studio.read_record('species','PREVIEW_NEW_MON')['value'])
 def test_same_species_four_distinct_levels_and_saved_resources(self):
  drafts=content.preview(new_plan(True))['drafts'];content.save_batch(drafts);job=self.job(self.config(doubles=True,attacker=2,target=3,species=['PREVIEW_NEW_MON']*4,levels=[1,20,50,100]));actors=job['result']['actors'];self.assertEqual([a['level'] for a in actors],[1,20,50,100]);self.assertEqual([a['max_hp'] for a in actors],[12,62,140,270]);self.assertGreater(self.image(job).count(bytes.fromhex('e521bc')+b'\xff'),100)
 def test_invalid_party_no_jobs_or_writes(self):
  before=hashes(self.root);count=len(preview.JOBS)
  for args in [dict(species=['RATTATA']),dict(species=['NONE']*4),dict(species=['MISSING_MON']*4),dict(species=['RATTATA']*3+[1]),dict(levels=[25]),dict(levels=[0]*4),dict(levels=[101]*4),dict(levels=[True]*4),dict(levels=[2.5]*4),dict(species=['CASTFORM','RATTATA','PIDGEY','MEOWTH'])]:
   with self.subTest(args=args),self.assertRaises(ValueError):preview.start(studio,self.config(**args))
  self.assertEqual(len(preview.JOBS),count);self.assertEqual(before,hashes(self.root))
 def test_visual_scene_contains_explicit_party_and_validates_it(self):
  buf=io.BytesIO();Image.new('RGB',(720,180),'#123456').save(buf,format='PNG');value=self.config()['value'];scene=dict(doubles=True,attacker=2,target=3,turn=0,species=['PREVIEW_NEW_MON','RATTATA','PREVIEW_NEW_MON','PIKACHU'],levels=[5,20,80,100]);context=dict(table='move-animations',id='TACKLE',value=value,visuals=[dict(kind='animation',id='TACKLE',value=value,frames=[0,12,38],selected=12,total_frames=38,terminated=True,scene=scene,image='data:image/png;base64,'+base64.b64encode(buf.getvalue()).decode())]);_,_,receipts=visuals.prepare(context);self.assertEqual(receipts[0]['scene'],scene)
  for key,bad in [('levels',[25]),('levels',[False]*4),('species',['NONE']*4)]:
   changed=copy.deepcopy(context);changed['visuals'][0]['scene'][key]=bad
   with self.assertRaises(ValueError):visuals.prepare(changed)
if __name__=='__main__':unittest.main()
