"""Typed pending-scene reference closure, unrelated draft preservation and atomic failure."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
import studio_regions as regions
import studio_pending_dependencies as deps
import studio_linked_scene_fixture as fixture
import test_studio_new_game as setup
from check_studio_assistant_script_catalog import hashes

def place():return dict(tool='region.place',target=fixture.MAP,args_json=json.dumps(dict(region='kanto',x=4000,y=-20)))
class LinkedDependenciesTests(unittest.TestCase):
 setUp=setup.NewGameTests.setUp
 tearDown=setup.NewGameTests.tearDown
 def staged(self):return content.preview(fixture.plan())['drafts']
 def test_map_placement_promotes_entry_gift_trainer_and_party_chain(self):
  staged=self.staged();proposal=content.preview(dict(operations=[place()]),dict(drafts=staged));self.assertEqual({(d['table'],d['id']) for d in proposal['drafts']},{(d['table'],d['id']) for d in staged}|{('regions','overview')});content.save_batch(proposal['drafts']);self.assertIn(fixture.MAP,studio.map_registry());self.assertEqual(studio.read_record('map-bindings',fixture.MAP)['value']['on_resume'],fixture.ENTRY);trainer=next(t for t in studio.table_root('trainers')[3] if t['id']==fixture.TRAINER);self.assertEqual(trainer['party'][0]['species'],fixture.SPECIES);self.assertEqual(trainer['party'][0]['moves'],[fixture.MOVE]);self.assertEqual(trainer['party'][0]['held_item'],fixture.ITEM)
 def test_unrelated_new_records_and_saved_record_edits_stay_out(self):
  staged=self.staged();unrelated=content.preview(dict(operations=[dict(tool='item.create',target='UNRELATED_LINK_ITEM',args_json=json.dumps(dict(template='POTION')))]))['drafts'];native=content.read_target('items','POTION');original=copy.deepcopy(native['value']);native['value']['heal']=99;context=staged+unrelated+[native];proposal=content.preview(dict(operations=[place()]),dict(drafts=context));self.assertNotIn(('items','UNRELATED_LINK_ITEM'),{(d['table'],d['id']) for d in proposal['drafts']});self.assertNotIn(('items','POTION'),{(d['table'],d['id']) for d in proposal['drafts']});content.save_batch(proposal['drafts']);self.assertEqual(studio.read_record('items','POTION')['value'],original);self.assertNotIn('UNRELATED_LINK_ITEM',{r['name'] for r in studio.table_root('items')[3]})
 def test_late_failure_restores_custom_species_moves_items_and_scripts(self):
  proposal=content.preview(dict(operations=[place()]),dict(drafts=self.staged()));before=hashes(self.root);files={name:(self.root/'assets'/name).read_bytes() for name in (*studio.studio_species.FILES,'items.json','move_anims.json','trainers.json')}
  with patch.object(regions,'save',side_effect=OSError('linked late failure')),self.assertRaises(OSError):content.save_batch(proposal['drafts'])
  self.assertEqual(before,hashes(self.root));self.assertEqual(files,{name:(self.root/'assets'/name).read_bytes() for name in files})
 def test_typed_namespaces_do_not_interpret_dialogue_labels_as_item_refs(self):
  local={('items','LABEL'):dict(revision='new',value=dict(name='LABEL')),('texts','ITEM_LABEL'):dict(revision='new',value='Hello.$')}
  refs=deps.references('scripts','Entry',dict(stmts={'Entry':[['msgbox',['ITEM_LABEL','MSGBOX_DEFAULT']],['end',[]]]}),local);self.assertEqual(refs,{('texts','ITEM_LABEL')})
 def test_stale_promoted_record_rejects_without_writing_new_scene(self):
  staged=self.staged();item=next(d for d in staged if d['table']=='items');content.save_batch([item]);before=hashes(self.root)
  with self.assertRaises(FileExistsError):content.preview(dict(operations=[place()]),dict(drafts=staged))
  self.assertEqual(before,hashes(self.root));self.assertNotIn(fixture.MAP,studio.map_registry())
if __name__=='__main__':unittest.main()
