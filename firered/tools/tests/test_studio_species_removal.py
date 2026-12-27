import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
from unittest.mock import patch
from test_studio_species import SpeciesTests
import firered_studio as studio
import studio_content_tools as content
import studio_species_removal as removal

class SpeciesRemovalTests(SpeciesTests):
 def create_species(self):
  value=studio.studio_species.create(studio,'CUSTOM_RETIRE_MON','PIKACHU');studio.save_record('species',value['name'],value,'new');return value
 def test_retirement_keeps_identity_and_linked_resources(self):
  value=self.create_species();before=copy.deepcopy(studio.table_root('species')[3]);files={n:(self.root/'assets'/n).read_bytes() for n in studio.studio_species.FILES if n!='pokedex.json'}
  plan=content.preview(dict(operations=[dict(tool='record.remove',target='species:'+value['name'],args_json='{}')]))
  content.save_batch(plan['drafts']);rows=studio.table_root('species')[3];self.assertEqual(rows[:-1],before[:-1]);self.assertEqual({k:v for k,v in rows[-1].items() if k!='studio_retired'},before[-1]);self.assertTrue(rows[-1]['studio_retired'])
  for n,raw in files.items():self.assertEqual((self.root/'assets'/n).read_bytes(),raw)
  self.assertTrue(studio.read_record('species',value['name'])['retired']);self.assertTrue(studio.read_record('species',str(len(rows)-1))['retired']);self.assertNotIn(value['name'],[r['id'] for r in studio.records('species')]);self.assertNotIn(value['name'],studio.field_choices()['species']);self.assertNotIn(value['name'],studio.studio_growth.read(studio,'PIKACHU')['choices']['to'])
  with self.assertRaises(FileExistsError):studio.studio_species.create(studio,value['name'],'PIKACHU')
  with self.assertRaises(ValueError):studio.studio_growth.read(studio,value['name'])
  for v in ({'species':value['name']},['givemon',[str(len(rows)-1),'5']],['bufferspeciesname',['STR_VAR_1',hex(len(rows)-1)]]):
   with self.assertRaisesRegex(ValueError,'退役'):removal.reject_retired(studio,v)
 def test_timeline_species_image_and_cry_references_migrate_atomically(self):
  path=self.root/'assets/credits_timeline.json';raw=path.read_bytes();path.unlink();path.write_bytes(raw)
  value=self.create_species();name=value['name'];timeline=copy.deepcopy(studio.studio_credits_timeline.TEMPLATES['mon']);timeline.update(sprite='species:'+name,cry_species=name,cry_frame=5);cfg=dict(enabled=True,commands=[timeline])
  op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
  content.save_batch(content.preview(dict(operations=[op('credits.timeline','overview',**cfg)]))['drafts'])
  with self.assertRaisesRegex(ValueError,'引用'):content.preview(dict(operations=[op('record.remove','species:'+name)]))
  timeline.update(sprite='species:PIKACHU',cry_species='none',layers=[dict(sprite='species:'+name,x=120,y=40,scale=100,replace=True)])
  content.save_batch(content.preview(dict(operations=[op('credits.timeline','overview',**cfg)]))['drafts'])
  with self.assertRaisesRegex(ValueError,'引用'):content.preview(dict(operations=[op('record.remove','species:'+name)]))
  timeline.update(sprite='species:PIKACHU',cry_species='PIKACHU',layers=[])
  proposal=content.preview(dict(operations=[op('record.remove','species:'+name),op('credits.timeline','overview',**cfg)]));content.save_batch(proposal['drafts']);self.assertTrue(studio.read_record('species',name)['retired'])
  choices=studio.studio_credits_timeline.choices(studio);self.assertNotIn('species:'+name,choices['sprites']);self.assertNotIn(name,choices['cry_species'])
 def test_new_species_front_and_imported_cry_can_share_timeline_batch(self):
  from test_studio_audio_import import args,op
  path=self.root/'assets/credits_timeline.json';raw=path.read_bytes();path.unlink();path.write_bytes(raw)
  name='CUSTOM_CREDITS_MON';c=copy.deepcopy(studio.studio_credits_timeline.TEMPLATES['mon']);c.update(sprite='species:'+name,cry_species=name,cry_frame=12)
  plan=content.preview(dict(operations=[op('audio.import','SE_STUDIO_CREDITS_CRY',**args('sfx')),op('species.create',name,template='PIKACHU',changes={'cry':'SE_STUDIO_CREDITS_CRY'}),op('credits.timeline','overview',enabled=True,commands=[c])]))
  content.save_batch(plan['drafts']);self.assertEqual(studio.read_record('credits-timeline','overview')['value']['commands'][0],c)
  import studio_credits_timeline_preview as renderer
  result=renderer.preview(studio,dict(enabled=True,commands=[c]),0,12);self.assertTrue(result['image'].startswith('data:image/png;'));self.assertIn('SE_STUDIO_CREDITS_CRY',result['sounds'][0]['audio'])
 def test_native_and_numeric_protection(self):
  with self.assertRaises(ValueError):removal.index(studio,'PIKACHU')
  value=self.create_species();i=len(studio.table_root('species')[3])-1
  for n in (str(i),hex(i)):
   self.assertTrue(any('数字编号' in r for r in removal.references(studio,value['name'],{('scripts','Gift'):{'stmts':{'Gift':[['givemon',[n,'5']]]}}})))
 def test_party_migration_and_rollback(self):
  value=self.create_species();r=studio.read_record('trainers','0');before=copy.deepcopy(r['value']);r['value']['party'][0]['species']=value['name'];studio.save_record('trainers','0',r['value'],r['revision'])
  with self.assertRaisesRegex(ValueError,'仍被引用'):content.preview(dict(operations=[dict(tool='record.remove',target='species:'+value['name'],args_json='{}')]))
  plan=content.preview(dict(operations=[dict(tool='record.patch',target='trainers:0',args_json=json.dumps(dict(path=['party'],value=before['party']))),dict(tool='record.remove',target='species:'+value['name'],args_json='{}')]))
  files={n:(self.root/'assets'/n).read_bytes() for n in (*studio.studio_species.FILES,'trainers.json')}
  with patch.object(removal,'save',side_effect=OSError('injected retire failure')):
   with self.assertRaises(OSError):content.save_batch(plan['drafts'])
  for n,raw in files.items():self.assertEqual((self.root/'assets'/n).read_bytes(),raw)
  content.save_batch(plan['drafts']);self.assertTrue(studio.read_record('species',value['name'])['retired']);self.assertEqual(studio.read_record('trainers','0')['value'],before)
 def test_encounters_evolution_and_trade_references(self):
  value=self.create_species();name=value['name'];growth=studio.studio_growth.read(studio,'PICHU')['value'];growth['evolutions']=[dict(kind='EVO_FRIENDSHIP',param='0',to=name)]
  encounter=dict(rate=10,mons=[dict(species=name,min_level=2,max_level=4) for _ in range(12)])
  trade=copy.deepcopy(studio.table_root('trades')[3]['0']);trade['requested_species']=name
  for override,expected in [({('growth','PICHU'):growth},'evolutions/PICHU'),({('encounters','Route1'):encounter},'Route1'),({('trades','0'):trade},'requested_species')]:
   self.assertTrue(any(expected in r for r in removal.references(studio,name,override)))
if __name__=='__main__':unittest.main()
