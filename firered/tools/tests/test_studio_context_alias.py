"""Manual drafts survive numeric/name AI selector differences without silent merges."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content

class ContextAliasTests(unittest.TestCase):
 def setUp(self):
  self.original=studio.ROOT;self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name);(self.root/'assets').mkdir();(self.root/'crates').symlink_to(self.original/'crates')
  for p in (self.original/'assets').iterdir():
   if p.name in ('editor','text','scripts'):shutil.copytree(p,self.root/'assets'/p.name)
   elif p.name in ('pokedex.json','trainers.json','items.json','item_icons.json'):shutil.copy2(p,self.root/'assets'/p.name)
   else:(self.root/'assets'/p.name).symlink_to(p)
  self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
 def tearDown(self):self.patch.stop();self.temp.cleanup()
 def op(self,table,key,path,value):return dict(tool='record.patch',target=f'{table}:{key}',args_json=json.dumps(dict(path=path,value=value)))
 def row(self,table,name):return next(r['id'] for r in studio.records(table) if r['content_id']==name)
 def test_manual_draft_preserved_across_both_selector_directions_and_saved(self):
  cases=[('species','RATTATA',['base_hp'],31,['base_speed'],73),('moves','TACKLE',['accuracy'],94,['power'],36),('items','POTION',['heal'],21,['price'],301),('trainers','BLACK_BELT_KOICHI',['party',1,'iv'],101,['party',0,'held_item'],'LEFTOVERS')]
  for table,name,manual_path,manual_value,ai_path,ai_value in cases:
   for numeric_context in (True,False):
    with self.subTest(table=table,numeric_context=numeric_context):
     numeric=self.row(table,name);key,selector=(numeric,name) if numeric_context else (name,numeric)
     draft=content.read_target(table,key);obj=draft['value']
     for k in manual_path[:-1]:obj=obj[k]
     obj[manual_path[-1]]=manual_value
     before=copy.deepcopy(draft['value']);expected=copy.deepcopy(before);obj=expected
     for k in ai_path[:-1]:obj=obj[k]
     obj[ai_path[-1]]=ai_value
     result=content.preview(dict(operations=[self.op(table,selector,ai_path,ai_value)]),dict(drafts=[draft]))
     self.assertEqual(len(result['drafts']),1);d=result['drafts'][0];self.assertEqual(d['id'],key);self.assertEqual(d['before'],before);self.assertEqual(d['value'],expected);self.assertEqual(draft['value'],before)
     content.save_batch(result['drafts']);self.assertEqual(studio.read_record(table,name)['value'],expected)
 def test_identical_aliases_coalesce_but_conflicting_snapshots_reject(self):
  name='POTION';numeric=content.read_target('items',self.row('items',name));named=content.read_target('items',name);plan=dict(operations=[self.op('items',name,['price'],301)])
  result=content.preview(plan,dict(drafts=[numeric,named]));self.assertEqual(len(result['drafts']),1)
  named['value']['heal']=99
  with self.assertRaisesRegex(ValueError,'上下文草稿冲突'):content.preview(plan,dict(drafts=[numeric,named]))
  named['value']=copy.deepcopy(numeric['value']);named['revision']='outdated'
  with self.assertRaisesRegex(ValueError,'上下文草稿冲突'):content.preview(plan,dict(drafts=[numeric,named]))
 def test_stale_alias_context_rejects_and_exact_active_snapshot_still_wins(self):
  d=content.read_target('moves',self.row('moves','TACKLE'));plan=dict(operations=[self.op('moves','TACKLE',['power'],36)])
  active=copy.deepcopy(d);active['value']['accuracy']=90
  result=content.preview(plan,dict(drafts=[d],**active));self.assertEqual(result['drafts'][0]['before']['accuracy'],90)
  active['revision']='outdated'
  with self.assertRaises(FileExistsError):content.preview(plan,active)
 def test_conflicting_alias_context_never_writes_source(self):
  path=self.root/'assets/items.json';before=path.read_bytes();a=content.read_target('items',self.row('items','POTION'));b=content.read_target('items','POTION');b['value']['price']=2
  with self.assertRaisesRegex(ValueError,'上下文草稿冲突'):content.preview(dict(operations=[]),dict(drafts=[a],**b))
  self.assertEqual(path.read_bytes(),before)
if __name__=='__main__':unittest.main()
