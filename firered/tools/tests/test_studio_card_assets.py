"""Sticker authoring uses the same final-state transaction as scene previews."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest

import studio_assets
import studio_authoring as authoring
import test_studio_npc_preview as npc_tests


class CardAssets(unittest.TestCase):
    def setUp(self):
        from pathlib import Path
        npc_tests.NpcPreview.setUp(self)
    tearDown = npc_tests.NpcPreview.tearDown

    def bundle(self):
        return dict(version=1, id='card-art', name='Card stickers',
                    palette=['#000000', '#FF00FF'] + ['#FFFFFF'] * 14,
                    tiles=[], metatiles=[], prefabs=[], sprites=[dict(
                        id='sticker', name='Sticker', width=16, height=16,
                        frames=[[1] * 256],
                        resource=dict(kind='trainer_card_sticker', target='HOF_1'))])

    def test_sparse_palette_and_binding_tools_preserve_art_and_project(self):
        import studio_content_tools as tools
        from studio_pixel_patch import palette,bind_resource
        import json
        bundle=self.bundle();before=copy.deepcopy(bundle)
        changed=palette(bundle,{'colors':[[1,'#112233']]})
        self.assertEqual(changed['sprites'],bundle['sprites']);self.assertEqual(bundle,before)
        cleared=bind_resource(changed,{'item':'sticker','resource':None})
        self.assertNotIn('resource',cleared['sprites'][0]);self.assertEqual(cleared['palette'],changed['palette'])
        for args in ({'colors':[[True,'#112233']]},{'colors':[[1,'bad']]},{'colors':[[1,'#112233'],[1,'#445566']]},{'colors':[]}):
            with self.assertRaises(ValueError):palette(bundle,args)
        with self.assertRaises(ValueError):bind_resource(bundle,{'item':'sticker','resource':{'kind':'trainer_card_tiles','target':'BLUE_0'}})
        context=authoring.read();context['value']['operations']=[dict(action='create',table='assets',id=bundle['id'],value=bundle)]
        snapshot=copy.deepcopy(context)
        plan={'operations':[dict(tool='assets.palette',target=bundle['id'],args_json=json.dumps({'colors':[[1,'#112233']]})),dict(tool='assets.bind',target=bundle['id'],args_json=json.dumps({'item':'sticker','resource':None}))]}
        result=tools.preview(plan,context)['drafts'][0]
        self.assertEqual(result['value']['operations'][0],context['value']['operations'][0])
        self.assertEqual(result['value']['operations'][-1]['value'],cleared);self.assertEqual(context,snapshot)
        local=dict(table='assets',id=bundle['id'],value=bundle,revision='new')
        out=tools.preview(plan,local)['drafts'][0];self.assertEqual(out['value'],cleared)

    def test_card_tile_sheets_are_lossless_and_projected(self):
        templates=studio_assets.trainer_card_tile_templates(self.root)
        self.assertEqual(set(templates),set(studio_assets.CARD_TILE_TARGETS))
        raw=(self.root/'assets/trainer_card/tiles.bin').read_bytes()
        palettes=(self.root/'assets/trainer_card/cards_pal.bin').read_bytes()
        for target,t in templates.items():
            b=self.bundle();b['palette']=t['palette'];b['sprites']=[copy.deepcopy(t['sprite'])]
            self.assertNotIn('resource',b['sprites'][0])
            b['sprites'][0]['resource']=dict(kind='trainer_card_tiles',target=target)
            studio_assets.validate(b)
            pixels=b['sprites'][0]['frames'][0];packed=bytearray()
            for tile in range(192):
                for y in range(8):
                    for x in range(0,8,2):
                        i=(tile//16*8+y)*128+tile%16*8+x
                        packed.append(pixels[i]<<4|pixels[i+1])
            self.assertEqual(bytes(packed),raw)
            variant,bank=target.rsplit('_',1);offset=(240 if variant=='FEMALE' else ('BLUE','GREEN','BRONZE','SILVER','GOLD').index(variant)*48+int(bank)*16)*3
            self.assertEqual(bytes.fromhex(''.join(c[1:] for c in b['palette'])),palettes[offset:offset+48])
        ops=[dict(action='create',table='assets',id=b['id'],value=b)]
        self.assertEqual(authoring.projected_npc_preview(ops)['card_assets']['tilesets'][0]['sprites'],b['sprites'])
        for target in ('FEMALE_0','BLUE_3','BLUE','HOF_1'):
            b['sprites'][0]['resource']['target']=target
            with self.assertRaises(ValueError):studio_assets.validate(b)

    def test_contract_all_slots_and_invalid_bindings(self):
        targets=authoring.schema(preview=False)['trainer_card_sticker_targets']
        self.assertEqual(len(set(targets)),12)
        for target in targets:
            bundle=self.bundle()
            bundle['sprites'][0]['resource']['target']=target
            studio_assets.validate(bundle)
        for target in ('HOF_0','HOF_5','EGG','LINK_WIN_12','PIKACHU'):
            bundle=self.bundle()
            bundle['sprites'][0]['resource']['target']=target
            with self.assertRaises(ValueError):studio_assets.validate(bundle)

    def test_native_templates_preserve_palette_pixels_and_are_unbound(self):
        templates=studio_assets.trainer_card_sticker_templates(self.root)
        self.assertEqual(len(templates),12)
        original=(self.root/'assets/trainer_card/stickers.bin').read_bytes()
        for category,kind in enumerate(('HOF','EGG','LINK_WIN')):
            for tier in range(1,5):
                template=templates[f'{kind}_{tier}']
                self.assertNotIn('resource',template['sprite'])
                bundle=self.bundle();bundle['palette']=template['palette'];bundle['sprites']=[template['sprite']]
                studio_assets.validate(bundle)
                pixels=template['sprite']['frames'][0]
                packed=bytearray()
                for tile in range(4):
                    for y in range(8):
                        for x in range(0,8,2):
                            index=(tile//2*8+y)*16+tile%2*8+x
                            packed.append((pixels[index]<<4)|pixels[index+1])
                self.assertEqual(bytes(packed),original[category*128:(category+1)*128])
                self.assertEqual(bytes.fromhex(''.join(c[1:] for c in template['palette'])),(self.root/f'assets/trainer_card/stickers{tier}_pal.bin').read_bytes())
        for width,height,frames in ((32,16,1),(16,32,1),(16,16,2)):
            bundle=self.bundle()
            bundle['sprites'][0].update(width=width,height=height,frames=[[1]*(width*height)]*frames)
            with self.assertRaises(ValueError):studio_assets.validate(bundle)

    def test_preview_save_rebind_and_remove(self):
        bundle=self.bundle()
        operations=[dict(action='create',table='assets',id=bundle['id'],value=bundle)]
        revision=authoring.read()['revision']
        preview=authoring.projected_npc_preview(operations)
        self.assertEqual(preview['npc_assets']['tilesets'],[])
        self.assertEqual(preview['card_assets']['tilesets'][0]['sprites'],bundle['sprites'])
        preview['card_assets']['tilesets'][0]['sprites'][0]['frames'][0][0]=0
        self.assertEqual(bundle['sprites'][0]['frames'][0][0],1)
        self.assertEqual(authoring.read()['revision'],revision)
        authoring.save(dict(operations=operations),revision)
        self.assertIn(('trainer_card_sticker','HOF_1'),studio_assets.registered_resources(self.root))
        changed=copy.deepcopy(bundle)
        changed['sprites'][0]['resource']['target']='EGG_4'
        operations=[dict(action='put',table='assets',id=bundle['id'],value=changed)]
        projected=authoring.projected_npc_preview(operations)['card_assets']
        self.assertEqual(projected['tilesets'][0]['sprites'][0]['resource']['target'],'EGG_4')
        changed['sprites'][0].pop('resource')
        self.assertEqual(authoring.projected_npc_preview(operations)['card_assets'],dict(tilesets=[]))
        authoring.save(dict(operations=operations),authoring.read()['revision'])
        self.assertNotIn(('trainer_card_sticker','HOF_1'),studio_assets.registered_resources(self.root))


if __name__=='__main__':unittest.main()
