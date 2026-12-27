import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
from unittest.mock import patch
import firered_studio as studio,studio_content_tools as content,studio_assets,studio_asset_removal
import studio_credits_timeline as timeline,studio_credits_timeline_preview as renderer
from test_studio_credits_timeline import TimelineTests

class PixelSourceTests(unittest.TestCase):
 setUp=TimelineTests.setUp
 tearDown=TimelineTests.tearDown
 op=TimelineTests.op
 def bundle(self,key='credits_art'):
  return dict(version=1,id=key,name='Custom cutaway',palette=['#000000','#12abcd','#fedcba']+['#000000']*13,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='wide',name='Wide animation',width=17,height=9,fps=6,frames=[[0]+[i]*152 for i in (1,2,1)])])
 def cfg(self,source='asset:credits_art/wide',frame=-1):return dict(enabled=True,commands=[dict(copy.deepcopy(timeline.TEMPLATES['mon']),sprite=source,frame=frame,backdrop='black',duration=40)])
 def seed(self,frame=-1):
  b=self.bundle();cfg=self.cfg(frame=frame);content.save_batch(content.preview(dict(operations=[self.op('assets.replace',b['id'],value=b),self.op('credits.timeline',**cfg)]))['drafts']);return b,cfg
 def test_new_asset_and_animated_timeline_save_in_either_order(self):
  for reverse in (False,True):
   b=self.bundle();cfg=self.cfg();ops=[self.op('assets.replace',b['id'],value=b),self.op('credits.timeline',**cfg)]
   if reverse:ops.reverse()
   content.save_batch(content.preview(dict(operations=ops))['drafts']);self.assertEqual(studio.read_record('credits-timeline','overview')['value'],cfg)
  choices=timeline.choices(studio);self.assertIn('asset:credits_art/wide',choices['sprites']);self.assertEqual(choices['pixel_sprites'][0]['frames'],3)
  resource=renderer.Resources(studio);self.assertEqual(resource.pixel('asset:credits_art/wide',-1,0).getpixel((1,0)),(18,171,205,255));self.assertEqual(resource.pixel('asset:credits_art/wide',-1,10).getpixel((1,0)),(254,220,186,255));self.assertEqual(resource.pixel('asset:credits_art/wide',1,0),resource.pixel('asset:credits_art/wide',1,39))
 def test_missing_asset_and_invalid_main_or_layer_frames_rejected(self):
  self.seed()
  for source,frame in [('asset:missing/wide',0),('asset:credits_art/missing',0),('asset:credits_art/wide',3),('asset:credits_art/wide',-2),('charizard_1',1)]:
   with self.assertRaises(ValueError):content.preview(dict(operations=[self.op('credits.timeline',**self.cfg(source,frame))]))
  cfg=self.cfg();cfg['commands'][0]['layers']=[dict(sprite='asset:credits_art/wide',x=120,y=30,scale=100,replace=False,frame=3)]
  with self.assertRaises(ValueError):content.preview(dict(operations=[self.op('credits.timeline',**cfg)]))
 def test_bundle_deletion_has_editor_link_and_final_migration(self):
  self.seed();refs=studio_asset_removal.locations(self.root,'credits_art');self.assertTrue(any(r['target']==dict(table='credits-timeline',id='overview',index=0) for r in refs))
  with self.assertRaises(ValueError):content.preview(dict(operations=[self.op('record.remove','assets:credits_art')]))
  cfg=self.cfg('charizard_1',0);proposal=content.preview(dict(operations=[self.op('record.remove','assets:credits_art'),self.op('credits.timeline',**cfg)]));content.save_batch(proposal['drafts']);self.assertEqual(studio_assets.library(self.root)['tilesets'],[])
 def test_direct_sprite_delete_and_frame_count_reduction_guard(self):
  b,cfg=self.seed(frame=2);old=studio_assets.read(self.root,b['id']);bad=copy.deepcopy(b);bad['sprites'][0]['frames']=bad['sprites'][0]['frames'][:2]
  with self.assertRaises(ValueError):studio_assets.save(self.root,bad,old['revision'])
  bad['sprites']=[]
  with self.assertRaises(ValueError):studio_assets.save(self.root,bad,old['revision'])
  self.assertEqual(studio_assets.read(self.root,b['id'])['value'],b)
 def test_frame_reduction_and_explicit_selection_migrate_atomically(self):
  b,cfg=self.seed(frame=2);b['sprites'][0]['frames']=b['sprites'][0]['frames'][:2];cfg['commands'][0]['frame']=1
  proposal=content.preview(dict(operations=[self.op('assets.replace',b['id'],value=b),self.op('credits.timeline',**cfg)]));content.save_batch(proposal['drafts']);self.assertEqual(len(studio_assets.read(self.root,b['id'])['value']['sprites'][0]['frames']),2)
 def test_fixed_frame_index_shift_requires_explicit_migration_but_later_deletion_does_not(self):
  b,cfg=self.seed(frame=1);bad=copy.deepcopy(b);bad['sprites'][0]['frames'].pop(0)
  with self.assertRaisesRegex(ValueError,'索引发生变化'):content.preview(dict(operations=[self.op('assets.replace',b['id'],value=bad)]))
  with self.assertRaisesRegex(ValueError,'索引发生变化'):studio_assets.save(self.root,bad,studio_assets.read(self.root,b['id'])['revision'])
  b['sprites'][0]['frames'].pop(2);content.save_batch(content.preview(dict(operations=[self.op('assets.replace',b['id'],value=b)]))['drafts']);self.assertEqual(studio.read_record('credits-timeline','overview')['value'],cfg)
 def test_late_timeline_write_rolls_back_asset_and_config(self):
  b,cfg=self.seed();b['palette'][1]='#ff0000';cfg['commands'][0]['frame']=1;proposal=content.preview(dict(operations=[self.op('assets.replace',b['id'],value=b),self.op('credits.timeline',**cfg)]));paths=[studio_assets.path(self.root),self.root/'assets/credits_timeline.json'];before={p:p.read_bytes() for p in paths};write=studio.write_checked
  def fail(*args):write(*args);raise OSError('after timeline write')
  with patch.object(studio,'write_checked',side_effect=fail),self.assertRaises(OSError):content.save_batch(proposal['drafts'])
  self.assertEqual({p:p.read_bytes() for p in paths},before)
if __name__=='__main__':unittest.main()
