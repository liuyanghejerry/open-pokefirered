import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,unittest
from unittest.mock import patch
import test_studio_record_removal as fixtures
import firered_studio as studio,studio_content_tools as content
import studio_credits_timeline as timeline,studio_credits_timeline_preview as preview

class TimelineTests(unittest.TestCase):
 def setUp(self):
  fixtures.RecordRemovalTests.setUp(self)
  for name in ('credits.json','credits_timeline.json','movements.json','encounters.json'):
   p=self.root/'assets'/name;raw=p.read_bytes();p.unlink();p.write_bytes(raw)
  self.path=self.root/'assets/credits_timeline.json';self.path.write_text(json.dumps(dict(enabled=False,commands=[])))
 def tearDown(self):fixtures.RecordRemovalTests.tearDown(self)
 def op(self,tool,target='overview',**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
 def value(self):return dict(enabled=True,commands=[copy.deepcopy(timeline.TEMPLATES[k]) for k in ('map','staff','mon','closing','wait','legacy')])
 def test_roundtrip_typed_commands_and_stale_revisions(self):
  value=self.value();p=content.preview(dict(operations=[self.op('credits.timeline',**value)]));before=self.path.read_bytes();self.assertEqual(self.path.read_bytes(),before);content.save_batch(p['drafts']);self.assertEqual(studio.read_record('credits-timeline','overview')['value'],value)
  with self.assertRaises(FileExistsError):content.save_batch(p['drafts'])
 def test_page_delete_blocked_until_stable_reference_migrated(self):
  value=self.value();content.save_batch(content.preview(dict(operations=[self.op('credits.timeline',**value)]))['drafts']);pages=studio.read_record('credits','overview')['value']['pages'];pages=pages[1:]
  with self.assertRaisesRegex(ValueError,'native_000'):content.preview(dict(operations=[self.op('credits.replace',pages=pages)]))
  for c in value['commands']:
   if c['kind'] in ('staff','legacy'):c['page']='native_001'
  p=content.preview(dict(operations=[self.op('credits.replace',pages=pages),self.op('credits.timeline',**value)]));content.save_batch(p['drafts']);self.assertEqual(studio.read_record('credits','overview')['value']['pages'][0]['id'],'native_001')
 def test_new_page_and_timeline_can_save_in_either_order(self):
  pages=studio.read_record('credits','overview')['value']['pages']+[dict(id='studio_author',title='Artist',names='\nALICE')];value=self.value();value['commands'][1]['page']='studio_author'
  for reverse in (False,True):
   ops=[self.op('credits.replace',pages=pages),self.op('credits.timeline',**value)]
   if reverse:ops.reverse()
   p=content.preview(dict(operations=ops));content.save_batch(p['drafts']);self.assertEqual(studio.read_record('credits-timeline','overview')['value']['commands'][1]['page'],'studio_author')
 def test_atomic_rollback_after_both_files_written(self):
  pages=studio.read_record('credits','overview')['value']['pages']+[dict(id='studio_author',title='Artist',names='\nALICE')];value=self.value();value['commands'][1]['page']='studio_author';p=content.preview(dict(operations=[self.op('credits.replace',pages=pages),self.op('credits.timeline',**value)]));paths=[self.path,self.root/'assets/credits.json'];before={p:p.read_bytes() for p in paths};calls=[];write=studio.write_checked
  def fail(*args):
   calls.append(args[0]);r=write(*args)
   if len(calls)==2:raise OSError('injected')
   return r
  with patch.object(studio,'write_checked',side_effect=fail),self.assertRaises(OSError):content.save_batch(p['drafts'])
  self.assertEqual(len(calls),2);self.assertEqual({p:p.read_bytes() for p in paths},before)
 def test_map_resize_and_removal_require_camera_migration(self):
  studio.create_map('Custom_Timeline','PalletTown',20,18,0x3001);value=self.value();value['commands'][0].update(map='Custom_Timeline',x=18,y=16);content.save_batch(content.preview(dict(operations=[self.op('credits.timeline',**value)]))['drafts'])
  info=studio.map_info('Custom_Timeline');rev=studio.map_revision(info)
  with self.assertRaisesRegex(ValueError,'镜头起点'):studio.save_map('Custom_Timeline',[0x3001]*(16*18),rev,16,18)
  with self.assertRaisesRegex(ValueError,'Custom_Timeline'):content.preview(dict(operations=[self.op('record.remove','maps:Custom_Timeline')]))
  value['commands'][0].update(map='PalletTown',x=6,y=8);p=content.preview(dict(operations=[self.op('record.remove','maps:Custom_Timeline'),self.op('credits.timeline',**value)]));content.save_batch(p['drafts']);self.assertNotIn('Custom_Timeline',studio.map_registry())
 def test_bad_shapes_ranges_and_references(self):
  value=self.value()
  for index,key,bad in [(0,'map','Missing_Map'),(0,'x',999),(0,'dx',5),(0,'ground_speed',True),(0,'avatar_motion','unsafe'),(1,'page','missing_page'),(2,'scale_from',0),(2,'ring_to',1601),(2,'sprite','../outside'),(3,'wait',1),(4,'button','yes')]:
   v=copy.deepcopy(value);v['commands'][index][key]=bad
   with self.subTest(key=key,bad=bad),self.assertRaises(ValueError):content.preview(dict(operations=[self.op('credits.timeline',**v)]))
  for v in [dict(enabled=True,commands=[{}]),dict(enabled=True,commands=[dict(kind=[])]),dict(enabled=True,commands=value['commands']*86),dict(enabled=True,commands=[dict(timeline.TEMPLATES['wait'],duration=0,button=False)])]:
   with self.assertRaises(ValueError):content.preview(dict(operations=[self.op('credits.timeline',**v)]))
 def test_species_fronts_cry_fields_and_legacy_command_migration(self):
  value=self.value();c=value['commands'][2];c.update(sprite='species:PIKACHU',cry_species='CHARIZARD',cry_frame=12)
  content.save_batch(content.preview(dict(operations=[self.op('credits.timeline',**value)]))['drafts']);self.assertEqual(studio.read_record('credits-timeline','overview')['value'],value)
  self.assertIn('species:PIKACHU',timeline.choices(studio)['sprites']);self.assertIn('CHARIZARD',timeline.choices(studio)['cry_species'])
  v=copy.deepcopy(value);v['commands'][2].pop('cry_species');v['commands'][2].pop('cry_frame');timeline.validate(studio,v)
  for key,bad in [('sprite','species:MISSING'),('cry_species','MISSING'),('cry_frame',150),('cry_frame',True)]:
   v=copy.deepcopy(value);v['commands'][2][key]=bad
   with self.assertRaises(ValueError):content.preview(dict(operations=[self.op('credits.timeline',**v)]))
  resources=preview.Resources(studio);self.assertEqual(resources.front(studio,'PIKACHU').size,(64,64));self.assertNotEqual(resources.front(studio,'PIKACHU').tobytes(),resources.front(studio,'CHARIZARD').tobytes())
 def test_layers_affine_schema_and_legacy_defaults(self):
  cfg=self.value();c=cfg['commands'][2];c.update(ring_mode='affine',ring_affine_from=0,ring_affine_to=256,layers=[dict(sprite='species:PIKACHU',x=0,y=-10,scale=120,replace=True)])
  content.save_batch(content.preview(dict(operations=[self.op('credits.timeline',**cfg)]))['drafts']);self.assertEqual(studio.read_record('credits-timeline','overview')['value'],cfg)
  for key,bad in [('ring_mode','other'),('ring_affine_from',-1),('ring_affine_to',4097),('layers',[{}]),('layers',c['layers']*9),('layers',[dict(c['layers'][0],replace=1)]),('layers',[dict(c['layers'][0],sprite='species:MISSING')])]:
   bad_cfg=copy.deepcopy(cfg);bad_cfg['commands'][2][key]=bad
   with self.assertRaises(ValueError):content.preview(dict(operations=[self.op('credits.timeline',**bad_cfg)]))
  legacy=copy.deepcopy(cfg)
  for key in timeline.MON_OPTIONAL:legacy['commands'][2].pop(key,None)
  timeline.validate(studio,legacy)
 def test_window_replacement_clears_previous_foreground_while_over_keeps_it(self):
  from PIL import Image
  red=Image.new('RGBA',(2,2),(240,0,0,255));top=Image.new('RGBA',(2,2));top.putpixel((1,1),(0,240,0,255))
  cfg=self.value();cfg['commands']=[dict(cfg['commands'][2],sprite='charizard_1',backdrop='black',layers=[dict(sprite='charizard_2',x=120,y=40,scale=100,replace=True)])]
  with patch.object(preview.scenes,'art_image',side_effect=lambda s,slot,packs:red if slot=='credits_scene_charizard_1' else top):
   a=preview.frame(studio,cfg,0,0);self.assertEqual(a.getpixel((119,40)),(0,0,0,255));self.assertEqual(a.getpixel((120,41)),(0,240,0,255))
   cfg['commands'][0]['layers'][0]['replace']=False;b=preview.frame(studio,cfg,0,0);self.assertEqual(b.getpixel((119,40)),(240,0,0,255))
 def test_preview_scaled_pixel_centres_do_not_shift_at_fractional_zoom(self):
  from PIL import Image
  source=Image.new('RGBA',(64,1));source.putdata([(i,0,0,255) for i in range(64)])
  canvas=Image.new('RGBA',(240,160),(0,0,0,255));preview.scaled(canvas,source,120,0,110)
  # A 70-pixel output maps centre 52.5 exactly to source coordinate 48.
  # Floating-point nearest resizing previously selected column 47 here.
  self.assertEqual(canvas.getpixel((120-35+52,0)),(48,0,0,255))
  self.assertEqual(canvas.getpixel((84,0)),(0,0,0,255));self.assertEqual(canvas.getpixel((155,0)),(0,0,0,255))
 def test_preview_snapshot_reuses_atlas_and_refreshes_after_saved_page_change(self):
  value=self.value();value['commands']=value['commands'][:2];preview._CACHE.clear();atlas=studio.atlas;calls=[]
  def counted(*args,**kwargs):calls.append(1);return atlas(*args,**kwargs)
  with patch.object(studio,'atlas',side_effect=counted):
   a=preview.preview(studio,value,1,0);b=preview.preview(studio,value,1,0);self.assertEqual(a,b);self.assertEqual(len(calls),1)
   pages=studio.read_record('credits','overview')['value'];pages['pages'][0]['names']='\n\n\nALICE';studio.studio_credits.save(studio,'overview',pages,studio.read_record('credits','overview')['revision']);c=preview.preview(studio,value,1,0);self.assertNotEqual(a['image'],c['image']);self.assertEqual(len(calls),2)
if __name__=='__main__':unittest.main()
