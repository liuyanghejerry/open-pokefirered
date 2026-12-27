"""Explicit symbolic operands are checked identically for AI preview and direct saves."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
import firered_studio as studio
import studio_content_tools as content
import studio_script_operands as operands
import test_studio_new_game as setup
from check_studio_assistant_script_catalog import hashes

def program(command,args):
 return dict(operations=[dict(tool='script.program',target='Studio_Operand_Test',args_json=json.dumps(dict(stmts={'Studio_Operand_Test':[[command,args],['end',[]]]})))])
class ScriptOperandsTests(unittest.TestCase):
 setUp=setup.NewGameTests.setUp
 tearDown=setup.NewGameTests.tearDown
 def test_unknown_symbols_rejected_by_preview(self):
  for command,args in [('giveitem',['ITEM_STUDIO_MISSING','1']),('givemon',['SPECIES_STUDIO_MISSING','5']),('setmonmove',['0','0','MOVE_STUDIO_MISSING']),('multichoice',['0','0','MULTICHOICE_STUDIO_MISSING','FALSE'])]:
   with self.subTest(command=command),self.assertRaisesRegex(ValueError,'标识不存在'):content.preview(program(command,args))
 def test_missing_trainer_dialogue_cannot_silently_disappear(self):
  with self.assertRaisesRegex(ValueError,'对话文本标签不存在'):content.preview(program('trainerbattle_single',['TRAINER_YOUNGSTER_BEN','Studio_Missing_Intro','Studio_Missing_Defeat']))
 def test_direct_and_batch_save_reject_before_writes(self):
  draft=content.preview(program('giveitem',['ITEM_POTION','1']))['drafts'][0];draft['value']['stmts']['Studio_Operand_Test'][0][1][0]='ITEM_STUDIO_MISSING';before=hashes(self.root)
  with self.assertRaisesRegex(ValueError,'标识不存在'):content.save_batch([draft])
  self.assertEqual(before,hashes(self.root))
  with self.assertRaisesRegex(ValueError,'标识不存在'):studio.save_record('scripts','Studio_Operand_Test',draft['value'],'new')
  self.assertEqual(before,hashes(self.root))
 def test_explicit_wrong_namespace_rejected_but_dynamic_operands_preserved(self):
  with self.assertRaisesRegex(ValueError,'标识不存在'):content.preview(program('giveitem',['MOVE_TACKLE','1']))
  for arg in ['VAR_STUDIO_ITEM','13','0xD']:content.preview(program('giveitem',[arg,'1']))
 def test_text_namespace_is_not_interpreted_as_an_item(self):
  ops=[dict(tool='text.create',target='ITEM_STUDIO_TEXT',args_json=json.dumps(dict(value='Hello.$'))),dict(tool='script.program',target='Studio_Operand_Test',args_json=json.dumps(dict(stmts={'Studio_Operand_Test':[['msgbox',['ITEM_STUDIO_TEXT','MSGBOX_DEFAULT']],['end',[]]]})))];content.preview(dict(operations=ops))
 def test_unrelated_invalid_script_draft_does_not_block_other_content(self):
  staged=content.preview(program('giveitem',['ITEM_POTION','1']))['drafts'];staged[0]['value']['stmts']['Studio_Operand_Test'][0][1][0]='ITEM_STUDIO_MISSING'
  result=content.preview(dict(operations=[dict(tool='text.create',target='Studio_Unrelated_Text',args_json=json.dumps(dict(value='Hello.$')))]),dict(drafts=staged));self.assertEqual(len(result['drafts']),1)
 def test_legacy_unchanged_rows_are_preserved_and_menu_retirement_masks_choices(self):
  v=dict(stmts={'Legacy':[['giveitem',['ITEM_HISTORIC_MISSING']],['end',[]]]});operands.validate(v,copy.deepcopy(v),operands.choices(studio),set())
  pool=operands.choices(studio,{('items','POTION'):{'_studio_delete':True}});self.assertNotIn('ITEM_POTION',pool['items'])
 def test_script_read_exposes_resource_metadata(self):
  data=studio.read_record('scripts','Studio_New_Operand_Record');meta=data['script_operands'];self.assertEqual(meta['references']['giveitem']['0'],'items');self.assertIn('ITEM_POTION',meta['choices']['items']);self.assertIn('MOVE_TACKLE',meta['choices']['moves'])
if __name__=='__main__':unittest.main()
