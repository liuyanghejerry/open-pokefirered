import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
class TypechartTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name);(self.root/'assets').mkdir()
        for src in (studio.ROOT/'assets').iterdir():
            if src.name=='typechart.json':shutil.copy2(src,self.root/'assets'/src.name)
            else:(self.root/'assets'/src.name).symlink_to(src)
        (self.root/'crates').symlink_to(studio.ROOT/'crates');self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
    def tearDown(self):self.patch.stop();self.temp.cleanup()
    def op(self,attack,defense,value):return dict(tool='record.patch',target='typechart:'+attack,args_json=json.dumps(dict(path=[defense],value=value)))
    def test_sparse_neutral_and_atomic_multirow_save(self):
        self.assertEqual(studio.read_record('typechart','TYPE_FIRE')['value']['TYPE_GRASS'],20)
        self.assertEqual(studio.read_record('typechart','TYPE_FIRE')['value']['TYPE_NORMAL'],10)
        p=self.root/'assets/typechart.json';before=p.read_bytes();old=json.loads(before)
        proposal=content.preview(dict(operations=[self.op('TYPE_FIRE','TYPE_GRASS',5),self.op('TYPE_WATER','TYPE_FIRE',0)]));self.assertEqual(p.read_bytes(),before)
        content.save_batch(proposal['drafts']);self.assertEqual(studio.read_record('typechart','TYPE_FIRE')['value']['TYPE_GRASS'],5);self.assertEqual(studio.read_record('typechart','TYPE_WATER')['value']['TYPE_FIRE'],0)
        self.assertEqual([r for r in json.loads(p.read_text()) if r[0] not in ('TYPE_FIRE','TYPE_WATER')],[r for r in old if r[0] not in ('TYPE_FIRE','TYPE_WATER')])
        with self.assertRaises(FileExistsError):content.save_batch(proposal['drafts'])
    def test_invalid_values_and_type(self):
        for value in (True,1,30,'20',-1):
            with self.assertRaises(ValueError):content.preview(dict(operations=[self.op('TYPE_FIRE','TYPE_GRASS',value)]))
        with self.assertRaises(ValueError):studio.read_record('typechart','TYPE_FAIRY')
    def test_second_write_failure_rolls_back(self):
        proposal=content.preview(dict(operations=[self.op('TYPE_FIRE','TYPE_GRASS',5),self.op('TYPE_WATER','TYPE_FIRE',0)]));p=self.root/'assets/typechart.json';before=p.read_bytes();save=studio.studio_typechart.save
        def fail(adapter,key,*args):
            result=save(adapter,key,*args)
            if key=='TYPE_WATER':raise OSError('failed after write')
            return result
        with patch.object(studio.studio_typechart,'save',side_effect=fail):
            with self.assertRaises(OSError):content.save_batch(proposal['drafts'])
        self.assertEqual(p.read_bytes(),before)
if __name__=='__main__':unittest.main()
