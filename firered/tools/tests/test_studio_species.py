import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
import studio_species_records as species_records

class SpeciesTests(unittest.TestCase):
    def setUp(self):
        original=studio.ROOT;self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name)
        (self.root/'assets').mkdir();(self.root/'crates').symlink_to(original/'crates')
        for src in (original/'assets').iterdir():
            dst=self.root/'assets'/src.name
            if src.name=='editor':shutil.copytree(src,dst)
            elif src.name in (*species_records.FILES,'trainers.json','move_anims.json','encounters.json'):shutil.copy2(src,dst)
            else:dst.symlink_to(src)
        self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
        self.before={n:(self.root/'assets'/n).read_bytes() for n in (*species_records.FILES,'trainers.json','move_anims.json')}
    def tearDown(self):self.patch.stop();self.temp.cleanup()
    def plan(self):
        return content.preview(dict(operations=[dict(tool='species.create',target='CUSTOM_MOUSE',args_json=json.dumps(dict(template='PIKACHU',changes=dict(base_hp=70))))]))
    def test_new_species_and_map_can_share_encounter_proposal(self):
        def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
        table=dict(rate=20,mons=[dict(species='CUSTOM_WILD_MOUSE',min_level=3,max_level=6) for _ in range(12)])
        plan=content.preview(dict(operations=[op('species.create','CUSTOM_WILD_MOUSE',template='PIKACHU'),
            op('map.create','Custom_Encounter_Map',template='PalletTown',width=12,height=10,fill=0x3001),
            op('encounters.replace','Custom_Encounter_Map',value=table)]))
        self.assertNotIn('Custom_Encounter_Map',studio.map_registry())
        content.save_batch(plan['drafts'])
        self.assertEqual(studio.read_record('encounters','Custom_Encounter_Map')['value'],table)
        self.assertEqual(studio.read_record('species','CUSTOM_WILD_MOUSE')['value']['template_species'],'PIKACHU')
    def test_linked_creation_preserves_ids_and_resources(self):
        plan=self.plan()
        for n,raw in self.before.items():self.assertEqual((self.root/'assets'/n).read_bytes(),raw)
        content.save_batch(plan['drafts'])
        dex=json.loads((self.root/'assets/pokedex.json').read_text())
        old=json.loads(self.before['pokedex.json'])
        self.assertEqual(dex['species'][:-1],old['species'])
        self.assertEqual(dex['moves'],old['moves'])
        self.assertEqual(dex['species'][-1]['base_hp'],70)
        self.assertEqual(dex['species'][-1]['display'],'PIKACHU')
        record=studio.read_record('species','CUSTOM_MOUSE')
        self.assertEqual(next(r['id'] for r in studio.records('species') if r['label']=='CUSTOM_MOUSE'),'CUSTOM_MOUSE')
        self.assertEqual(record['related']['id'],'CUSTOM_MOUSE')
        self.assertEqual(len(record['resources']['cards']),4)
        self.assertEqual(record['resources']['sounds'][0]['source'],'assets/cries/PIKACHU.wav')
        growth=json.loads((self.root/'assets/growth.json').read_text())
        self.assertEqual(growth['learnsets']['CUSTOM_MOUSE'],growth['learnsets']['PIKACHU'])
        icons=(self.root/'assets/pokemon_icons.bin').read_bytes()
        self.assertEqual(icons[:-8192],self.before['pokemon_icons.bin'])
        index=next(i for i,v in enumerate(old['species']) if v['name']=='PIKACHU')
        self.assertEqual(icons[-8192:],icons[index*8192:(index+1)*8192])
        with self.assertRaises(FileExistsError):self.plan()
    def test_late_failure_rolls_back_all_resources(self):
        plan=self.plan();write=studio.write_checked
        def fail(path,*args):
            if path.name=='pokemon_icons.bin':raise OSError('icon failure')
            return write(path,*args)
        with patch.object(studio,'write_checked',side_effect=fail):
            with self.assertRaises(OSError):content.save_batch(plan['drafts'])
        for n,raw in self.before.items():self.assertEqual((self.root/'assets'/n).read_bytes(),raw)
    def test_pixel_art_binding_preview_and_deletion_guard(self):
        import base64,io
        from PIL import Image
        import studio_assets,studio_species_art,studio_ow
        bundle=dict(version=1,id='species_art',name='Species art',palette=['#000000','#12abcd']+['#000000']*14,tiles=[],metatiles=[],prefabs=[],sprites=[
            dict(id='front',name='Front',width=64,height=64,frames=[[0]+[1]*4095],fps=6),
            dict(id='icon',name='Icon',width=32,height=32,frames=[[1]*1024,[0]*1024],fps=6)])
        studio_assets.save(self.root,bundle,'new')
        key=studio_ow.name('species_art','front')
        value=studio.studio_species.create(studio,'CUSTOM_ART','PIKACHU',dict(front_sprite=key,back_sprite=key,icon_sprite=studio_ow.name('species_art','icon')))
        studio.save_record('species','CUSTOM_ART',value,'new')
        cards=studio.read_record('species','CUSTOM_ART')['resources']['cards']
        front=next(c for c in cards if c['label']=='正面')
        image=Image.open(io.BytesIO(base64.b64decode(front['image'].split(',')[1])))
        self.assertEqual(image.size,(64,64))
        self.assertEqual(image.getpixel((0,0)),(0,0,0,0))
        self.assertEqual(image.getpixel((1,0)),(18,171,205,255))
        removed=dict(bundle,sprites=[])
        with self.assertRaises(ValueError):studio_assets.save(self.root,removed,studio_assets.read(self.root,'species_art')['revision'])
        with self.assertRaises(ValueError):studio.studio_species.create(studio,'CUSTOM_WRONG','PIKACHU',dict(front_sprite=studio_ow.name('species_art','icon')))
    def art_plan(self):
        import studio_ow
        def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
        bundle=dict(version=1,id='new_art',name='New art',palette=['#000000','#12abcd']+['#000000']*14,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='front',name='Front',width=64,height=64,frames=[[1]*4096],fps=6)])
        return content.preview(dict(operations=[
            op('assets.replace','new_art',value=bundle),
            op('species.create','CUSTOM_ART',template='PIKACHU',changes=dict(front_sprite=studio_ow.name('new_art','front'))),
            op('trainer.create','Custom_Art_Trainer',template='0',party=[dict(species='CUSTOM_ART',level=20,iv=0,moves=[])])]))
    def test_new_art_species_trainer_save_in_dependency_order(self):
        import studio_assets
        before=studio_assets.path(self.root).read_bytes()
        plan=self.art_plan()
        self.assertTrue(next(d for d in plan['drafts'] if d['table']=='species')['image'].startswith('data:image/png;base64,'))
        self.assertEqual(studio_assets.path(self.root).read_bytes(),before)
        content.save_batch(list(reversed(plan['drafts'])))
        self.assertEqual(studio.read_record('trainers','Custom_Art_Trainer')['value']['party'][0]['species'],'CUSTOM_ART')
        self.assertTrue(studio.read_record('species','CUSTOM_ART')['value']['front_sprite'])
    def test_later_asset_change_cannot_invalidate_species_preview(self):
        import copy
        plan=self.art_plan()
        bundle=next(d['value'] for d in plan['drafts'] if d['table']=='assets')
        species=next(d['value'] for d in plan['drafts'] if d['table']=='species')
        removed=copy.deepcopy(bundle);removed['sprites']=[]
        def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
        with self.assertRaises(ValueError):
            content.preview(dict(operations=[
                op('assets.replace','new_art',value=bundle),
                op('species.create','CUSTOM_ART',template='PIKACHU',changes=dict(front_sprite=species['front_sprite'])),
                op('assets.replace','new_art',value=removed)]))
    def test_art_and_species_roll_back_on_late_failure(self):
        import studio_assets
        before=studio_assets.path(self.root).read_bytes();plan=self.art_plan();save=studio.save_record
        def fail(table,*args,**kwargs):
            if table=='trainers':raise OSError('late failure')
            return save(table,*args,**kwargs)
        with patch.object(studio,'save_record',side_effect=fail):
            with self.assertRaises(OSError):content.save_batch(list(reversed(plan['drafts'])))
        self.assertEqual(studio_assets.path(self.root).read_bytes(),before)
        for name,raw in self.before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)
    def linked_plan(self,tool='trainer.create'):
        def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
        party=[dict(species='CUSTOM_MOUSE',level=20,iv=0,moves=['CUSTOM_STRIKE'])]
        return content.preview(dict(operations=[
            op('species.create','CUSTOM_MOUSE',template='PIKACHU'),
            op('move.create','CUSTOM_STRIKE',template='TACKLE'),
            op(tool,'Custom_Mouse_Trainer' if tool=='trainer.create' else '0',
               **(dict(template='0',party=party) if tool=='trainer.create' else dict(party=party)))]))
    def test_new_species_move_and_trainer_share_one_proposal(self):
        for tool in ('trainer.create','trainer.party'):
            with self.subTest(tool=tool):
                proposal=self.linked_plan(tool)
                content.save_batch(list(reversed(proposal['drafts'])))
                trainer=studio.read_record('trainers','Custom_Mouse_Trainer' if tool=='trainer.create' else '0')['value']
                self.assertEqual(trainer['party'][0]['species'],'CUSTOM_MOUSE')
                self.assertEqual(trainer['party'][0]['moves'],['CUSTOM_STRIKE'])
                self.assertIsNotNone(studio.read_record('species','CUSTOM_MOUSE')['value'])
                for name,raw in self.before.items():(self.root/'assets'/name).write_bytes(raw)
    def test_late_trainer_failure_rolls_back_species_and_move_assets(self):
        proposal=self.linked_plan();save=studio.save_record
        def fail(table,*args,**kwargs):
            if table=='trainers':raise OSError('trainer write failed')
            return save(table,*args,**kwargs)
        with patch.object(studio,'save_record',side_effect=fail):
            with self.assertRaises(OSError):content.save_batch(proposal['drafts'])
        for name,raw in self.before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)
    def test_custom_cry_import_native_binding_and_new_species_are_atomic(self):
        from test_studio_audio_import import args,op
        import studio_audio_import as audio
        before=audio.path(self.root).read_bytes()
        plan=content.preview(dict(operations=[
            op('audio.import','SE_STUDIO_MOUSE_CRY',**args('sfx')),
            op('record.patch','species:PIKACHU',path=['cry'],value='SE_STUDIO_MOUSE_CRY'),
            op('species.create','CUSTOM_CRY_MOUSE',template='PIKACHU',changes={'cry':'SE_STUDIO_MOUSE_CRY'})]))
        self.assertEqual(audio.path(self.root).read_bytes(),before)
        save=studio.save_record
        def fail(table,key,*values,**kwargs):
            if key=='CUSTOM_CRY_MOUSE':raise OSError('late cry failure')
            return save(table,key,*values,**kwargs)
        with patch.object(studio,'save_record',side_effect=fail):
            with self.assertRaises(OSError):content.save_batch(plan['drafts'])
        self.assertEqual(audio.path(self.root).read_bytes(),before)
        self.assertFalse(audio.wav_path(self.root,'SE_STUDIO_MOUSE_CRY').exists())
        for name,raw in self.before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)
        content.save_batch(plan['drafts'])
        for name in ('PIKACHU','CUSTOM_CRY_MOUSE'):
            record=studio.read_record('species',name)
            self.assertEqual(record['value']['cry'],'SE_STUDIO_MOUSE_CRY')
            self.assertIn('SE_STUDIO_MOUSE_CRY',json.dumps(record['resources']['sounds']))
    def test_native_cry_rejects_unknown_and_background_music_in_preview(self):
        from test_studio_audio_import import args,op
        for name in ('MISSING','MUS_STUDIO_NOT_A_CRY'):
            operations=[op('record.patch','species:PIKACHU',path=['cry'],value=name)]
            if name.startswith('MUS_'):operations.insert(0,op('audio.import',name,**args()))
            with self.assertRaises(ValueError):content.preview(dict(operations=operations))
    def test_unknown_species_stays_invalid_outside_proposal(self):
        with self.assertRaises(ValueError):
            studio.validate_trainer_party([dict(species='CUSTOM_MOUSE',level=20,iv=0,moves=[])])
    def test_invalid_template_and_stats(self):
        for template,changes in [('NONE',{}),('MISSING',{}),('PIKACHU',dict(base_hp=0)),('PIKACHU',dict(base_atk=256)),('PIKACHU',dict(display='')),('PIKACHU',dict(display='ABCDEFGHIJK')),('PIKACHU',dict(cry='MISSING'))]:
            with self.assertRaises(ValueError):studio.studio_species.create(studio,'CUSTOM_MOUSE',template,changes)

if __name__=='__main__':unittest.main()
