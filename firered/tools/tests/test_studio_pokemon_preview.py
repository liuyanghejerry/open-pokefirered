import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_authoring as a
import test_studio_authoring_transactions as transactions

class PokemonPreview(unittest.TestCase):
    def setUp(self):
        transactions.ContentTransactionTests.setUp(self)
        (self.root/'assets/battle_fronts.json').write_bytes((self.real/'assets/battle_fronts.json').read_bytes())
    tearDown=transactions.ContentTransactionTests.tearDown
    def bundle(self,target):
        return dict(version=1,id='preview-art',name='Preview art',palette=['#000000','#112233']+['#ffffff']*14,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='front',name='Front',width=64,height=64,frames=[[1]*4096],resource=dict(kind='battle_front',target=target))])
    def test_cry_projection_resolves_clone_and_species_source(self):
        name='STUDIO_PREVIEW_CRY_MON';source='AUDIO_PREVIEW_SOURCE';target='AUDIO_PREVIEW_COPY'
        mon=a.record_template('pokemon','PIDGEY',name);mon['cry_source']=target
        cry=dict(name='Call',kind='cry',rate=8000,samples=[100,-100]*100)
        ops=[dict(action='create',table='pokemon',id=name,value=mon),dict(action='create',table='audio',id=source,value=cry),dict(action='clone',table='audio',id=target,template=source)]
        before=a.read()['revision'];result=a.projected_pokemon_preview(ops,[name])
        self.assertEqual(result['cries'][target]['samples'],cry['samples']);self.assertEqual(result['pokemon'][0]['cry_source'],target);self.assertEqual(a.read()['revision'],before)
        bad=copy.deepcopy(ops);bad[1]['value']['kind']='sfx'
        with self.assertRaises(ValueError):a.projected_pokemon_preview(bad,[name])

    def test_ability_projection_includes_same_batch_rules_and_standalone_edits(self):
        name='STUDIO_PREVIEW_RULE_MON';ability='STUDIO_PREVIEW_RULES'
        mon=a.record_template('pokemon','PIDGEY',name);mon['species']['abilities']=[ability,ability]
        rules=dict(name='DRAFT RULES',description='Rain on entry.',rules=[dict(kind='entry_weather',weather='rain',turns=5)])
        ops=[dict(action='create',table='pokemon',id=name,value=mon),dict(action='create',table='abilities',id=ability,value=rules)]
        before=a.read()['revision'];result=a.projected_pokemon_preview(ops,[name])
        self.assertEqual(result['abilities'],{ability:rules});self.assertEqual(a.read()['revision'],before)
        standalone=a.projected_pokemon_preview([ops[1]],[])
        self.assertEqual(standalone['abilities'],{ability:rules});self.assertEqual(standalone['pokemon'],[])
        bad=copy.deepcopy(ops);bad[1]['value']['rules'][0]['turns']=99
        with self.assertRaises(ValueError):a.projected_pokemon_preview(bad,[name])

    def test_final_rename_bindings_and_snapshot_isolation(self):
        name='STUDIO_PREVIEW_ART_MON';new=name+'_RENAMED'
        ops=[dict(action='create',table='pokemon',id=name,value=a.record_template('pokemon','PIDGEY',name)),dict(action='create',table='assets',id='preview-art',value=self.bundle(name)),dict(action='rename',table='pokemon',id=name,new_id=new)]
        before=a.read()['revision'];original=copy.deepcopy(ops)
        result=a.projected_pokemon_preview(ops,[new])
        self.assertEqual([p['species']['name'] for p in result['pokemon']],[new])
        self.assertEqual(result['pokemon_assets']['tilesets'][0]['sprites'][0]['resource']['target'],new)
        self.assertEqual(result['pokemon_assets']['authoritative_species'],[new])
        result['pokemon_assets']['tilesets'][0]['sprites'][0]['frames'][0][0]=7
        self.assertEqual(ops,original);self.assertEqual(a.read()['revision'],before)
        self.assertFalse((self.root/'assets/editor/tilesets.json').exists())
    def test_custom_species_can_restore_registered_native_template(self):
        name='STUDIO_PREVIEW_TEMPLATE_MON';bundle=self.bundle(name)
        a.save({'operations':[dict(action='create',table='pokemon',id=name,value=a.record_template('pokemon','PIDGEY',name)),dict(action='create',table='assets',id=bundle['id'],value=bundle)]},a.read()['revision'])
        removed=copy.deepcopy(bundle);removed['sprites'][0].pop('resource')
        result=a.projected_pokemon_preview([dict(action='put',table='assets',id=bundle['id'],value=removed)],[])
        self.assertEqual(result['pokemon'][0]['graphics_source'],'PIDGEY')
        self.assertEqual(result['pokemon_assets'],dict(tilesets=[],authoritative_species=[name]))
        # A missing native template must still prevent removal.
        (self.root/'assets/battle_fronts.json').write_text('{}')
        with self.assertRaisesRegex(ValueError,'没有原生图可恢复'):
            a.projected_pokemon_preview([dict(action='put',table='assets',id=bundle['id'],value=removed)],[])

    def test_removed_binding_keeps_authoritative_target_without_old_pixels(self):
        bundle=self.bundle('PIDGEY')
        a.save({'operations':[dict(action='create',table='assets',id=bundle['id'],value=bundle)]},a.read()['revision'])
        removed=copy.deepcopy(bundle);removed['sprites'][0].pop('resource')
        before=a.read()['revision']
        result=a.projected_pokemon_preview([dict(action='put',table='assets',id=bundle['id'],value=removed)],[])
        self.assertEqual(result['pokemon_assets'],dict(tilesets=[],authoritative_species=['PIDGEY']))
        self.assertEqual(result['pokemon'][0]['species']['name'],'PIDGEY')
        self.assertEqual(a.read()['revision'],before)
        with self.assertRaises(ValueError):a.projected_pokemon_preview([],['MISSING_PREVIEW_MON'])
        bad=copy.deepcopy(bundle);bad['sprites'][0]['resource']['target']='MISSING_PREVIEW_MON'
        with self.assertRaises(ValueError):a.projected_pokemon_preview([dict(action='put',table='assets',id=bundle['id'],value=bad)],[])

if __name__=='__main__':unittest.main()
