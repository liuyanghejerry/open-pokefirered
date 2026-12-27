import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,unittest
from unittest.mock import patch
import test_studio_menus as fixtures
import firered_studio as studio
import studio_content_tools as content
import studio_starters as starters
class StarterTests(unittest.TestCase):
 def setUp(self):
  self.fixture=fixtures.MenuTests();self.fixture.setUp();self.root=self.fixture.root
  for name in ['scripts','text']:
   path=self.root/'assets'/name;original=path.resolve();path.unlink();shutil.copytree(original,path)
 def tearDown(self):self.fixture.tearDown()
 def op(self,slot='0',**changes):
  args=dict(species='PIKACHU',level=9,prompt='Would you like PIKACHU?$');args.update(changes)
  return dict(tool='starter.configure',target=slot,args_json=json.dumps(args))
 def test_three_slots_update_script_and_text_only(self):
  for slot,ball in enumerate(starters.BALLS):
   root=starters.PREFIX+'EventScript_'+ball+'Ball';old=studio.read_record('scripts',root)['value'];plan=content.preview(dict(operations=[self.op(str(slot))]));self.assertEqual(len(plan['drafts']),2)
   content.save_batch(plan['drafts']);value=studio.read_record('scripts',root)['value']
   self.assertIn(['setvar',['VAR_TEMP_2','SPECIES_PIKACHU']],value['stmts'][root])
   self.assertIn(['givemon',['VAR_TEMP_2','9']],value['stmts'][starters.PREFIX+'EventScript_ChoseStarter'])
   self.assertEqual(value['stmts'][starters.PREFIX+'EventScript_RivalTakesStarter'],old['stmts'][starters.PREFIX+'EventScript_RivalTakesStarter'])
   self.assertEqual(studio.read_record('texts',starters.PREFIX+'Text_OakChoosing'+ball)['value'],'Would you like PIKACHU?$')
 def test_context_preserved_and_invalid_requests_rejected(self):
  root=starters.PREFIX+'EventScript_BulbasaurBall';data=studio.read_record('scripts',root)
  value=copy.deepcopy(data['value']);value['stmts'][root][0]=['lockall',[]]
  context=dict(drafts=[dict(table='scripts',id=root,value=value,revision=data['revision'])])
  proposal=content.preview(dict(operations=[self.op()]),context)
  row=next(d for d in proposal['drafts'] if d['table']=='scripts');self.assertEqual(row['value']['stmts'][root][0],['lockall',[]])
  for kwargs in [dict(species='BAD'),dict(level=True),dict(level=101),dict(prompt='')]:
   with self.assertRaises(ValueError):content.preview(dict(operations=[self.op(**kwargs)]))
  with self.assertRaises(ValueError):content.preview(dict(operations=[self.op('3')]))
 def test_late_save_failure_rolls_back_script_and_prompt(self):
  files=[self.root/'assets/scripts/objects.json',self.root/'assets/text/lines.json'];before={p:p.read_bytes() for p in files}
  proposal=content.preview(dict(operations=[self.op()]));write=studio.write_checked;calls=0
  def fail(*args):
   nonlocal calls
   calls+=1
   if calls==2:raise OSError('script write failed')
   return write(*args)
  with patch.object(studio,'write_checked',side_effect=fail),self.assertRaises(OSError):content.save_batch(proposal['drafts'])
  self.assertTrue(all(p.read_bytes()==raw for p,raw in before.items()))
if __name__=='__main__':unittest.main()
