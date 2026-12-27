import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,unittest
from unittest.mock import patch
from test_studio_items import ItemTests
import firered_studio as studio
import studio_content_tools as content
import studio_item_removal as removal

class ItemRemovalTests(ItemTests):
 def create_item(self):
  item=studio.studio_items.create(studio,'CUSTOM_RETIRE_PROOF','POTION');studio.save_record('items',item['name'],item,'new');return item
 def test_retirement_preserves_indices_and_old_record(self):
  item=self.create_item();before=studio.table_root('items')[3];i=len(before)-1
  plan=content.preview(dict(operations=[dict(tool='record.remove',target='items:'+item['name'],args_json='{}')]))
  self.assertFalse(studio.table_root('items')[3][-1].get('studio_retired'))
  content.save_batch(plan['drafts']);after=studio.table_root('items')[3]
  self.assertEqual(after[:-1],before[:-1]);self.assertEqual({k:v for k,v in after[-1].items() if k!='studio_retired'},before[-1]);self.assertTrue(after[-1]['studio_retired'])
  self.assertNotIn(str(i),[r['id'] for r in studio.records('items')]);self.assertTrue(studio.read_record('items',str(i))['retired']);self.assertTrue(studio.read_record('items',item['name'])['retired'])
  self.assertNotIn(item['name'],studio.field_choices()['held_item'])
  with self.assertRaises(FileExistsError):studio.studio_items.create(studio,item['name'],'POTION')
  with self.assertRaises(ValueError):studio.save_record('items',str(i),item,studio.read_record('items',str(i))['revision'])
  with self.assertRaisesRegex(ValueError,'退役'):removal.reject_retired(studio,{'stmts':[['giveitem','ITEM_'+item['name']]]})
 def test_native_protection_and_alias_duplicates(self):
  with self.assertRaises(ValueError):removal.index(studio,'POTION')
  item=self.create_item();record=studio.read_record('items',item['name']);d=dict(table='items',id=item['name'],value={'_studio_delete':True},revision=record['revision']);alias={**d,'id':str(len(studio.table_root('items')[3])-1)}
  with self.assertRaisesRegex(ValueError,'重复'):content.save_batch([d,alias])
 def test_growth_reference_migration_and_rollback(self):
  item=self.create_item();path=self.root/'assets/growth.json';original=path.resolve();path.unlink();shutil.copy2(original,path)
  doc=json.loads(path.read_text());doc['evolutions']['PIKACHU']=[dict(kind='EVO_ITEM',param='ITEM_'+item['name'],to='RAICHU')];path.write_text(json.dumps(doc))
  refs=removal.references(studio,item['name']);self.assertTrue(any('evolutions/PIKACHU' in r for r in refs))
  with self.assertRaisesRegex(ValueError,'仍被引用'):content.preview(dict(operations=[dict(tool='record.remove',target='items:'+item['name'],args_json='{}')]))
  growth=studio.studio_growth.read(studio,'PIKACHU')['value'];growth['evolutions'][0]['param']='ITEM_THUNDER_STONE'
  plan=content.preview(dict(operations=[dict(tool='growth.replace',target='PIKACHU',args_json=json.dumps(dict(value=growth))),dict(tool='record.remove',target='items:'+item['name'],args_json='{}')]))
  # Save growth owns multiple files. Copy them before invoking transactional writes.
  for name in studio.studio_growth.FILES:
   p=self.root/'assets'/name
   if p.is_symlink():source=p.resolve();p.unlink();shutil.copy2(source,p)
  before={name:(self.root/'assets'/name).read_bytes() for name in (*studio.studio_growth.FILES,'items.json')}
  with patch.object(removal,'save',side_effect=OSError('injected retirement failure')):
   with self.assertRaises(OSError):content.save_batch(plan['drafts'])
  for name,raw in before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)
  content.save_batch(plan['drafts']);self.assertTrue(studio.table_root('items')[3][-1]['studio_retired']);self.assertEqual(studio.studio_growth.read(studio,'PIKACHU')['value']['evolutions'],growth['evolutions'])
 def test_numeric_operands_and_engine_references(self):
  item=self.create_item();i=len(studio.table_root('items')[3])-1
  for number in (str(i),hex(i)):
   refs=removal.references(studio,item['name'],{('scripts','Studio_Number'):{'stmts':{'Studio_Number':[['additem',[number,'1']]]}}})
   self.assertTrue(any('数字编号' in r for r in refs))
  (self.root/'crates').unlink();p=self.root/'crates/firered-app/src/example.rs';p.parent.mkdir(parents=True);p.write_text('const ITEM: &str = "ITEM_CUSTOM_RETIRE_PROOF";')
  with patch.object(studio,'map_registry',return_value={}):self.assertTrue(any('引擎引用' in r for r in removal.references(studio,item['name'])))

 def test_event_and_engine_references(self):
  item=self.create_item();event=self.root/'sample-events.json';event.write_text(json.dumps({'bg_events':[{'item':'ITEM_'+item['name']}]}))
  with patch.object(studio,'map_registry',return_value={'Custom':{'events':event}}):
   self.assertTrue(any('events:Custom' in r for r in removal.references(studio,item['name'])))
   self.assertFalse(removal.references(studio,item['name'],{('events','Custom'):{'bg_events':[]}}))
if __name__=='__main__':unittest.main()
