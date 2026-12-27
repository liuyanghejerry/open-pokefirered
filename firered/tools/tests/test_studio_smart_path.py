import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
from test_studio_building import BuildingTests
import studio_content_tools as content
import firered_studio as studio
class SmartPathTests(unittest.TestCase):
    setUp=BuildingTests.setUp
    tearDown=BuildingTests.tearDown
    def plan(self,**changes):
        args=dict(tiles=[211,212,213,219,220,221,227,228,229],rect=[3,3,8,5]);args.update(changes)
        return dict(operations=[dict(tool='map.create',target='Custom_Smart',args_json=json.dumps(dict(template='PalletTown',width=16,height=12,fill=0x5401))),dict(tool='map.smart-path',target='Custom_Smart',args_json=json.dumps(args))])
    def test_core_edges_metadata_and_save(self):
        p=content.preview(self.plan());v=p['drafts'][0]['value'];blocks=v['blocks']
        self.assertTrue(all(b&0xfc00==0x5400 for b in blocks))
        for x,y,tile in [(3,3,211),(4,3,212),(9,3,213),(3,6,227),(9,6,229),(5,4,220)]:self.assertEqual(blocks[y*16+x]&1023,tile)
        self.assertEqual(blocks[0],0x5401)
        content.save_batch(p['drafts']);self.assertEqual(studio.read_map('Custom_Smart')['blocks'],blocks)
    def test_invalid_tiles_and_bounds(self):
        for args in (dict(tiles=[1]),dict(tiles=[9999]*9),dict(rect=[0,0,20,4])):
            with self.assertRaises(ValueError):content.preview(self.plan(**args))
    def test_pending_event_in_retile_margin_is_protected(self):
        p=content.preview(dict(operations=self.plan()['operations'][:1]));draft=p['drafts'][0]
        events=json.loads(draft['value']['events_json']);events['warps']=[dict(x=2,y=3,elevation=0,dest_map='MAP_PALLET_TOWN',dest_warp_id=0)];draft['value']['events_json']=json.dumps(events)
        with self.assertRaisesRegex(ValueError,'map.smart-path：智能路径影响区域包含事件'):content.preview(dict(operations=self.plan()['operations'][1:]),dict(drafts=[draft]))
if __name__=='__main__':unittest.main()
