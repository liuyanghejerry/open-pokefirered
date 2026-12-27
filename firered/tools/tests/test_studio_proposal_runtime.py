import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import tempfile
import unittest
import json
import hashlib
from pathlib import Path
from unittest.mock import patch

from check_studio_proposal_runtime import asset_hashes, extract_plan, worker, isolated_project_context
from studio_runtime_scenario import validate


class ProposalRuntimeTests(unittest.TestCase):
    def test_enemy_level_is_a_bounded_read_only_expectation(self):
        value={'version':1,'start':{'map':'PalletTown','x':8,'y':8},'steps':[{'kind':'assert','expect':{'battle_enemy':{'species':'MAROWAK','moves':['RAGE'],'level':35}}}]}
        validate(value)
        for invalid in [0,101,True,'35']:
            value['steps'][0]['expect']['battle_enemy']['level']=invalid
            with self.assertRaises(ValueError):validate(value)

    def test_generated_save_requires_success_and_exact_digest(self):
        from check_studio_proposal_runtime import load_generated_save
        with tempfile.TemporaryDirectory() as directory:
            p=Path(directory);raw=b'{"fixture":true}'
            (p/'scenario-save.json').write_bytes(raw)
            report=dict(status='passed',source_assets_unchanged=True,scenario_save_sha256=hashlib.sha256(raw).hexdigest())
            (p/'report.json').write_text(json.dumps(report));self.assertEqual(load_generated_save(p),raw)
            for changes in [dict(status='failed'),dict(source_assets_unchanged=False),dict(scenario_save_sha256='bad')]:
                (p/'report.json').write_text(json.dumps(dict(report,**changes)))
                with self.assertRaises(ValueError):load_generated_save(p)
            (p/'report.json').write_text(json.dumps(report));(p/'scenario-save.json').write_bytes(b'{}')
            with self.assertRaises(ValueError):load_generated_save(p)

    def test_region_expectations_are_read_only_and_typed(self):
        base=dict(version=1,start=dict(map='PalletTown',x=8,y=9),steps=[dict(kind='assert',expect=dict(world_region='spring',map_section='SPRING_GARDEN',menu_region='spring',fly_unlocked={'SPRING_GARDEN':False}))])
        self.assertEqual(validate(base),base)
        for bad in [1,{},[],None]:
            with self.assertRaises(ValueError):validate(dict(base,steps=[dict(kind='assert',expect=dict(fly_unlocked=bad))]))
        with self.assertRaises(ValueError):validate(dict(base,steps=[dict(kind='assert',expect=dict(fly_unlocked={'SPRING_GARDEN':1}))]))
        with self.assertRaises(ValueError):validate(dict(base,steps=[dict(kind='unlock_fly',id='SPRING_GARDEN')]))

    def test_badges_are_bounded_initial_fixture_not_script_mutations(self):
        from studio_runtime_scenario import validate
        base=dict(version=1,start=dict(map='PalletTown',x=8,y=9,badges=[3]),steps=[dict(kind='assert',expect=dict(flags={'FLAG_BADGE03_GET':True}))])
        validate(base)
        for badges in ([0],[9],[True],[3,3],['3'],{'3':True}):
            with self.subTest(badges=badges):
                with self.assertRaises(ValueError):validate(dict(base,start=dict(base['start'],badges=badges)))
        with self.assertRaises(ValueError):validate(dict(base,steps=[dict(kind='badges',badges=[3])]))
        with self.assertRaises(ValueError):validate(dict(base,start=dict(base['start'],flags=['FLAG_STUDIO_SPRING_DONE'])))

    def test_pc_fixture_and_assertions_are_bounded_and_initial_only(self):
        base=dict(version=1,start=dict(map='PalletTown',x=8,y=9,pc_fill=dict(species='PIDGEY',level=5,moves=['TACKLE'],count=420)),steps=[dict(kind='assert',expect=dict(pc_count=420,pc_eggs=0))])
        self.assertEqual(validate(base),base)
        for count in (-1,421,True,1.5):
            bad=dict(base,start=dict(base['start'],pc_fill=dict(base['start']['pc_fill'],count=count)))
            with self.assertRaises(ValueError):validate(bad)
            with self.assertRaises(ValueError):validate(dict(base,steps=[dict(kind='assert',expect=dict(pc_count=count))]))
        with self.assertRaises(ValueError):validate(dict(base,steps=[dict(kind='pc_fill',count=0)]))

    def test_isolated_revision_translation_requires_identical_context_and_assets(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory);(root/'assets').mkdir();asset=root/'assets/content.json';asset.write_text('{}')
            context=root/'context.json';original={'table':'project','id':'content','revision':'source-path','value':{'operations':[]}}
            context.write_text(json.dumps(original));raw=context.read_bytes()
            (root/'verified-context.json').write_text(json.dumps(dict(context_sha256=hashlib.sha256(raw).hexdigest(),assets=asset_hashes(root))))
            translated=isolated_project_context(context,root,'copied-path')
            self.assertEqual(translated,dict(original,revision='copied-path'))
            self.assertEqual(context.read_bytes(),raw)
            asset.write_text('{"changed":true}')
            with self.assertRaises(ValueError):isolated_project_context(context,root,'copied-path')
            asset.write_text('{}');context.write_text(json.dumps(dict(original,value={'operations':[{}]})))
            with self.assertRaises(ValueError):isolated_project_context(context,root,'copied-path')

    def test_bag_fixture_is_bounded_and_only_available_at_start(self):
        value={'version':1,'start':{'map':'PalletTown','x':8,'y':9,'bag':{'BIG_MUSHROOM':1}},'steps':[{'kind':'assert','expect':{'items':{'BIG_MUSHROOM':1}}}]}
        self.assertEqual(validate(value),value)
        for bag in ([],{'BIG_MUSHROOM':True},{'BIG_MUSHROOM':0},{'BIG_MUSHROOM':1000},{'':1}):
            with self.assertRaises(ValueError):validate(dict(value,start=dict(value['start'],bag=bag)))
        with self.assertRaises(ValueError):validate(dict(value,steps=[{'kind':'bag','items':{'BIG_MUSHROOM':1}}]))

    def test_egg_assertions_cannot_seed_or_mutate_party(self):
        for eggs in ([True],[False,True]):
            value={'version':1,'start':{'map':'PalletTown','x':8,'y':9},'steps':[{'kind':'assert','expect':{'party_eggs':eggs}}]}
            self.assertEqual(validate(value),value)
        for eggs in ([],[1],True,[None],[True]*7):
            with self.assertRaises(ValueError):validate({'version':1,'start':{'map':'PalletTown','x':8,'y':9},'steps':[{'kind':'assert','expect':{'party_eggs':eggs}}]})

    def test_full_hp_assertions_are_read_only_boolean_lists(self):
        for hp in ([True],[False,True]):
            value={'version':1,'start':{'map':'PalletTown','x':8,'y':9},'steps':[{'kind':'assert','expect':{'party_hp_full':hp}}]}
            self.assertEqual(validate(value),value)
        for hp in ([],[1],True,[None],[True]*7):
            with self.assertRaises(ValueError):validate({'version':1,'start':{'map':'PalletTown','x':8,'y':9},'steps':[{'kind':'assert','expect':{'party_hp_full':hp}}]})

    def test_scenario_rejects_mutation_and_vacuous_acceptance(self):
        scenario = {'version': 1, 'start': {'map': 'PalletTown', 'x': 8, 'y': 9},
                    'steps': [{'kind': 'assert', 'expect': {'map': 'PalletTown'}}]}
        self.assertEqual(validate(scenario), scenario)
        for step in ({'kind': 'setflag', 'flag': 'DONE'}, {'kind': 'assert', 'expect': {}},
                     {'kind': 'assert', 'expect': {'flags': {}}},
                     {'kind': 'assert', 'expect': {'defeated': []}},
                     {'kind':'tap','button':'DebugHeal'},
                     {'kind':'tap','button':'A','heal':20},
                     {'kind':'assert','expect':{'party_hp':[True]}},
                     {'kind':'assert','expect':{'party_hp':[]}},
                     {'kind':'assert','expect':{'party_moves':[]}},
                     {'kind':'assert','expect':{'party_moves':[[['GUST',True]]]}},
                     {'kind':'assert','expect':{'battle_message':''}},
                     {'kind': 'assert', 'expect': {'battle_enemy': {'species':'PIDGEY','moves':[]}}},
                     {'kind': 'assert', 'expect': {'battle_enemy': {'species':'PIDGEY','moves':['GUST'],'hp':0}}},
                     {'kind': 'wait', 'frames': True}, {'kind': 'screenshot', 'path': '/tmp/escape'},
                     {'kind': 'press_until', 'button': 'A', 'limit': 20, 'expect': {'idle': True},
                      'forbid_battle': True, 'must_see_trainer': 'TRAINER'}):
            with self.assertRaises(ValueError):
                validate(dict(scenario, steps=[step]))
        with self.assertRaises(ValueError):
            validate(dict(scenario, steps=[{'kind': 'wait', 'frames': 60000}]*4 + scenario['steps']))

    def test_menu_inputs_and_item_observations_are_data_only(self):
        scenario={'version':1,'start':{'map':'PalletTown','x':8,'y':9},'steps':[
            {'kind':'tap','button':'Start'},
            {'kind':'assert','expect':{'menu':'Root'}},
            {'kind':'tap','button':'Down'},
            {'kind':'assert','expect':{'party_hp':[18],'menu_message':'restored','menu_item':'STUDIO_TONIC'}}]}
        self.assertEqual(validate(scenario),scenario)
        for bad in ('',None,123):
            with self.subTest(bad=bad),self.assertRaises(ValueError):
                validate(dict(scenario,steps=[{'kind':'assert','expect':{'menu_item':bad}}]))

    def test_party_ability_observations_are_read_only_and_typed(self):
        base={'version':1,'start':{'map':'PalletTown','x':8,'y':9}}
        for value in (['BLAZE'],[None,'STUDIO_CUSTOM','NONE']):
            scenario=dict(base,steps=[dict(kind='assert',expect=dict(party_abilities=value))]);self.assertEqual(validate(scenario),scenario)
        for value in ([],['']*2,[True],{},['BLAZE']*7):
            with self.subTest(value=value),self.assertRaises(ValueError):validate(dict(base,steps=[dict(kind='assert',expect=dict(party_abilities=value))]))

    def test_npc_observations_reject_mutations_and_invalid_values(self):
        base={'version':1,'start':{'map':'PalletTown','x':8,'y':9}}
        valid={'tile':[3,4],'facing':'down','frame':4,'frames':9,'flip':False,'hidden':False,'sprite':'studio_gardener'}
        value=dict(base,steps=[dict(kind='assert',expect=dict(npcs={'GARDENER':valid}))]);self.assertEqual(validate(value),value)
        for npc in ({},{'frame':True},{'frame':-1},{'frames':0},{'facing':'north'},{'flip':1},{'tile':[0,255]},{'tile':[0]},{'sprite':''},{'script':'setflag'}):
            with self.subTest(npc=npc),self.assertRaises(ValueError):validate(dict(base,steps=[dict(kind='assert',expect=dict(npcs={'GARDENER':npc}))]))

    def test_interface_observations_are_read_only_and_typed(self):
        scenario = {'version': 1, 'start': {'map': 'PalletTown', 'x': 8, 'y': 9},
                    'steps': [{'kind': 'assert', 'expect': {'interface_open': True, 'vars': {'VAR_RESULT': 65535}}}]}
        self.assertEqual(validate(scenario), scenario)
        for expectation in ({'interface_open': 1}, {'vars': {}}, {'vars': {'VAR_RESULT': True}},
                            {'vars': {'VAR_RESULT': -1}}, {'vars': {'VAR_RESULT': 65536}}):
            with self.subTest(expectation=expectation), self.assertRaises(ValueError):
                validate(dict(scenario, steps=[{'kind': 'assert', 'expect': expectation}]))

    def test_only_finished_proposals_and_no_unresolved_generation(self):
        plan = {'operations': [{'tool': 'content.batch', 'target': 'project', 'args_json': '{}'}]}
        self.assertEqual(extract_plan(plan), plan)
        self.assertEqual(extract_plan({'plan': plan, 'exit_code': 0}), plan)
        for flags in ({'running': True}, {'cancelled': True}, {'error': 'failed'}, {'exit_code': 1}):
            with self.assertRaises(ValueError):
                extract_plan(dict(plan=plan, **dict({'exit_code': 0}, **flags)))
        for value in (None, {}, {'operations': []}, {'operations': [{'tool': 'image.generate'}]}):
            with self.assertRaises(ValueError):
                extract_plan(value)

    def test_worker_cannot_write_actual_project(self):
        with patch.dict('os.environ', {}, clear=True), self.assertRaisesRegex(RuntimeError, 'disposable'):
            worker(Path('unused'), None, Path('unused'))

    def test_fingerprint_detects_new_changed_and_deleted_assets(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / 'assets').mkdir()
            p = root / 'assets/data.json'
            p.write_text('one')
            first = asset_hashes(root)
            p.write_text('two')
            self.assertNotEqual(first, asset_hashes(root))
            p.write_text('one')
            self.assertEqual(first, asset_hashes(root))
            q = root / 'assets/another.bin'
            q.write_bytes(b'new')
            self.assertNotEqual(first, asset_hashes(root))
            q.unlink()
            p.unlink()
            self.assertNotEqual(first, asset_hashes(root))


if __name__ == '__main__':
    unittest.main()
