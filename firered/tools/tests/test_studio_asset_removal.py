import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,tempfile,unittest
from pathlib import Path
import studio_assets,studio_asset_removal as removal,studio_ow

class AssetRemovalTests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory();self.root=Path(self.tmp.name);(self.root/'assets/editor').mkdir(parents=True)
        self.bundle=dict(version=1,id='unused_art',name='Unused art',palette=['#000000']*16,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='sprite',name='Sprite',width=24,height=24,frames=[[0]*576])])
        studio_assets.save(self.root,self.bundle,'new');self.revision=studio_assets.revision(self.bundle);self.key=studio_ow.name(self.bundle['id'],'sprite')
    def tearDown(self):self.tmp.cleanup()
    def write(self,name,value):
        path=self.root/'assets'/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_text(json.dumps(value))
    def test_reference_destinations(self):
        self.write('pokedex.json',{'species':[{'front_sprite':self.key}]})
        self.write('trainers.json',[{'pic':self.key}])
        self.write('item_icons.json',{'items':{'POTION':self.key}})
        self.write('maps/PalletTown/events.json',{'objects':[{'graphics_id':'OBJ_EVENT_GFX_'+self.key.upper()}]})
        self.write('editor/map-layouts.json',{'maps':{'Custom_Test':{'events_json':json.dumps({'objects':[{'graphics_id':'OBJ_EVENT_GFX_'+self.key.upper()}]}),'custom_tilesets':[self.bundle]}}})
        targets={(v['target']['table'],v['target']['id']) for v in removal.locations(self.root,self.bundle['id'])}
        self.assertEqual(targets,{('species','0'),('trainers','0'),('items','POTION'),('events','PalletTown'),('events','Custom_Test'),('maps','Custom_Test')})
    def test_final_reference_overrides(self):
        self.write('pokedex.json',{'species':[{'front_sprite':self.key}]})
        self.write('trainers.json',[{'id':'BEN','pic':self.key}])
        self.write('item_icons.json',{'items':{'POTION':self.key}})
        self.write('maps/Test/events.json',{'objects':[{'graphics_id':'OBJ_EVENT_GFX_'+self.key.upper()}]})
        self.write('editor/map-layouts.json',{'maps':{'Custom_Test':{'events_json':json.dumps({'objects':[{'graphics_id':'OBJ_EVENT_GFX_'+self.key.upper()}]}),'custom_tilesets':[self.bundle]}}})
        overrides={('species','0'):{'front_sprite':'native'},('trainers','BEN'):{'pic':'native'},('items','POTION'):{'icon':'potion'},('events','Test'):{'objects':[]},('events','Custom_Test'):{'objects':[]},('maps','Custom_Test'):{'custom_tilesets':[]}}
        self.assertEqual(removal.references(self.root,self.bundle['id'],overrides),[])
        overrides[('items','NEW')]={'icon':self.key}
        self.assertTrue(any('pending/items/NEW' in ref for ref in removal.references(self.root,self.bundle['id'],overrides)))
    def test_runtime_bindings_are_visible_and_protect_bundle(self):
        # Copy actual source assets so validation covers real slot dimensions.
        import studio_player_art, studio_window_art, studio_title_art, studio_intro_art, studio_battle_art, studio_screen_art
        import firered_studio as studio, studio_content_tools as content
        from unittest.mock import patch
        from types import SimpleNamespace
        source=SimpleNamespace(ROOT=Path(__file__).resolve().parents[2])
        cases=[
            (studio_screen_art.create, {'slot':'berry_pouch_bg'}, 'screen_layers', 'berry_pouch_bg', None),
            (studio_battle_art.create, {'terrain':'grass'}, 'battle_backgrounds', 'grass', 'background'),
            (studio_player_art.create, {'slot':'walk'}, 'player_sheets', 'walk', 'walk'),
            (studio_window_art.create, {'slot':'dialogue'}, 'window_frames', 'dialogue', 'dialogue'),
            (studio_title_art.create, {'slot':'box'}, 'title_layers', 'box', None),
            (studio_intro_art.create, {'slot':'oak'}, 'intro_portraits', 'oak', None),
        ]
        for create,args,field,slot,value in cases:
            with self.subTest(field=field):
                bundle=create(source,'bound_art',args)
                if value is None:value=bundle['source_resource'].get('prefab_layers',[p['id'] for p in bundle['prefabs']])
                bundle[field]={slot:value}
                studio_assets.save(self.root,bundle,'new')
                refs=removal.references(self.root,'bound_art')
                self.assertTrue(any(slot in ref for ref in refs))
                self.assertEqual([r['source'] for r in removal.locations(self.root,'bound_art')],refs)
                with self.assertRaisesRegex(ValueError,'仍被引用'):
                    removal.remove(self.root,'bound_art',studio_assets.revision(bundle))
                with patch.object(studio,'ROOT',self.root):
                    proposal=dict(operations=[dict(tool='record.remove',target='assets:bound_art',args_json='{}')])
                    before=studio_assets.path(self.root).read_bytes()
                    with self.assertRaisesRegex(ValueError,'仍被引用'):content.preview(proposal)
                    self.assertEqual(studio_assets.path(self.root).read_bytes(),before)
                del bundle[field]
                rev=studio_assets.read(self.root,'bound_art')['revision']
                studio_assets.save(self.root,bundle,rev)
                removal.remove(self.root,'bound_art',studio_assets.revision(bundle))

    def test_remove_only_target(self):
        other=copy.deepcopy(self.bundle);other['id']='keep';studio_assets.save(self.root,other,'new')
        removal.remove(self.root,self.bundle['id'],self.revision)
        self.assertEqual(studio_assets.library(self.root)['tilesets'],[other])
    def test_reject_stale_revision(self):
        with self.assertRaises(FileExistsError):removal.remove(self.root,self.bundle['id'],'old')
        self.assertEqual(studio_assets.read(self.root,self.bundle['id'])['value'],self.bundle)
    def test_all_game_bindings_block_removal(self):
        cases=[('pokedex.json',{'species':[{'front_sprite':self.key}]}),('trainers.json',[{'pic':self.key}]),('item_icons.json',{'items':{'POTION':self.key}}),('maps/Test/events.json',{'objects':[{'graphics_id':'OBJ_EVENT_GFX_'+self.key.upper()}]}),('editor/map-layouts.json',{'maps':{'Test':{'events_json':json.dumps({'objects':[{'graphics_id':'OBJ_EVENT_GFX_'+self.key.upper()}]})}}}),('editor/map-layouts.json',{'maps':{'Test':{'custom_tilesets':[self.bundle]}}})]
        for filename,value in cases:
            with self.subTest(filename=filename,value=value):
                self.write(filename,value);self.assertTrue(removal.references(self.root,self.bundle['id']))
                with self.assertRaisesRegex(ValueError,'仍被引用'):removal.remove(self.root,self.bundle['id'],self.revision)
                self.assertEqual(studio_assets.read(self.root,self.bundle['id'])['value'],self.bundle)
                (self.root/'assets'/filename).unlink()

if __name__=='__main__':unittest.main()
