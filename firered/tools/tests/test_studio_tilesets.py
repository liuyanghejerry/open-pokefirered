import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
import studio_tilesets as tilesets

class TilesetTests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory();self.root=Path(self.tmp.name)
        (self.root/'crates').symlink_to(studio.ROOT/'crates');(self.root/'assets').mkdir()
        for p in (studio.ROOT/'assets').iterdir():
            if p.name=='editor':shutil.copytree(p,self.root/'assets/editor')
            else:(self.root/'assets'/p.name).symlink_to(p)
        self.p=patch.object(studio,'ROOT',self.root);self.p.start()
    def tearDown(self):self.p.stop();self.tmp.cleanup()
    def test_migration_preserves_attributes_events_and_roundtrips(self):
        name='PalletTown';before=content.read_target('maps',name);m=studio.read_map(name)
        used={b&1023 for b in before['value']['blocks']+m['border_default']['blocks']}
        operation=dict(tool='map.tileset',target=name,args_json=json.dumps(dict(source='ViridianCity',mapping={str(i):1 for i in used})))
        source=studio.studio_layouts.path(studio.ROOT);old=source.read_bytes()
        draft=content.preview({'operations':[operation]})['drafts'][0]
        self.assertEqual(source.read_bytes(),old)
        self.assertEqual([b&~1023 for b in draft['value']['blocks']],[b&~1023 for b in before['value']['blocks']])
        content.save_batch([draft]);fresh=studio.read_map(name)
        self.assertEqual(fresh['tileset_map'],'ViridianCity');self.assertEqual(fresh['events'],m['events'])
        self.assertEqual(fresh['atlas'],studio.png(studio.atlas(studio.map_registry(native_only=True)['ViridianCity'])[0]))
        self.assertEqual(fresh['blocks'],draft['value']['blocks'])
        self.assertEqual(studio.map_info(name)['map'],studio.map_registry(native_only=True)[name]['map'])
        # Subsequent painting/saving preserves the material selection.
        again=content.read_target('maps',name);content.save_batch([again]);self.assertEqual(studio.read_map(name)['tileset_map'],'ViridianCity')
        with self.assertRaises(FileExistsError):content.save_batch([draft])
        undo=dict(before,revision=content.read_target('maps',name)['revision']);content.save_batch([undo])
        self.assertEqual(studio.read_map(name)['atlas'],m['atlas'])
        self.assertEqual(studio.read_map(name)['border_pattern'],m['border_pattern'])
        self.assertEqual(studio.read_map(name)['border_fill'],m['border_fill'])
    def test_incomplete_mapping_and_stale_target_do_not_write(self):
        before=content.read_target('maps','PalletTown');v=before['value'];m=studio.read_map('PalletTown')
        with self.assertRaisesRegex(ValueError,'缺少'):tilesets.migrate(studio,'PalletTown',v,'ViridianCity',{})
        used={b&1023 for b in v['blocks']+m['border_default']['blocks']}
        value=tilesets.migrate(studio,'PalletTown',v,'ViridianCity',{str(i):1 for i in used});value['tileset_revision']='stale'
        draft=dict(before,value=value);path=studio.studio_layouts.path(studio.ROOT);raw=path.read_bytes()
        with self.assertRaises(FileExistsError):content.save_batch([draft])
        self.assertEqual(path.read_bytes(),raw)
    def test_create_then_change_tileset_in_same_batch(self):
        ops=[dict(tool='map.create',target='Custom_TilesetTest',args_json=json.dumps(dict(template='PalletTown',width=8,height=8,fill=0x3001)))]
        # New maps already use an explicit border fill; no template border IDs needed.
        ids={b&1023 for b in studio.read_map('PalletTown')['border_default']['blocks']}|{1}
        ops.append(dict(tool='map.tileset',target='Custom_TilesetTest',args_json=json.dumps(dict(source='ViridianCity',mapping={str(i):1 for i in ids}))))
        draft=content.preview({'operations':ops})['drafts'];content.save_batch(draft)
        self.assertEqual(studio.read_map('Custom_TilesetTest')['tileset_map'],'ViridianCity')

if __name__=='__main__':unittest.main()
