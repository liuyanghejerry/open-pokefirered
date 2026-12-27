"""Atomic authoring of a move and its independently editable animation."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
import studio_move_animations as animations
import test_studio_new_game as setup
from test_studio_move_animations import program
from check_studio_assistant_script_catalog import hashes
NAME='CUSTOM_NEW_ANIM'
def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
def plan():return dict(operations=[op('move.create',NAME,template='TACKLE',changes=dict(power=47)),op('animation.program',NAME,**program())])
class NewMoveAnimationTests(unittest.TestCase):
 setUp=setup.NewGameTests.setUp
 tearDown=setup.NewGameTests.tearDown
 def test_new_move_program_preview_atomic_save_restore_and_ids(self):
  old=studio.table_root('moves')[3];native=studio.table_root(animations.TABLE)[2];before=hashes(self.root)
  proposal=content.preview(plan());self.assertEqual(before,hashes(self.root));self.assertEqual({(d['table'],d['id'],d['revision']) for d in proposal['drafts']},{('moves',NAME,'new'),(animations.TABLE,NAME,'new')});content.save_batch(proposal['drafts'])
  self.assertEqual(studio.table_root('moves')[3][:-1],old);move=content.read_target('moves',NAME)['value'];self.assertEqual(move['power'],47);self.assertEqual(move['animation'],NAME)
  saved=studio.table_root(animations.TABLE)[2];self.assertEqual(saved['moves'][NAME]['id'],len(old));self.assertTrue(saved['moves'][NAME]['entry'].startswith('StudioAnim_'));self.assertEqual(saved['studio_sources'][NAME]['entry'],native['moves']['TACKLE']['entry'])
  value=animations.read(studio,NAME)['value'];value['enabled']=False;content.save_batch(content.preview(dict(operations=[op('animation.program',NAME,**value)]))['drafts']);self.assertEqual(studio.table_root(animations.TABLE)[2]['moves'][NAME]['entry'],native['moves']['TACKLE']['entry'])
 def test_program_promotes_pending_owner_and_preserves_stat_draft(self):
  parent=content.preview(dict(operations=plan()['operations'][:1]))['drafts'][0];parent['value']['power']=88
  proposal=content.preview(dict(operations=plan()['operations'][1:]),dict(drafts=[parent]));owner=next(d for d in proposal['drafts'] if d['table']=='moves');self.assertEqual(owner['before'],parent['value']);self.assertEqual(owner['value']['power'],88);content.save_batch(proposal['drafts'])
 def test_editing_owner_promotes_new_program_and_owner_from_context(self):
  pending=content.preview(plan())['drafts'];proposal=content.preview(dict(operations=[op('record.patch','moves:'+NAME,path=['power'],value=55)]),dict(drafts=pending));self.assertEqual({d['table'] for d in proposal['drafts']},{'moves',animations.TABLE});content.save_batch(proposal['drafts']);self.assertEqual(content.read_target('moves',NAME)['value']['power'],55)
 def test_orphan_missing_child_collision_and_invalid_template_do_not_write(self):
  before=hashes(self.root)
  with self.assertRaises(ValueError):content.preview(dict(operations=plan()['operations'][1:]))
  drafts=content.preview(plan())['drafts'];orphan=next(d for d in drafts if d['table']==animations.TABLE)
  with self.assertRaises(ValueError):content.save_batch([orphan])
  parent=next(d for d in drafts if d['table']=='moves')
  with self.assertRaises(ValueError):content.save_batch([parent])
  bad=copy.deepcopy(drafts);next(d for d in bad if d['table']==animations.TABLE)['value']['template']='MISSING'
  with self.assertRaises(ValueError):content.save_batch(bad)
  self.assertEqual(before,hashes(self.root));content.save_batch(drafts)
  with self.assertRaises(FileExistsError):content.save_batch(drafts)
 def test_failure_after_parent_write_rolls_back_and_retry_succeeds(self):
  drafts=content.preview(plan())['drafts'];before=hashes(self.root)
  with patch.object(animations,'save',side_effect=OSError('injected animation failure')),self.assertRaises(OSError):content.save_batch(drafts)
  self.assertEqual(before,hashes(self.root));content.save_batch(drafts);self.assertTrue(animations.read(studio,NAME)['value']['enabled'])
 def test_reediting_pending_program_uses_its_stable_fallback(self):
  pending=content.preview(plan())['drafts'];proposal=content.preview(dict(operations=[op('animation.program',NAME,**program(24))]),dict(drafts=pending));child=next(d for d in proposal['drafts'] if d['table']==animations.TABLE);self.assertEqual(child['value']['template'],'TACKLE');content.save_batch(proposal['drafts'])
if __name__=='__main__':unittest.main()
