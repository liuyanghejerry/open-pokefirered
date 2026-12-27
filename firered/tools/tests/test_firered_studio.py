"""Adapter integration tests use copies; never mutate game content for testing."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import shutil
import tempfile
import unittest
import threading
from http.server import ThreadingHTTPServer
from urllib.request import Request, build_opener, ProxyHandler
from urllib.error import HTTPError
from studio_server import Handler
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio


class StudioTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory()
        self.root=Path(self.temp.name)
        (self.root/'assets').mkdir()
        for file in ['pokedex.json','trainers.json','items.json','move_anims.json','movements.json']:
            shutil.copy(studio.ROOT/'assets'/file,self.root/'assets'/file)
        # This adapter fixture patches every map lookup to one Pallet map.
        # Heal-point integration has a separate real multi-map fixture.
        (self.root/'assets/heal_locations.json').write_text('{"locations":{}}\n')
        # Ferry destination integration also has its own real multi-map fixture.
        (self.root/'assets/seagallop').mkdir()
        (self.root/'assets/seagallop/ports.json').write_text('{"ports":{}}\n')
        (self.root/'assets/seagallop/routes.json').write_text('{"routes":{}}\n')
        shutil.copytree(studio.ROOT/'assets/scripts',self.root/'assets/scripts')
        self.real_root=studio.ROOT
        self.override=patch.object(studio,'ROOT',self.root)
        self.override.start()

    def tearDown(self):
        self.override.stop();self.temp.cleanup()

    def test_shared_file_revision_prevents_species_move_lost_update(self):
        species=studio.read_record('species','1')
        moves=studio.read_record('moves','1')
        species['value']['base_hp']=46
        studio.save_record('species','1',species['value'],species['revision'])
        with self.assertRaises(FileExistsError):
            studio.save_record('moves','1',moves['value'],moves['revision'])
        self.assertEqual(studio.read_record('species','1')['value']['base_hp'],46)
        self.assertEqual(studio.read_record('moves','1')['value'],moves['value'])

    def test_rejects_corrupt_shape_ids_ranges_and_references_without_writes(self):
        original=(self.root/'assets/pokedex.json').read_bytes()
        row=studio.read_record('species','1')
        for field,value in [('base_hp',999),('base_hp',1.5),('name','UNKNOWN')]:
            edited=copy.deepcopy(row['value']);edited[field]=value
            with self.assertRaises(ValueError):studio.save_record('species','1',edited,row['revision'])
        self.assertEqual((self.root/'assets/pokedex.json').read_bytes(),original)
        row=studio.read_record('trainers','0');edited=copy.deepcopy(row['value']);edited['party'][0]['species']='DOES_NOT_EXIST'
        with self.assertRaises(ValueError):studio.save_record('trainers','0',edited,row['revision'])
        with self.assertRaises(ValueError):studio.read_record('../../etc/passwd','0')
        with self.assertRaises(ValueError):studio.read_record('species','-1')

    def map_fixture(self):
        with patch.object(studio,'ROOT',self.real_root):info=studio.map_info('PalletTown')
        copied={k:v for k,v in info.items()}
        for key,value in info.items():
            if isinstance(value,Path):
                target=self.root/value.name;shutil.copy(value,target);copied[key]=target
        return copied

    def test_map_paint_preserves_other_bits_and_protects_event_collision(self):
        info=self.map_fixture()
        with patch.object(studio,'map_info',return_value=info):
            doc=studio.read_map('PalletTown');blocks=doc['blocks'].copy()
            blocks[0]=(blocks[0]&~1023)|1
            revision=studio.save_map('PalletTown',blocks,doc['revision'])
            after=studio.read_map('PalletTown')
            self.assertEqual(after['blocks'][0]&~1023,doc['blocks'][0]&~1023)
            self.assertEqual(after['blocks'][1:],doc['blocks'][1:])
            with self.assertRaises(FileExistsError):studio.save_map('PalletTown',doc['blocks'],doc['revision'])
            event=doc['events']['warps'][0];i=event['y']*doc['width']+event['x'];blocks[i]^=3072
            with self.assertRaises(ValueError):studio.save_map('PalletTown',blocks,revision)
            with self.assertRaises(ValueError):studio.save_map('Unknown_Map',blocks,revision)

    def test_prefabs_persist_masks_filter_tilesets_and_detect_conflicts(self):
        info=self.map_fixture()
        with patch.object(studio,'map_info',return_value=info):
            pattern=dict(width=2,height=1,cells=[1,None],sourceCells=[1,2],fromMap=True)
            lib=studio.save_prefab('PalletTown','Tree',pattern,'new')
            self.assertEqual(lib['items'][0]['pattern'],pattern)
            self.assertEqual(studio.prefab_library(info),lib)
            with self.assertRaises(FileExistsError):studio.save_prefab('PalletTown','Other',pattern,'new')
            with self.assertRaises(ValueError):studio.save_prefab('PalletTown','Tree',pattern,lib['revision'])
            invalid=dict(width=1,height=1,cells=[None])
            with self.assertRaises(ValueError):studio.save_prefab('PalletTown','Empty',invalid,lib['revision'])
            info['palettes'].write_bytes(info['palettes'].read_bytes()+b'\0\0\0\0')
            self.assertEqual(studio.prefab_library(info)['items'],[])

    def test_event_positions_must_remain_inside_map(self):
        info=self.map_fixture()
        with patch.object(studio,'map_info',return_value=info),patch.object(studio,'map_registry',return_value={'PalletTown':info}):
            raw=info['events'].read_bytes();value=json.loads(raw)
            value['objects'][0]['x']=999
            with self.assertRaises(ValueError):studio.save_record('events','PalletTown',value,studio.revision(raw))
            self.assertEqual(info['events'].read_bytes(),raw)

    def test_http_save_conflicts_and_cross_origin_rejection(self):
        server=ThreadingHTTPServer(('127.0.0.1',0),Handler)
        thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
        base=f'http://127.0.0.1:{server.server_port}'
        opener=build_opener(ProxyHandler({}))
        def post(payload,origin=None):
            headers={'Content-Type':'application/json'}
            if origin:headers['Origin']=origin
            return opener.open(Request(base+'/api/studio/save-record',data=json.dumps(payload).encode(),headers=headers))
        try:
            row=json.loads(opener.open(base+'/api/studio/record?table=species&id=1').read())
            row['value']['base_hp']=47
            payload=dict(table='species',id='1',value=row['value'],revision=row['revision'])
            with self.assertRaises(HTTPError) as e:post(payload,'https://example.com')
            self.assertEqual(e.exception.code,403);e.exception.close()
            self.assertEqual(studio.read_record('species','1')['value']['base_hp'],45)
            result=json.loads(post(payload).read())
            self.assertNotEqual(result['revision'],row['revision'])
            with self.assertRaises(HTTPError) as e:post(payload)
            self.assertEqual(e.exception.code,409);e.exception.close()
            self.assertEqual(studio.read_record('species','1')['value']['base_hp'],47)
            self.assertIn(b'FireRed',opener.open(base+'/studio/').read())
        finally:
            server.shutdown();server.server_close();thread.join()

    def test_registry_matches_all_runtime_assets(self):
        with patch.object(studio,'ROOT',self.real_root):
            registry=studio.map_registry()
            expected={p.parent.name for p in (self.real_root/'assets/maps').glob('*/map.bin')}
            self.assertEqual(set(registry),expected)
            for info in registry.values():
                self.assertEqual(len(info['map'].read_bytes()),info['width']*info['height']*2)
                self.assertTrue(info['tiles'].exists())


if __name__=='__main__':unittest.main()
