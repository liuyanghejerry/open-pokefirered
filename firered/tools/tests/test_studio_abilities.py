import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_abilities
import studio_authoring as authoring
import studio_content_tools as content
import test_studio_authoring_transactions as transactions

class AbilityTests(unittest.TestCase):
    def setUp(self):self.fixture=transactions.ContentTransactionTests();self.fixture.setUp()
    def tearDown(self):self.fixture.tearDown()
    def test_new_ability_and_species_resolve_in_one_batch_and_save(self):
        rule=studio_abilities.template();mon=authoring.record_template('pokemon','PIDGEY','STUDIO_ABILITY_BIRD');mon['species']['abilities']=['STUDIO_FIRE','NONE']
        ops=[dict(action='create',table='pokemon',id='STUDIO_ABILITY_BIRD',value=mon),dict(action='create',table='abilities',id='STUDIO_FIRE',value=rule)]
        plan=authoring.plan(ops);authoring.save(dict(operations=ops),plan['revision'])
        self.assertEqual(content.read_target('abilities','STUDIO_FIRE')['value'],rule)
        self.assertIn('STUDIO_FIRE',authoring.schema(preview=False)['pokemon_options']['abilities'])
        with self.assertRaisesRegex(ValueError,'替代特性'):authoring.plan([dict(action='delete',table='abilities',id='STUDIO_FIRE')])
        authoring.plan([dict(action='clone',table='abilities',id='STUDIO_OTHER',template='STUDIO_FIRE')])
    def test_rename_migrates_species_and_reserves_flattened_save_aliases(self):
        v=studio_abilities.template();mon=authoring.record_template('pokemon','PIDGEY','STUDIO_ALIAS_BIRD');mon['species']['abilities']=['STUDIO_ALIAS_FIRST','STUDIO_ALIAS_FIRST']
        ops=[dict(action='create',table='abilities',id='STUDIO_ALIAS_FIRST',value=v),dict(action='create',table='pokemon',id='STUDIO_ALIAS_BIRD',value=mon),dict(action='rename',table='abilities',id='STUDIO_ALIAS_FIRST',new_id='STUDIO_ALIAS_SECOND'),dict(action='rename',table='abilities',id='STUDIO_ALIAS_SECOND',new_id='STUDIO_ALIAS_FINAL')]
        original=(self.fixture.root/'assets/pokedex.json').read_bytes()
        plan=authoring.plan(ops)
        self.assertEqual(authoring.projected_record('abilities','STUDIO_ALIAS_FINAL',ops)['value'],v)
        self.assertEqual((self.fixture.root/'assets/pokedex.json').read_bytes(),original)
        from pathlib import Path
        from unittest.mock import patch
        before={p:p.read_bytes() for p in (self.fixture.root/'assets').rglob('*.json')};replace=Path.replace;count=0
        def fail(path,target):
            nonlocal count
            if path.suffix=='.authoring-tmp':
                count+=1
                if count==2:raise OSError('ability migration failure')
            return replace(path,target)
        with patch.object(Path,'replace',fail),self.assertRaisesRegex(OSError,'ability migration failure'):
            authoring.save(dict(operations=ops),plan['revision'])
        self.assertEqual({p:p.read_bytes() for p in (self.fixture.root/'assets').rglob('*.json')},before)
        authoring.save(dict(operations=ops),plan['revision']);state=authoring.snapshot()
        self.assertEqual(state['tables']['pokemon']['STUDIO_ALIAS_BIRD']['species']['abilities'],['STUDIO_ALIAS_FINAL']*2)
        self.assertEqual(state['docs'][studio_abilities.path(self.fixture.root)]['aliases'],dict(STUDIO_ALIAS_FIRST='STUDIO_ALIAS_FINAL',STUDIO_ALIAS_SECOND='STUDIO_ALIAS_FINAL'))
        for op in [dict(action='create',table='abilities',id='STUDIO_ALIAS_FIRST',value=v),dict(action='delete',table='abilities',id='STUDIO_ALIAS_FINAL'),dict(action='rename',table='abilities',id='STUDIO_ALIAS_FINAL',new_id='BLAZE')]:
            with self.assertRaises(ValueError):authoring.plan([op])
        external=self.fixture.root/'assets/editor/unknown-ability.json';external.write_text('{"ability":"STUDIO_ALIAS_FINAL"}')
        with self.assertRaisesRegex(ValueError,'外部资源'):authoring.plan([dict(action='rename',table='abilities',id='STUDIO_ALIAS_FINAL',new_id='STUDIO_ALIAS_THIRD')])

    def test_delete_replaces_species_and_all_old_aliases_atomically(self):
        v=studio_abilities.template();mon=authoring.record_template('pokemon','PIDGEY','STUDIO_DELETE_BIRD');mon['species']['abilities']=['STUDIO_DELETE_FIRST']*2
        ops=[dict(action='create',table='abilities',id='STUDIO_DELETE_FIRST',value=v),dict(action='create',table='pokemon',id='STUDIO_DELETE_BIRD',value=mon),dict(action='rename',table='abilities',id='STUDIO_DELETE_FIRST',new_id='STUDIO_DELETE_SECOND'),dict(action='delete',table='abilities',id='STUDIO_DELETE_SECOND',replacement='STUDIO_DELETE_LAST'),dict(action='create',table='abilities',id='STUDIO_DELETE_LAST',value=v)]
        plan=authoring.plan(ops);authoring.save(dict(operations=ops),plan['revision'])
        aliases=authoring.snapshot()['docs'][studio_abilities.path(self.fixture.root)]['aliases']
        self.assertEqual(aliases,dict(STUDIO_DELETE_FIRST='STUDIO_DELETE_LAST',STUDIO_DELETE_SECOND='STUDIO_DELETE_LAST'))
        for replacement in (None,'STUDIO_DELETE_LAST','STUDIO_DELETE_FIRST','STUDIO_MISSING',{},'UNKNOWN'):
            with self.subTest(replacement=replacement),self.assertRaises(ValueError):authoring.plan([dict(action='delete',table='abilities',id='STUDIO_DELETE_LAST',replacement=replacement)])
        op=dict(action='delete',table='abilities',id='STUDIO_DELETE_LAST',replacement='BLAZE')
        plan=authoring.plan([op]);authoring.save(dict(operations=[op]),plan['revision']);state=authoring.snapshot()
        self.assertEqual(state['tables']['pokemon']['STUDIO_DELETE_BIRD']['species']['abilities'],['BLAZE']*2)
        self.assertNotIn('STUDIO_DELETE_LAST',state['tables']['abilities'])
        self.assertEqual(set(state['docs'][studio_abilities.path(self.fixture.root)]['aliases'].values()),{'BLAZE'})
        with self.assertRaises(ValueError):authoring.plan([dict(action='create',table='abilities',id='STUDIO_DELETE_LAST',value=v)])

    def test_migration_checks_dependencies_using_previous_aliases(self):
        import shutil
        crates=self.fixture.root/'crates';assert crates.is_symlink()
        crates.unlink();shutil.copytree(self.fixture.real/'crates',crates,ignore=shutil.ignore_patterns('target','node_modules','pkg','__pycache__'))
        shutil.copytree(self.fixture.real/'assets',self.fixture.root/'assets',dirs_exist_ok=True)
        ops=[dict(action='create',table='abilities',id='STUDIO_HISTORY_FIRST',value=studio_abilities.template()),dict(action='rename',table='abilities',id='STUDIO_HISTORY_FIRST',new_id='STUDIO_HISTORY_CURRENT')]
        authoring.save(dict(operations=ops),authoring.read()['revision'])
        external=self.fixture.root/'assets/editor/history-reference.json'
        external.write_text('{"ability":"STUDIO_HISTORY_FIRST"}')
        refs=authoring.references(authoring.snapshot(),'STUDIO_HISTORY_CURRENT')
        self.assertTrue(any(r.get('source')=='assets/editor/history-reference.json' for r in refs))
        for op in [dict(action='rename',table='abilities',id='STUDIO_HISTORY_CURRENT',new_id='STUDIO_HISTORY_FINAL'),dict(action='delete',table='abilities',id='STUDIO_HISTORY_CURRENT',replacement='NONE')]:
            with self.subTest(action=op['action']),self.assertRaisesRegex(ValueError,'外部资源'):authoring.plan([op])
        external.write_text('{"lookup":{"STUDIO_HISTORY_FIRST":1}}')
        refs=authoring.references(authoring.snapshot(),'STUDIO_HISTORY_CURRENT')
        self.assertTrue(any(r.get('source')=='assets/editor/history-reference.json' and r['path']==['lookup','STUDIO_HISTORY_FIRST'] for r in refs))
        with self.assertRaisesRegex(ValueError,'外部资源'):authoring.plan([dict(action='delete',table='abilities',id='STUDIO_HISTORY_CURRENT',replacement='NONE')])
        external.unlink()
        engine=self.fixture.root/'crates/firered-data/src/history-reference.rs'
        engine.write_text('const ABILITY: &str = "STUDIO_HISTORY_FIRST";')
        refs=authoring.references(authoring.snapshot(),'STUDIO_HISTORY_CURRENT')
        self.assertTrue(any(r.get('source')=='crates/firered-data/src/history-reference.rs' for r in refs))
        with self.assertRaisesRegex(ValueError,'引擎代码'):authoring.plan([dict(action='delete',table='abilities',id='STUDIO_HISTORY_CURRENT',replacement='NONE')])
        engine.unlink()
        authoring.plan([dict(action='delete',table='abilities',id='STUDIO_HISTORY_CURRENT',replacement='NONE')])

    def test_opponent_hp_range_validation_and_saved_roundtrip(self):
        import studio_items
        v=studio_abilities.template();r=v['rules'][0]
        r.update(opponent_hp_at_least=25,opponent_hp_at_most=50,self_status='healthy')
        studio_items.validate_held(self.fixture.root,'STUDIO_HP_ITEM',v['rules'])
        ops=[dict(action='create',table='abilities',id='STUDIO_HP_RANGE',value=v)]
        authoring.save(dict(operations=ops),authoring.plan(ops)['revision'])
        self.assertEqual(content.read_target('abilities','STUDIO_HP_RANGE')['value'],v)
        for key,badval in [('opponent_hp_at_least',-1),('opponent_hp_at_least',51),('opponent_hp_at_most',24),('opponent_hp_at_most',0),('opponent_hp_at_most',101),('opponent_hp_at_least',True),('opponent_hp_at_most',None),('opponent_hp_at_least',25.5),('opponent_hp_at_most','50')]:
            bad=copy.deepcopy(v);bad['rules'][0][key]=badval
            with self.subTest(key=key,value=badval),self.assertRaises(ValueError):studio_abilities.validate(self.fixture.root,'STUDIO_HP_RANGE',bad)
            with self.assertRaises(ValueError):studio_items.validate_held(self.fixture.root,'STUDIO_HP_ITEM',bad['rules'])
        for kind in ('entry_heal','turn_end_heal'):
            with self.assertRaises(ValueError):studio_abilities.validate_rules(self.fixture.root,[dict(kind=kind,hp_at_most=100,percent=10,opponent_hp_at_most=50)])
        for lo,hi in [(0,100),(100,100),(0,1)]:
            r.update(opponent_hp_at_least=lo,opponent_hp_at_most=hi)
            studio_abilities.validate_rules(self.fixture.root,v['rules'])

    def test_healing_status_roundtrip_and_validation(self):
        import studio_items
        rules=[dict(kind=k,hp_at_most=50,percent=25,self_status='poison') for k in ('entry_heal','turn_end_heal')]
        v=dict(name='STATUS HEAL',description='Conditional healing.',rules=rules)
        ops=[dict(action='create',table='abilities',id='STUDIO_STATUS_HEAL',value=v)]
        authoring.save(dict(operations=ops),authoring.plan(ops)['revision'])
        self.assertEqual(content.read_target('abilities','STUDIO_STATUS_HEAL')['value'],v)
        for kind in ('turn_end_heal','after_hit_heal'):
            for status in ('any','healthy','afflicted','poison','burn','paralysis','sleep','freeze'):
                studio_items.validate_held(self.fixture.root,'STUDIO_STATUS_ITEM',[dict(kind=kind,hp_at_most=50,percent=25,self_status=status)],True)
        for status in (None,True,{},[],'confusion',''):
            bad=copy.deepcopy(v);bad['rules'][0]['self_status']=status
            with self.subTest(status=status),self.assertRaises(ValueError):studio_abilities.validate(self.fixture.root,'STUDIO_BAD',bad)
        self.assertIn('healing_self_status',authoring.schema(preview=False))

    def test_damage_self_status_with_weather_and_held_rules(self):
        import studio_items
        v=studio_abilities.template();v['rules'][0]['weather']='rain'
        for status in ('any','healthy','afflicted','poison','burn','paralysis','sleep','freeze'):
            v['rules'][0]['self_status']=status;v['rules'][0]['opponent_status']=status
            studio_abilities.validate(self.fixture.root,'STUDIO_STATUS',v)
            studio_items.validate_held(self.fixture.root,'STUDIO_STATUS_ITEM',v['rules'])
        ops=[dict(action='create',table='abilities',id='STUDIO_STATUS',value=v)]
        authoring.save(dict(operations=ops),authoring.plan(ops)['revision'])
        self.assertEqual(content.read_target('abilities','STUDIO_STATUS')['value'],v)
        for status in (None,True,{},[],'confusion',''):
            bad=copy.deepcopy(v);bad['rules'][0]['self_status']=status
            with self.subTest(status=status),self.assertRaises(ValueError):studio_abilities.validate(self.fixture.root,'STUDIO_BAD',bad)
        studio_items.validate_held(self.fixture.root,'STUDIO_STATUS_ITEM',[dict(kind='turn_end_heal',hp_at_most=100,percent=10,self_status='burn')])
        for status in (None,True,{},[],'confusion',''):
            bad=copy.deepcopy(v);bad['rules'][0]['opponent_status']=status
            with self.assertRaises(ValueError):studio_abilities.validate(self.fixture.root,'STUDIO_BAD',bad)
        with self.assertRaises(ValueError):studio_items.validate_held(self.fixture.root,'STUDIO_STATUS_ITEM',[dict(kind='turn_end_heal',hp_at_most=100,percent=10,opponent_status='burn')])

    def test_damage_weather_conditions_roundtrip_and_validation(self):
        for weather in ('any','clear','rain','sun','sandstorm','hail'):
            v=studio_abilities.template();v['rules'][0]['weather']=weather
            studio_abilities.validate(self.fixture.root,'STUDIO_CLIMATE',v)
        ops=[dict(action='create',table='abilities',id='STUDIO_CLIMATE',value=v)]
        plan=authoring.plan(ops);authoring.save(dict(operations=ops),plan['revision'])
        self.assertEqual(content.read_target('abilities','STUDIO_CLIMATE')['value'],v)
        for weather in (None,True,{},[],0,'snow',''):
            bad=copy.deepcopy(v);bad['rules'][0]['weather']=weather
            with self.subTest(weather=weather),self.assertRaises(ValueError):studio_abilities.validate(self.fixture.root,'STUDIO_CLIMATE',bad)

    def test_healing_rules_save_and_reject_invalid_shapes(self):
        v=studio_abilities.template();v['rules'] += [dict(kind='entry_heal',hp_at_most=50,percent=25),dict(kind='turn_end_heal',hp_at_most=100,percent=10)]
        ops=[dict(action='create',table='abilities',id='STUDIO_RENEWAL',value=v)]
        plan=authoring.plan(ops);authoring.save(dict(operations=ops),plan['revision'])
        self.assertEqual(content.read_target('abilities','STUDIO_RENEWAL')['value'],v)
        for key,value in [('percent',101),('percent',0),('percent',True),('hp_at_most',0),('move_type',None)]:
            bad=copy.deepcopy(v);bad['rules'][1][key]=value
            with self.subTest(key=key,value=value),self.assertRaises(ValueError):studio_abilities.validate(self.fixture.root,'STUDIO_BAD',bad)
    def test_weather_rules_validate_save_and_reject_conflicting_rules(self):
        v=studio_abilities.template();v['rules'].append(dict(kind='entry_weather',weather='rain',turns=5))
        ops=[dict(action='create',table='abilities',id='STUDIO_RAIN',value=v)]
        plan=authoring.plan(ops);authoring.save(dict(operations=ops),plan['revision'])
        self.assertEqual(content.read_target('abilities','STUDIO_RAIN')['value'],v)
        for key,value in [('weather','snow'),('weather',{}),('turns',-1),('turns',9),('turns',True),('percent',50)]:
            bad=copy.deepcopy(v);bad['rules'][-1][key]=value
            with self.subTest(key=key,value=value),self.assertRaises(ValueError):studio_abilities.validate(self.fixture.root,'STUDIO_BAD',bad)
        bad=copy.deepcopy(v);bad['rules'].append(copy.deepcopy(bad['rules'][-1]))
        with self.assertRaisesRegex(ValueError,'最多一条'):studio_abilities.validate(self.fixture.root,'STUDIO_BAD',bad)
    def test_stage_rules_save_and_reject_invalid_changes(self):
        v=studio_abilities.template();v['rules'] += [dict(kind='entry_stat',stat='attack',stages=2,hp_at_most=100),dict(kind='turn_end_stat',stat='defense',stages=-1,hp_at_most=50)]
        ops=[dict(action='create',table='abilities',id='STUDIO_FOCUS',value=v)]
        plan=authoring.plan(ops);authoring.save(dict(operations=ops),plan['revision'])
        self.assertEqual(content.read_target('abilities','STUDIO_FOCUS')['value'],v)
        for key,value in [('stat','hp'),('stages',0),('stages',7),('stages',-7),('stages',True),('hp_at_most',0),('target','opponent')]:
            bad=copy.deepcopy(v);bad['rules'][-1][key]=value
            with self.subTest(key=key,value=value),self.assertRaises(ValueError):studio_abilities.validate(self.fixture.root,'STUDIO_BAD',bad)
    def test_rules_reject_unknown_hooks_bad_types_and_native_override(self):
        for key,value in [('kind','turn_end'),('move_type','TYPE_UNKNOWN'),('move_type',[]),('move_type',{}),('move_type',True),('category','status'),('percent',0),('percent',401),('percent',True),('hp_at_most',101)]:
            bad=studio_abilities.template();bad['rules'][0][key]=value
            with self.subTest(key=key,value=value),self.assertRaises(ValueError):studio_abilities.validate(self.fixture.root,'STUDIO_BAD',bad)
        with self.assertRaises(ValueError):studio_abilities.validate(self.fixture.root,'BLAZE',studio_abilities.template())
        bad=studio_abilities.template();bad['rules']=[]
        with self.assertRaises(ValueError):studio_abilities.validate(self.fixture.root,'STUDIO_BAD',bad)

if __name__=='__main__':unittest.main()
