import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,unittest
from unittest.mock import patch
from test_studio_moves import MoveTests
import firered_studio as studio
import studio_content_tools as content
import studio_move_removal as removal

class MoveRemovalTests(MoveTests):
 def create_move(self):
  move=studio.studio_moves.create(studio,'CUSTOM_RETIRE_MOVE','TACKLE');studio.save_record('moves',move['name'],move,'new');return move
 def test_retire_preserves_ids_and_animation(self):
  move=self.create_move();before=copy.deepcopy(studio.table_root('moves')[3]);art=(self.root/'assets/move_anims.json').read_bytes();i=len(before)-1
  plan=content.preview(dict(operations=[dict(tool='record.remove',target='moves:'+move['name'],args_json='{}')]))
  content.save_batch(plan['drafts']);rows=studio.table_root('moves')[3];self.assertEqual(rows[:-1],before[:-1]);self.assertEqual({k:v for k,v in rows[-1].items() if k!='studio_retired'},move);self.assertTrue(rows[-1]['studio_retired']);self.assertEqual((self.root/'assets/move_anims.json').read_bytes(),art)
  self.assertTrue(studio.read_record('moves',str(i))['retired']);self.assertNotIn(str(i),[r['id'] for r in studio.records('moves')]);self.assertNotIn(move['name'],studio.field_choices()['moves'])
  self.assertNotIn(move['name'],studio.studio_growth.read(studio,'PIKACHU')['choices']['move']);self.assertNotIn(move['name'],studio.field_choices()['animation'])
  with self.assertRaises(FileExistsError):studio.studio_moves.create(studio,move['name'],'TACKLE')
  with self.assertRaises(ValueError):studio.save_record('moves',str(i),move,studio.read_record('moves',str(i))['revision'])
  for value in ({'moves':[move['name']]},['checkpartymove',[str(i)]],['buffermovename',['STR_VAR_1',hex(i)]]):
   with self.assertRaisesRegex(ValueError,'退役'):removal.reject_retired(studio,value)
 def test_native_and_numeric_references(self):
  with self.assertRaises(ValueError):removal.index(studio,'TACKLE')
  move=self.create_move();i=len(studio.table_root('moves')[3])-1
  for v in (str(i),hex(i)):
   self.assertTrue(any('数字编号' in r for r in removal.references(studio,move['name'],{('scripts','Number'):{'stmts':{'Number':[['checkpartymove',[v]]]}}})))
 def test_trainer_reference_migration_and_rollback(self):
  move=self.create_move();record=studio.read_record('trainers','0');original=copy.deepcopy(record['value']);record['value']['party'][0]['moves']=[move['name']];studio.save_record('trainers','0',record['value'],record['revision'])
  with self.assertRaisesRegex(ValueError,'仍被引用'):content.preview(dict(operations=[dict(tool='record.remove',target='moves:'+move['name'],args_json='{}')]))
  plan=content.preview(dict(operations=[dict(tool='record.patch',target='trainers:0',args_json=json.dumps(dict(path=['party'],value=original['party']))),dict(tool='record.remove',target='moves:'+move['name'],args_json='{}')]))
  before={n:(self.root/'assets'/n).read_bytes() for n in ('pokedex.json','trainers.json','move_anims.json')}
  with patch.object(removal,'save',side_effect=OSError('injected retire failure')):
   with self.assertRaises(OSError):content.save_batch(plan['drafts'])
  for n,raw in before.items():self.assertEqual((self.root/'assets'/n).read_bytes(),raw)
  content.save_batch(plan['drafts']);self.assertEqual(studio.read_record('trainers','0')['value'],original);self.assertTrue(studio.table_root('moves')[3][-1]['studio_retired'])
 def test_growth_and_machine_references(self):
  move=self.create_move()
  for filename in ('growth.json','egg_moves.json','items.json'):
   p=self.root/'assets'/filename;src=p.resolve();p.unlink();shutil.copy2(src,p)
  p=self.root/'assets/growth.json';d=json.loads(p.read_text());d['learnsets']['PIKACHU'].append([50,move['name']]);p.write_text(json.dumps(d))
  p=self.root/'assets/egg_moves.json';d=json.loads(p.read_text());d['PIKACHU']=[move['name']];p.write_text(json.dumps(d))
  p=self.root/'assets/items.json';d=json.loads(p.read_text());j=next(i for i,r in enumerate(d) if r.get('teach'));old=copy.deepcopy(d[j]);d[j]['teach']=move['name'];p.write_text(json.dumps(d))
  refs=removal.references(studio,move['name']);self.assertTrue(any('learnsets/PIKACHU' in r for r in refs));self.assertTrue(any('egg_moves' in r for r in refs));self.assertTrue(any('teach' in r for r in refs))
  g=studio.studio_growth.read(studio,'PIKACHU')['value'];g['learnset']=[r for r in g['learnset'] if r['move']!=move['name']];g['egg_moves']=[]
  self.assertFalse(removal.references(studio,move['name'],{('growth','PIKACHU'):g,('items',str(j)):old}))
if __name__=='__main__':unittest.main()
