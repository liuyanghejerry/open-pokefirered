import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,unittest
from test_studio_building import BuildingTests
import studio_content_tools as content
import firered_studio as studio
class MazeTests(unittest.TestCase):
    setUp=BuildingTests.setUp
    tearDown=BuildingTests.tearDown
    def plan(self,**changes):
        args=dict(brush='forest',rect=[3,3,16,14],floor=1,seed=42);args.update(changes)
        return dict(operations=[dict(tool='map.create',target='Custom_Maze',args_json=json.dumps(dict(template='PalletTown',width=22,height=20,fill=0x3008))),dict(tool='map.maze',target='Custom_Maze',args_json=json.dumps(args))])
    def test_preview_and_save(self):
        p=content.preview(self.plan());v=p['drafts'][0]['value'];self.assertEqual(v,content.preview(self.plan())['drafts'][0]['value'])
        self.assertTrue(all(v['blocks'][y*22+x]==0x3008 for y in range(20) for x in range(22) if x<3 or x>16 or y<3 or y>14))
        content.save_batch(p['drafts']);self.assertEqual(studio.read_map('Custom_Maze')['blocks'],v['blocks'])
    def test_invalid_inputs(self):
        for changes in [dict(seed=-1),dict(seed=True),dict(rect=[1,1,8,8]),dict(brush='pond'),dict(brush='walls',tiles=[1]),dict(floor=9999)]:
            with self.subTest(changes=changes),self.assertRaises(ValueError):content.preview(self.plan(**changes))
    def test_wall_tiles(self):
        p=content.preview(self.plan(brush='walls',tiles=[211,212,213,219,220,221,227,228,229]));v=p['drafts'][0]['value'];self.assertTrue(any(b&0xc00 for b in v['blocks']))
if __name__=='__main__':unittest.main()
