import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,io,base64,unittest
from PIL import Image
from unittest.mock import patch
import shutil
import firered_studio as studio,studio_content_tools as content,studio_credits_timeline_preview as preview,studio_assistant_visuals as visuals
import studio_credits_draft_fixture as fixture
from test_studio_credits_timeline import TimelineTests
from check_studio_assistant_script_catalog import hashes
class DraftCreditsTests(unittest.TestCase):
 def setUp(self):
  TimelineTests.setUp(self)
  for name in studio.studio_species.FILES:
   p=self.root/'assets'/name
   if p.is_symlink():original=p.resolve();p.unlink();shutil.copy2(original,p)
 tearDown=TimelineTests.tearDown
 op=TimelineTests.op
 def draft(self):
  proposal=content.preview(fixture.plan());return proposal,dict(drafts=proposal['drafts'])
 def image(self,v,index,context):return Image.open(io.BytesIO(base64.b64decode(preview.preview(studio,v,index,0,False,context)['image'].split(',',1)[1]))).convert('RGBA')
 def test_new_map_staff_species_and_art_drafts_render_without_save(self):
  before=hashes(self.root);proposal,context=self.draft();v=fixture.value();images=[self.image(v,i,context) for i in range(3)];self.assertNotEqual(images[0].tobytes(),images[1].tobytes());self.assertGreater(images[2].tobytes().count(bytes.fromhex('e521bc')+b'\xff'),1000)
  self.assertNotIn(fixture.MAP,studio.map_registry());self.assertIsNone(studio.read_record('species',fixture.MON)['value']);self.assertEqual(before,hashes(self.root))
  changed=copy.deepcopy(context);next(d for d in changed['drafts'] if d['table']=='assets')['value']['palette'][1]='#12cafe';self.assertGreater(self.image(v,2,changed).tobytes().count(bytes.fromhex('12cafe')+b'\xff'),1000)
  content.save_batch(proposal['drafts']);saved=[self.image(v,i,None) for i in range(3)];self.assertEqual([im.tobytes() for im in images],[im.tobytes() for im in saved])
 def test_map_and_staff_edits_refresh_and_new_template_fallback(self):
  _,context=self.draft();v=fixture.value();before=hashes(self.root);a=self.image(v,0,context);changed=copy.deepcopy(context);draft=next(d for d in changed['drafts'] if d['table']=='maps');source=studio.read_map('PalletTown');tile=next(t for t in source['valid'] if t!=1);draft['value']['blocks']=[0x3000|tile]*120;b=self.image(v,0,changed);self.assertNotEqual(a.tobytes(),b.tobytes())
  text_a=self.image(v,1,context);changed=copy.deepcopy(context);next(d for d in changed['drafts'] if d['table']=='credits')['value']['pages'][-1]['names']='\nBOB';self.assertNotEqual(text_a.tobytes(),self.image(v,1,changed).tobytes())
  unbound=copy.deepcopy(context);next(d for d in unbound['drafts'] if d['table']=='species')['value']['front_sprite']='';self.assertNotEqual(self.image(v,2,context).tobytes(),self.image(v,2,unbound).tobytes());self.assertEqual(before,hashes(self.root))
 def test_stale_deleted_invalid_and_mismatched_context_reject_without_write(self):
  _,context=self.draft();v=fixture.value();before=hashes(self.root)
  for table in ['assets','maps','species','credits']:
   bad=copy.deepcopy(context);next(d for d in bad['drafts'] if d['table']==table)['revision']='stale'
   with self.subTest(table=table),self.assertRaises(FileExistsError):self.image(v,0 if table=='maps' else 2,bad)
  bad=copy.deepcopy(context);next(d for d in bad['drafts'] if d['table']=='maps')['value']['blocks']=[-1]*120
  with self.assertRaises(ValueError):self.image(v,0,bad)
  bad=copy.deepcopy(context);next(d for d in bad['drafts'] if d['table']=='assets')['value']={'_studio_delete':True}
  with self.assertRaises(ValueError):self.image(v,2,bad)
  with self.assertRaisesRegex(ValueError,'不一致'):preview.preview(studio,v,0,0,False,dict(context,table='credits-timeline',id='overview',value={}))
  self.assertEqual(before,hashes(self.root))
 def test_late_group_save_rolls_back_map_pages_species_and_art_then_retries(self):
  proposal,context=self.draft();before=hashes(self.root)
  with patch.object(studio.studio_credits_timeline,'save',side_effect=OSError('late credits failure')):
   with self.assertRaisesRegex(OSError,'late credits failure'):content.save_batch(proposal['drafts'])
  self.assertEqual(before,hashes(self.root));self.assertNotIn(fixture.MAP,studio.map_registry());self.assertIsNone(studio.read_record('species',fixture.MON)['value']);content.save_batch(proposal['drafts']);self.assertIn(fixture.MAP,studio.map_registry());self.assertEqual(studio.read_record('credits-timeline','overview')['value'],fixture.value())
 def test_pending_closing_screen_binding_and_legacy_presentation(self):
  import studio_screen_art,studio_assets
  before=hashes(self.root);slot='credits_the_end';bundle=studio_screen_art.create(studio,'draft_credits_end',dict(slot=slot));bundle['screen_layers']={slot:bundle['source_resource']['prefab_layers']};bundle['palette'][1]='#12cafe';drafts=[]
  for old in studio_assets.library(self.root)['tilesets']:
   if slot in old.get('screen_layers',{}):
    d=content.read_target('assets',old['id']);d['value']['screen_layers'].pop(slot);drafts.append(d)
  drafts.append(dict(table='assets',id=bundle['id'],value=bundle,revision='new'));v=dict(enabled=True,commands=[dict(studio.studio_credits_timeline.TEMPLATES['closing'])]);a=self.image(v,0,None);b=self.image(v,0,dict(drafts=drafts));self.assertNotEqual(a.tobytes(),b.tobytes());self.assertGreater(b.tobytes().count(bytes.fromhex('12cafe')+b'\xff'),0)
  record=studio.read_record('credits-scenes','overview');legacy=record['value'];legacy['scenes']=[dict(sprite='charizard_1',ground='none',halo=False,pages=1,x=40,y=40,frame_ticks=8)];v=dict(enabled=True,commands=[dict(studio.studio_credits_timeline.TEMPLATES['legacy'])]);record.update(table='credits-scenes',id='overview');left=self.image(v,0,dict(drafts=[record]));record['value']['scenes'][0]['x']=160;right=self.image(v,0,dict(drafts=[record]));self.assertNotEqual(left.tobytes(),right.tobytes());self.assertEqual(before,hashes(self.root))
 def test_cave_source_raster_in_current_snapshot(self):
  import studio_cave_model as model
  name='Custom_Credits_Cave';studio.create_map(name,'MtMoon_1F',20,18,0,'cave')
  draft=content.read_target('maps',name);doc=draft['value']['source_document'];before=hashes(self.root);point=next((x,y) for y,row in enumerate(doc['terrain']) for x,c in enumerate(row) if c in model.FLOORS and doc.get('props',['-'*doc['width']]*doc['height'])[y][x]=='-')
  x,y=point;c=dict(studio.studio_credits_timeline.TEMPLATES['map'],map=name,x=x,y=y,avatar='none',ground='none',pan_frames=0);v=dict(enabled=True,commands=[c]);context=dict(drafts=[draft]);a=self.image(v,0,context);found=False
  for material in model.FLOORS:
   changed=copy.deepcopy(context);row=list(changed['drafts'][0]['value']['source_document']['terrain'][y]);row[x]=material;changed['drafts'][0]['value']['source_document']['terrain'][y]=''.join(row);b=self.image(v,0,changed)
   if a.tobytes()!=b.tobytes():found=True;break
  self.assertTrue(found);self.assertEqual(before,hashes(self.root))
 def test_credits_visual_contract(self):
  _,context=self.draft();v=fixture.value();result=preview.preview(studio,v,2,5,False,context);visual=dict(kind='credits-timeline',id='overview',value=v,index=2,tick=5,female=False,image=result['image']);ctx=dict(table='credits-timeline',id='overview',value=v,visuals=[visual]);_,_,receipts=visuals.prepare(ctx);self.assertEqual(receipts[0]['index'],2);self.assertEqual((receipts[0]['width'],receipts[0]['height']),(240,160))
  for key,bad in [('index',99),('tick',-1),('female',1)]:
   copy_ctx=copy.deepcopy(ctx);copy_ctx['visuals'][0][key]=bad
   with self.assertRaises(ValueError):visuals.prepare(copy_ctx)
 def test_ai_timeline_patch_promotes_linked_workspace_and_saves_same_pixels(self):
  _,context=self.draft();before=hashes(self.root)
  pages=next(d for d in context['drafts'] if d['table']=='credits')['value']['pages']
  plan=dict(operations=[self.op('record.patch','credits-timeline:overview',path=['commands',2,'x'],value=100),self.op('record.patch','credits:overview',path=['pages',len(pages)-1,'names'],value='\nBOB')])
  proposal=content.preview(plan,context)
  self.assertEqual({(d['table'],d['id']) for d in proposal['drafts']},{('maps',fixture.MAP),('species',fixture.MON),('assets',fixture.ASSET),('credits','overview'),('credits-timeline','overview')})
  v=copy.deepcopy(fixture.value());v['commands'][2]['x']=100
  images=[self.image(v,i,dict(drafts=proposal['drafts'])) for i in range(3)]
  self.assertEqual(before,hashes(self.root));content.save_batch(proposal['drafts'])
  self.assertEqual([im.tobytes() for im in images],[self.image(v,i,None).tobytes() for i in range(3)])
  self.assertIn(fixture.MAP,studio.map_registry());self.assertEqual(studio.read_record('credits','overview')['value']['pages'][-1]['names'],'\nBOB')
 def test_timeline_patch_promotes_changed_existing_map_but_not_unrelated_staff(self):
  proposal,context=self.draft();content.save_batch(proposal['drafts'])
  map_draft=content.read_target('maps',fixture.MAP);map_draft['value']['blocks']=[0x3000]*120
  staff=content.read_target('credits','overview');staff['value']['pages'][0]['names']='\nUNRELATED'
  plan=dict(operations=[self.op('record.patch','credits-timeline:overview',path=['commands',2,'x'],value=100)])
  proposal=content.preview(plan,dict(drafts=[map_draft,staff]))
  self.assertEqual({(d['table'],d['id']) for d in proposal['drafts']},{('maps',fixture.MAP),('credits-timeline','overview')})
 def test_timeline_patch_preserves_saved_species_art_draft_and_changed_staff(self):
  proposal,_=self.draft();content.save_batch(proposal['drafts'])
  asset=content.read_target('assets',fixture.ASSET);asset['value']['palette'][1]='#12cafe'
  staff=content.read_target('credits','overview');staff['value']['pages'][-1]['names']='\nBOB'
  context=dict(drafts=[asset,staff]);plan=dict(operations=[self.op('record.patch','credits-timeline:overview',path=['commands',2,'x'],value=100)])
  before=hashes(self.root);proposal=content.preview(plan,context)
  self.assertEqual({(d['table'],d['id']) for d in proposal['drafts']},{('assets',fixture.ASSET),('credits','overview'),('credits-timeline','overview')})
  v=copy.deepcopy(fixture.value());v['commands'][2]['x']=100
  image=self.image(v,2,dict(drafts=proposal['drafts']));self.assertGreater(image.tobytes().count(bytes.fromhex('12cafe')+b'\xff'),1000);self.assertEqual(before,hashes(self.root))
  bad=copy.deepcopy(context);bad['drafts'][0]['revision']='stale'
  with self.assertRaises(FileExistsError):content.preview(plan,bad)
  self.assertEqual(before,hashes(self.root));content.save_batch(proposal['drafts']);self.assertEqual(image.tobytes(),self.image(v,2,None).tobytes())
if __name__=='__main__':unittest.main()
