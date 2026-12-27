import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_layouts
import studio_terrain
import studio_links
import test_studio_new_game as fixtures


class AuthoringTests(unittest.TestCase):
    def setUp(self):
        self.real_root=studio.ROOT
        # Map resizing also checks dependent landing catalogs. Use the maintained
        # isolated game fixture instead of an empty root with only map_info mocked.
        fixtures.NewGameTests.setUp(self)
        self.info=studio.map_info('PalletTown')
    def tearDown(self):
        fixtures.NewGameTests.tearDown(self)

    def test_resize_roundtrip_crop_and_conflict(self):
        before=studio.read_map('PalletTown');w,h=before['width'],before['height']
        blocks=[]
        for y in range(h+3):blocks.extend((before['blocks'][y*w:(y+1)*w]+[0x3001]*4) if y<h else [0x3001]*(w+4))
        rev=studio.save_map('PalletTown',blocks,before['revision'],w+4,h+3,[],0x3001)
        after=studio.read_map('PalletTown')
        self.assertEqual((after['width'],after['height']),(w+4,h+3))
        self.assertEqual(after['blocks'][w+4:(w+4)+w],before['blocks'][w:w*2])
        with self.assertRaises(FileExistsError):studio.save_map('PalletTown',blocks,before['revision'],w+4,h+3)
        with self.assertRaisesRegex(ValueError,'裁掉'):studio.save_map('PalletTown',[0x3001]*4,rev,2,2)
        self.assertEqual(studio.read_map('PalletTown')['revision'],rev)
        self.assertEqual(studio_layouts.entry(self.root,'PalletTown')['border_fill'],0x3001)

    def test_quadrants_use_inner_corner_and_runtime_metatiles(self):
        pond=next(p for p in studio_terrain.catalog(self.info) if p['id']=='pond')
        self.assertEqual([p['id'] for p in studio_terrain.pieces(pond,255)],[299]*4)
        self.assertEqual([p['id'] for p in studio_terrain.pieces(pond,239)],[305,299,299,299])
        doc=studio.read_map('PalletTown');extra=[dict(terrain='pond',mask=239)]
        blocks=doc['blocks'].copy();blocks[0]=0x1000|doc['extra_start']
        studio.save_map('PalletTown',blocks,doc['revision'],extra=extra)
        layer=studio_layouts.entry(self.root,'PalletTown')
        self.assertEqual(layer['metatiles'],studio_terrain.extension(self.info,extra))
        self.assertIn(doc['extra_start'],studio.read_map('PalletTown')['valid'])
        entries,_=studio_terrain.definitions(self.info)
        self.assertEqual(layer['metatiles'][0]['entries'][0],entries[305][0])
        self.assertEqual(layer['metatiles'][0]['entries'][4],entries[305][4])

    def test_south_bank_flips_only_foreground_not_animated_water(self):
        pond=next(p for p in studio_terrain.catalog(self.info) if p['id']=='pond')
        entries,_=studio_terrain.definitions(self.info)
        for mask in range(256):
            pieces=studio_terrain.pieces(pond,mask)
            assembled=studio_terrain.assemble(entries,pieces)
            for q,piece in enumerate(pieces):
                if piece.get('flip_y'):
                    self.assertEqual(assembled[q],entries[piece['base_id']][piece['base_q']])
                    self.assertEqual(assembled[q+4],entries[piece['id']][piece['q']+4]^2048)

    def test_context_resolves_actual_script_text_and_trainer_usage(self):
        with patch.object(studio,'ROOT',self.real_root):
            context=studio_links.context(studio,'PalletTown','objects',1)
            self.assertTrue(any(r['id']=='PalletTown_Text_CanStoreItemsAndMonsInPC' for r in context['records']))
            used=studio_links.trainer_usage(self.real_root)
            self.assertIn('TRAINER_YOUNGSTER_BEN',used)
            trainers=studio.table_root('trainers')[3]
            magma=next(t for t in trainers if t['id']=='MAGMA_GRUNT_M')
            ben=next(t for t in trainers if t['id']=='YOUNGSTER_BEN')
            self.assertTrue(studio_links.trainer_summary(self.real_root,magma,used)['placeholder'])
            self.assertFalse(studio_links.trainer_summary(self.real_root,ben,used)['placeholder'])
            self.assertTrue(studio_links.trainer_summary(self.real_root,ben,used)['referenced'])


if __name__=='__main__':unittest.main()
