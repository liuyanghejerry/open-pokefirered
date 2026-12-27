import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content

class GrowthTests(unittest.TestCase):
    def setUp(self):
        original=studio.ROOT;self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name)
        (self.root/'assets').mkdir();(self.root/'crates').symlink_to(original/'crates')
        for src in (original/'assets').iterdir():
            dst=self.root/'assets'/src.name
            if src.name in (*studio.studio_species.FILES,'move_anims.json','items.json','item_icons.json'):shutil.copy2(src,dst)
            else:dst.symlink_to(src)
        self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
        self.before={n:(self.root/'assets'/n).read_bytes() for n in (*studio.studio_species.FILES,'move_anims.json','items.json','item_icons.json')}
    def tearDown(self):self.patch.stop();self.temp.cleanup()
    def value(self):
        return dict(rate='GROWTH_FAST',learnset=[dict(level=1,move='TACKLE'),dict(level=10,move='THUNDERBOLT')],
                    evolutions=[dict(kind='EVO_LEVEL',param='25',to='RAICHU')],machines=[1,32,33,58],egg_moves=[],tutors=[])
    def test_ai_save_updates_all_progression_sources(self):
        plan=content.preview(dict(operations=[dict(tool='growth.replace',target='PIKACHU',args_json=json.dumps(dict(value=self.value())))]))
        for n,raw in self.before.items():self.assertEqual((self.root/'assets'/n).read_bytes(),raw)
        content.save_batch(plan['drafts'])
        value=studio.read_record('growth','PIKACHU')['value'];self.assertEqual(value,self.value())
        dex=json.loads((self.root/'assets/pokedex.json').read_text())
        self.assertEqual(next(s for s in dex['species'] if s['name']=='PIKACHU')['tmhm'],[2147483649,33554433])
        old=json.loads(self.before['growth.json']);new=json.loads((self.root/'assets/growth.json').read_text())
        for section in old:
            self.assertEqual({k:v for k,v in old[section].items() if k!='PIKACHU'},{k:v for k,v in new[section].items() if k!='PIKACHU'})
    def test_failure_restores_all_three_files(self):
        record=studio.read_record('growth','PIKACHU');write=studio.write_checked
        def fail(path,*args):
            if path.name=='pokedex.json':raise OSError('last write failed')
            return write(path,*args)
        with patch.object(studio,'write_checked',side_effect=fail):
            with self.assertRaises(OSError):studio.save_record('growth','PIKACHU',self.value(),record['revision'])
        for n,raw in self.before.items():self.assertEqual((self.root/'assets'/n).read_bytes(),raw)
    def test_conflict_in_any_source_rejects_save(self):
        record=studio.read_record('growth','PIKACHU')
        path=self.root/'assets/tmhm_learnsets.json';path.write_bytes(path.read_bytes()+b' ')
        with self.assertRaises(FileExistsError):studio.save_record('growth','PIKACHU',self.value(),record['revision'])
    def test_egg_moves_omit_preserves_and_empty_clears(self):
        record=studio.read_record('growth','BULBASAUR');value=copy.deepcopy(record['value']);del value['egg_moves']
        old=(self.root/'assets/egg_moves.json').read_bytes()
        studio.save_record('growth','BULBASAUR',value,record['revision']);self.assertEqual((self.root/'assets/egg_moves.json').read_bytes(),old)
        record=studio.read_record('growth','BULBASAUR');record['value']['egg_moves']=[]
        studio.save_record('growth','BULBASAUR',record['value'],record['revision'])
        saved=json.loads((self.root/'assets/egg_moves.json').read_text());self.assertEqual(saved['BULBASAUR'],[])
        self.assertEqual(saved['CHARMANDER'],json.loads(old)['CHARMANDER'])

    def test_legacy_ai_plan_preserves_eggs_in_preview(self):
        record=studio.read_record('growth','BULBASAUR');value=copy.deepcopy(record['value']);del value['egg_moves']
        proposal=content.preview(dict(operations=[dict(tool='growth.replace',target='BULBASAUR',args_json=json.dumps(dict(value=value)))]))
        self.assertEqual(proposal['drafts'][0]['value']['egg_moves'],record['value']['egg_moves'])
        content.save_batch(proposal['drafts']);self.assertEqual(studio.read_record('growth','BULBASAUR')['value']['egg_moves'],record['value']['egg_moves'])

    def test_egg_move_conflict_invalid_values_and_last_write_rollback(self):
        record=studio.read_record('growth','PIKACHU');value=self.value();value['egg_moves']=['SPLASH']
        for invalid in (['NONE'],['SPLASH','SPLASH'],['MISSING'],[1],None):
            value['egg_moves']=invalid
            with self.assertRaises(ValueError):studio.studio_growth.validate(studio,'PIKACHU',value)
        value['egg_moves']=['SPLASH'];write=studio.write_checked
        def fail(path,*args):
            if path.name=='egg_moves.json':raise OSError('last write failed')
            return write(path,*args)
        with patch.object(studio,'write_checked',side_effect=fail),self.assertRaises(OSError):studio.save_record('growth','PIKACHU',value,record['revision'])
        for name,raw in self.before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)
        path=self.root/'assets/egg_moves.json';path.write_bytes(path.read_bytes()+b' ')
        with self.assertRaises(FileExistsError):studio.save_record('growth','PIKACHU',value,record['revision'])

    def test_new_species_inherits_template_egg_pool(self):
        plan=content.preview(dict(operations=[dict(tool='species.create',target='CUSTOM_EGG',args_json=json.dumps(dict(template='BULBASAUR')))]))
        content.save_batch(plan['drafts'])
        self.assertEqual(studio.read_record('growth','CUSTOM_EGG')['value']['egg_moves'],studio.read_record('growth','BULBASAUR')['value']['egg_moves'])

    def test_tutors_validate_preserve_and_clear(self):
        record=studio.read_record('growth','BULBASAUR');value=copy.deepcopy(record['value']);old=value.pop('tutors')
        proposal=content.preview(dict(operations=[dict(tool='growth.replace',target='BULBASAUR',args_json=json.dumps(dict(value=value)))]))
        self.assertEqual(proposal['drafts'][0]['value']['tutors'],old)
        for invalid in ([0,0],[32],[-1],[True],['0'],None):
            value['tutors']=invalid
            with self.assertRaises(ValueError):studio.studio_growth.validate(studio,'BULBASAUR',value)
        value['tutors']=[0,15];studio.save_record('growth','BULBASAUR',value,record['revision'])
        record=studio.read_record('growth','BULBASAUR');self.assertEqual(record['value']['tutors'],[0,15]);record['value']['tutors']=[]
        studio.save_record('growth','BULBASAUR',record['value'],record['revision']);self.assertEqual(studio.read_record('growth','BULBASAUR')['value']['tutors'],[])

    def test_tutor_last_write_rollback_and_new_species_template(self):
        record=studio.read_record('growth','BULBASAUR');value=copy.deepcopy(record['value']);value.update(tutors=[0,15],egg_moves=['SPLASH'])
        write=studio.write_checked
        def fail(path,*args):
            if path.name=='tutor_learnsets.json':raise OSError('last write failed')
            return write(path,*args)
        with patch.object(studio,'write_checked',side_effect=fail),self.assertRaises(OSError):studio.save_record('growth','BULBASAUR',value,record['revision'])
        for name,raw in self.before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)
        plan=content.preview(dict(operations=[dict(tool='species.create',target='CUSTOM_TUTOR',args_json=json.dumps(dict(template='VENUSAUR')))]));content.save_batch(plan['drafts'])
        self.assertEqual(studio.read_record('growth','CUSTOM_TUTOR')['value']['tutors'],studio.read_record('growth','VENUSAUR')['value']['tutors'])
        self.assertIn(15,studio.read_record('growth','CUSTOM_TUTOR')['value']['tutors'])

    def new_family(self):
        from test_studio_audio_import import op
        v=self.value();v['learnset']=[dict(level=1,move='CUSTOM_GROWTH_MOVE')];v['egg_moves']=['CUSTOM_GROWTH_MOVE']
        v['evolutions']=[dict(kind='EVO_LEVEL',param='25',to='CUSTOM_GROWN')]
        return content.preview(dict(operations=[
            op('species.create','CUSTOM_SEED',template='PIKACHU'),
            op('species.create','CUSTOM_GROWN',template='RAICHU'),
            op('move.create','CUSTOM_GROWTH_MOVE',template='TACKLE'),
            op('growth.replace','CUSTOM_SEED',value=v)])),v
    def test_new_family_move_and_growth_share_atomic_proposal(self):
        plan,value=self.new_family()
        for n,raw in self.before.items():self.assertEqual((self.root/'assets'/n).read_bytes(),raw)
        content.save_batch(list(reversed(plan['drafts'])))
        self.assertEqual(studio.read_record('growth','CUSTOM_SEED')['value'],value)
        self.assertEqual(studio.read_record('species','CUSTOM_SEED')['value']['tmhm'],[2147483649,33554433])
    def test_new_growth_failure_rolls_back_species_and_move(self):
        plan,_=self.new_family();save=studio.studio_growth.save
        def fail(*args):
            save(*args)
            raise OSError('after growth save')
        with patch.object(studio.studio_growth,'save',side_effect=fail):
            with self.assertRaises(OSError):content.save_batch(plan['drafts'])
        for n,raw in self.before.items():self.assertEqual((self.root/'assets'/n).read_bytes(),raw)
    def test_new_growth_uses_unsaved_species_and_move_context(self):
        from test_studio_audio_import import op
        plan,value=self.new_family()
        context={'drafts':[d for d in plan['drafts'] if d['table']!='growth']}
        result=content.preview(dict(operations=[op('growth.replace','CUSTOM_SEED',value=value)]),context)
        self.assertEqual(result['drafts'][0]['value'],value)
        with self.assertRaises(ValueError):content.preview(dict(operations=[op('growth.replace','MISSING_SPECIES',value=value)]))
    def test_invalid_references_ranges_and_duplicate_lists(self):
        cases=[]
        for field,value in [('rate','BAD'),('machines',[1,1]),('machines',[59]),('learnset',[dict(level=0,move='TACKLE')]),('learnset',[dict(level=10,move='MISSING')]),('evolutions',[dict(kind='EVO_LEVEL',param='101',to='RAICHU')]),('evolutions',[dict(kind='EVO_ITEM',param='ITEM_MISSING',to='RAICHU')]),('evolutions',[dict(kind='EVO_LEVEL',param='20',to='PIKACHU')])]:
            v=self.value();v[field]=value;cases.append(v)
        for v in cases:
            with self.subTest(value=v):
                with self.assertRaises(ValueError):studio.studio_growth.validate(studio,'PIKACHU',v)


    def test_evolution_item_created_in_same_batch_and_atomic_rollback(self):
        value=self.value();value['evolutions']=[dict(kind='EVO_ITEM',param='ITEM_CUSTOM_EVOSTONE',to='RAICHU')]
        op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
        plan=dict(operations=[op('item.create','CUSTOM_EVOSTONE',template='THUNDER_STONE'),op('growth.replace','PIKACHU',value=value)])
        preview=content.preview(plan)
        for n,raw in self.before.items():self.assertEqual((self.root/'assets'/n).read_bytes(),raw)
        write=studio.write_checked
        def fail(path,*args):
            if path.name=='growth.json':raise OSError('growth write failed')
            return write(path,*args)
        with patch.object(studio,'write_checked',side_effect=fail),self.assertRaises(OSError):content.save_batch(preview['drafts'])
        for n,raw in self.before.items():self.assertEqual((self.root/'assets'/n).read_bytes(),raw)
        content.save_batch(list(reversed(preview['drafts'])))
        self.assertEqual(studio.read_record('growth','PIKACHU')['value']['evolutions'],value['evolutions'])
        self.assertEqual(studio.read_record('items','CUSTOM_EVOSTONE')['value']['behavior'],'THUNDER_STONE')

    def test_unsaved_item_context_and_unknown_item_rejection(self):
        op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
        draft=content.preview(dict(operations=[op('item.create','CUSTOM_EVOSTONE',template='THUNDER_STONE')]))['drafts']
        value=self.value();value['evolutions']=[dict(kind='EVO_TRADE_ITEM',param='ITEM_CUSTOM_EVOSTONE',to='RAICHU')]
        plan=dict(operations=[op('growth.replace','PIKACHU',value=value)])
        with self.assertRaisesRegex(ValueError,'未知进化道具'):content.preview(plan)
        preview=content.preview(plan,dict(drafts=draft))
        self.assertEqual(preview['drafts'][0]['value']['evolutions'],value['evolutions'])

if __name__=='__main__':unittest.main()
