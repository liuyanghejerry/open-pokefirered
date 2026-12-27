import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,unittest
from unittest.mock import patch
import test_studio_ferry_ports as fixture
from test_studio_audio_import import op
import firered_studio as studio,studio_content_tools as content,studio_ferry_menu as menu

LABELS=dict(other='MORE PORTS',exit='STAY HERE')
def operations():return [op('record.patch','ferry-menu:overview',path=[k],value=v) for k,v in LABELS.items()]

class FerryMenuTests(unittest.TestCase):
 setUp=fixture.FerryPortTests.setUp
 tearDown=fixture.FerryPortTests.tearDown
 def plan(self,*ops,context=None):return content.preview(dict(operations=list(ops)),context)['drafts']
 def test_default_and_saved_labels_preserve_source_and_native_destinations(self):
  self.assertEqual(menu.read(studio,'overview')['value'],dict(other='OTHER',exit='EXIT'));self.assertEqual(studio.records('ferry-menu'),[dict(id='overview',label='其他目的地与退出文案')])
  self.assertEqual(next(t['count'] for t in studio.catalog()['tables'] if t['id']=='ferry-menu'),1)
  path=studio.table_root('ferry-menu')[0];before=json.loads(path.read_text());ports=studio.table_root('ferry-ports')[1];p=self.plan(*operations());self.assertEqual(len(p),1);content.save_batch(p)
  after=json.loads(path.read_text());self.assertEqual({k:v for k,v in before.items() if k not in LABELS},{k:v for k,v in after.items() if k not in LABELS});self.assertEqual(menu.read(studio,'overview')['value'],LABELS);self.assertEqual(studio.table_root('ferry-ports')[1],ports)
  with self.assertRaises(FileExistsError):content.save_batch(p)
 def test_invalid_text_shape_identity_and_deletion_rejected(self):
  for value in ['',None,True,' '*3,'W'*14,'A'*15,'GO\nBACK','{PLAYER}','其他','END$']:
   with self.subTest(value=value),self.assertRaises(ValueError):self.plan(op('record.patch','ferry-menu:overview',path=['exit'],value=value))
  for value in [dict(exit='EXIT'),dict(LABELS,source='overwrite')]:
   with self.assertRaises(ValueError):self.plan(op('record.patch','ferry-menu:overview',path=[],value=value))
  with self.assertRaises(ValueError):menu.read(studio,'exit')
  with self.assertRaises(ValueError):self.plan(op('record.remove','ferry-menu:overview'))
 def test_unsaved_context_and_direct_save_revision(self):
  pending=self.plan(operations()[0]);p=self.plan(operations()[1],context=dict(drafts=pending));self.assertEqual(p[0]['value'],LABELS);content.save_batch(p)
  row=menu.read(studio,'overview');row['value']['exit']='LEAVE';studio.save_record('ferry-menu','overview',row['value'],row['revision']);self.assertEqual(menu.read(studio,'overview')['value']['exit'],'LEAVE')
  with self.assertRaises(FileExistsError):studio.save_record('ferry-menu','overview',row['value'],row['revision'])
 def test_late_route_save_failure_restores_all_menu_source_bytes(self):
  p=self.plan(*operations(),op('ferry.route','0:1',eastbound=True,number=7));files=[studio.table_root(t)[0] for t in ['ferry-menu','ferry-routes']];before={p:p.read_bytes() for p in files}
  with patch.object(studio.studio_ferry_routes,'save',side_effect=OSError('late ferry route failure')),self.assertRaises(OSError):content.save_batch(p)
  self.assertEqual({p:p.read_bytes() for p in files},before)

if __name__=='__main__':unittest.main()
