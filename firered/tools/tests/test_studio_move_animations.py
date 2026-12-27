import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
import studio_move_animations as animations
import test_studio_new_game as setup
from check_studio_assistant_script_catalog import hashes

def program(delay=12):
 return dict(enabled=True,entry='Start',labels=dict(Start=[['call','Hit'],['delay',delay],['end']],Hit=[['playsewithpan',132,63],['return']]))
def op(name,value):return dict(tool='animation.program',target=name,args_json=json.dumps(value))

class MoveAnimationTests(unittest.TestCase):
 setUp=setup.NewGameTests.setUp
 tearDown=setup.NewGameTests.tearDown
 def test_all_native_programs_expand_and_validate_without_writes(self):
  before=hashes(self.root)
  for name in studio.table_root(animations.TABLE)[3]:animations.validate(studio,animations.read(studio,name)['value'])
  self.assertEqual(before,hashes(self.root))
 def test_isolated_branches_save_restore_and_keep_native_ids(self):
  source=studio.table_root(animations.TABLE)[2];before=hashes(self.root)
  proposal=content.preview(dict(operations=[op('TACKLE',program())]));self.assertEqual(before,hashes(self.root));content.save_batch(proposal['drafts'])
  saved=studio.table_root(animations.TABLE)[2];self.assertEqual(animations.read(studio,'TACKLE')['value'],program())
  self.assertEqual({k:v['id'] for k,v in saved['moves'].items()},{k:v['id'] for k,v in source['moves'].items()})
  for label,body in source['labels'].items():self.assertEqual(saved['labels'][label],body)
  self.assertEqual(saved['moves']['SCRATCH'],source['moves']['SCRATCH']);self.assertTrue(saved['moves']['TACKLE']['entry'].startswith('StudioAnim_'))
  p=program(18);p['enabled']=False;content.save_batch(content.preview(dict(operations=[op('TACKLE',p)]))['drafts'])
  restored=studio.table_root(animations.TABLE)[2];self.assertEqual(restored['moves'],source['moves']);self.assertEqual(restored['labels'],source['labels']);self.assertEqual(restored['label_order'],source['label_order'])
 def test_invalid_programs_and_stale_revision_do_not_write(self):
  before=hashes(self.root);bad=[]
  for rows in [[['delay'],['end']],[['goto','Missing']],[['goto','Start']],[['createsprite','Missing',0,2],['end']],[['delay',1]]]:
   value=program();value['labels']={'Start':rows};bad.append(value)
  for value in bad:
   with self.subTest(value=value),self.assertRaises(ValueError):content.preview(dict(operations=[op('TACKLE',value)]))
  self.assertEqual(before,hashes(self.root))
  with self.assertRaises(FileExistsError):animations.save(studio,'TACKLE',program(),'stale')
  self.assertEqual(before,hashes(self.root))
 def test_native_binding_and_authored_consumers_remain_distinct(self):
  old=studio.table_root(animations.TABLE)[2];move=content.read_target('moves','TACKLE');move['value']['animation']='SCRATCH';content.save_batch([move])
  content.save_batch(content.preview(dict(operations=[op('TACKLE',program())]))['drafts'])
  current=studio.table_root(animations.TABLE)[2];self.assertEqual(current['moves']['TACKLE']['entry'],old['moves']['SCRATCH']['entry'])
  plan=dict(operations=[dict(tool='move.create',target='CUSTOM_ANIM',args_json=json.dumps(dict(template='TACKLE',changes=dict(animation='TACKLE'))))]);content.save_batch(content.preview(plan)['drafts'])
  current=studio.table_root(animations.TABLE)[2];self.assertEqual(current['moves']['CUSTOM_ANIM']['entry'],'StudioAnim_5441434b4c45_Start')
  content.save_batch(content.preview(dict(operations=[op('CUSTOM_ANIM',program(24))]))['drafts'])
  move=content.read_target('moves','CUSTOM_ANIM');move['value']['animation']='CUSTOM_ANIM';content.save_batch([move]);current=studio.table_root(animations.TABLE)[2]
  self.assertEqual(current['moves']['CUSTOM_ANIM']['entry'],'StudioAnim_435553544f4d5f414e494d_Start')
  restored=program();restored['enabled']=False
  content.save_batch(content.preview(dict(operations=[op('TACKLE',restored),op('CUSTOM_ANIM',restored)]))['drafts'])
  current=studio.table_root(animations.TABLE)[2]
  self.assertEqual(current['moves']['CUSTOM_ANIM']['entry'],old['moves']['TACKLE']['entry'])
  self.assertEqual(animations.read(studio,'CUSTOM_ANIM')['value']['entry'],old['moves']['TACKLE']['entry'])
 def test_batch_rollback_and_repeated_edit_cleanup(self):
  content.save_batch(content.preview(dict(operations=[op('TACKLE',program())]))['drafts']);before=hashes(self.root)
  drafts=content.preview(dict(operations=[op('TACKLE',program(20)),op('SCRATCH',program(30))]))['drafts'];write=studio.write_checked;calls=0
  def fail(*args,**kwargs):
   nonlocal calls
   calls+=1
   if calls==2:raise OSError('injected animation write failure')
   return write(*args,**kwargs)
  with patch.object(studio,'write_checked',side_effect=fail),self.assertRaises(OSError):content.save_batch(drafts)
  self.assertEqual(before,hashes(self.root));content.save_batch(drafts)
  current=studio.table_root(animations.TABLE)[2];self.assertEqual(sum(n.startswith('StudioAnim_5441434b4c45_') for n in current['labels']),2)
 def test_only_unchanged_sibling_program_versions_are_rebased(self):
  import studio_pending_revisions as revisions
  a=animations.read(studio,'TACKLE');b=animations.read(studio,'SCRATCH')
  descriptors=[dict(table=animations.TABLE,id=k,revision=v['revision']) for k,v in [('TACKLE',a),('SCRATCH',b)]]
  result=revisions.commit(studio,descriptors,lambda:dict(revision=animations.save(studio,'TACKLE',program(),a['revision'])))
  self.assertEqual([r['id'] for r in result['rebased']],['SCRATCH'])
  self.assertEqual(result['rebased'][0]['previous_revision'],b['revision'])
  self.assertEqual(result['rebased'][0]['revision'],animations.read(studio,'SCRATCH')['revision'])

if __name__=='__main__':unittest.main()
