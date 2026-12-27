import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
import studio_regions as regions

class MapSettingsTests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory();self.root=Path(self.tmp.name)
        (self.root/'crates').symlink_to(studio.ROOT/'crates');(self.root/'assets').mkdir()
        for p in (studio.ROOT/'assets').iterdir():
            if p.name=='editor':shutil.copytree(p,self.root/'assets/editor')
            else:(self.root/'assets'/p.name).symlink_to(p)
        self.p=patch.object(studio,'ROOT',self.root);self.p.start()
    def tearDown(self):self.p.stop();self.tmp.cleanup()
    def op(self,tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
    def test_native_preview_save_conflict_and_region_type(self):
        before=studio.read_record('map-settings','PalletTown');events=studio.read_map('PalletTown')['events'];p=studio.table_root('map-settings')[0];raw=p.read_bytes()
        change=dict(map_type='MAP_TYPE_INDOOR',music='MUS_ROUTE1',allow_running=False,allow_cycling=False)
        proposal=content.preview({'operations':[self.op('map.settings','PalletTown',changes=change)]})
        self.assertEqual(p.read_bytes(),raw);content.save_batch(proposal['drafts'])
        self.assertEqual(studio.read_record('map-settings','PalletTown')['value'],{**before['value'],**change})
        self.assertEqual(studio.read_map('PalletTown')['events'],events)
        self.assertFalse(next(n for n in regions.snapshot()[0] if n['id']=='PalletTown')['outdoors'])
        with self.assertRaises(FileExistsError):content.save_batch(proposal['drafts'])
    def test_new_map_and_settings_share_atomic_batch(self):
        ops=[self.op('map.create','Custom_Settings',template='PalletTown',width=8,height=8,fill=0x3001),self.op('map.settings','Custom_Settings',changes=dict(music='MUS_ROUTE1',allow_cycling=False))]
        drafts=content.preview({'operations':ops})['drafts'];original=studio.save_record
        def fail(table,*args,**kwargs):
            if table=='map-settings':raise OSError('injected write failure')
            return original(table,*args,**kwargs)
        with patch.object(studio,'save_record',side_effect=fail),self.assertRaises(OSError):content.save_batch(drafts)
        self.assertNotIn('Custom_Settings',studio.map_registry())
        content.save_batch(drafts);self.assertEqual(studio.read_record('map-settings','Custom_Settings')['value']['music'],'MUS_ROUTE1')
        for change in [dict(music='MUS_NONEXISTENT'),dict(allow_running=1),dict(weather='rain')]:
            with self.assertRaises(ValueError):content.preview({'operations':[self.op('map.settings','Custom_Settings',changes=change)]})
    def test_generic_patch_uses_same_validation(self):
        op=self.op('record.patch','map-settings:PalletTown',path=['music'],value='MUS_NONEXISTENT')
        with self.assertRaises(ValueError):content.preview({'operations':[op]})

if __name__=='__main__':unittest.main()
