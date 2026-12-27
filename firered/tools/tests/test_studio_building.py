"""AI building authoring uses the editor's native-pixel stretch and save path."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content

class BuildingTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name);(self.root/'assets').mkdir()
        for source in (studio.ROOT/'assets').iterdir():
            if source.name=='editor':shutil.copytree(source,self.root/'assets/editor')
            else:(self.root/'assets'/source.name).symlink_to(source)
        for name in ('crates','tools','docs'):(self.root/name).symlink_to(studio.ROOT/name)
        self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
    def tearDown(self):self.patch.stop();self.temp.cleanup()
    def plan(self,rect=None,prefab='真新镇住宅'):
        return dict(operations=[dict(tool='map.create',target='Custom_Building',args_json=json.dumps(dict(template='PalletTown',width=20,height=20,fill=0x3001))),dict(tool='map.building',target='Custom_Building',args_json=json.dumps(dict(prefab=prefab,rect=rect or [3,3,11,9])))])
    def test_building_create_preview_save_preserves_single_door_and_surroundings(self):
        plan=self.plan();proposal=content.preview(plan);v=proposal['drafts'][0]['value'];info=studio.read_map('PalletTown');doors=set(info['door_tiles'])
        self.assertNotIn('Custom_Building',studio.map_registry())
        self.assertEqual([(x,y) for y in range(20) for x in range(20) if v['blocks'][y*20+x]&1023 in doors],[(7,9)])
        self.assertTrue(all(v['blocks'][y*20+x]==0x3001 for y in range(20) for x in range(20) if not(3<=x<=11 and 3<=y<=9)))
        self.assertEqual(json.loads(v['events_json'])['warps'],[])
        source=next(p['pattern'] for p in info['prefabs']['items'] if p['name']=='真新镇住宅')
        self.assertEqual(v['blocks'][3*20+3],source['cells'][0])
        self.assertEqual(v['blocks'][9*20+11],source['cells'][-1])
        content.save_batch(proposal['drafts']);self.assertEqual(studio.read_map('Custom_Building')['blocks'],v['blocks'])
    def test_invalid_regions_and_unknown_prefabs_rejected(self):
        for rect in ([3,3,4,4],[18,3,24,9],[-1,3,11,9],[3,3,11,True]):
            with self.subTest(rect=rect),self.assertRaises(ValueError):content.preview(self.plan(rect))
        with self.assertRaises(ValueError):content.preview(self.plan(prefab='missing'))
    def test_events_in_pending_context_are_protected(self):
        proposal=content.preview(dict(operations=self.plan()['operations'][:1]));draft=proposal['drafts'][0]
        events=json.loads(draft['value']['events_json']);events['objects']=[dict(x=5,y=5,graphics_id='OBJ_EVENT_GFX_WOMAN_1',script='0',flag='0')]
        draft['value']['events_json']=json.dumps(events)
        with self.assertRaisesRegex(ValueError,'map.building：建筑区域包含事件'):content.preview(dict(operations=self.plan()['operations'][1:]),dict(drafts=[draft]))
if __name__=='__main__':unittest.main()
