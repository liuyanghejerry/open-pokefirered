import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import unittest
import studio_authoring as authoring
import test_studio_authoring_transactions as transactions

class HeldItemTests(unittest.TestCase):
    def setUp(self):self.fixture=transactions.ContentTransactionTests();self.fixture.setUp()
    def tearDown(self):self.fixture.tearDown()
    def item(self):
        row=authoring.record_template('items','POTION','STUDIO_CHARM');row['studio_effect']={'kind':'none'}
        row['studio_held']=[dict(kind='damage_dealt',move_type='TYPE_FIRE',category='special',hp_at_most=50,percent=200),dict(kind='turn_end_heal',hp_at_most=100,percent=10)]
        return row
    def test_held_item_is_saved_and_passive_routes_are_preserved(self):
        row=self.item();row['studio_held'][0]['weather']='sun';ops=[dict(action='create',table='items',id='STUDIO_CHARM',value=row)]
        plan=authoring.plan(ops);authoring.save(dict(operations=ops),plan['revision'])
        saved=next(row for row in authoring.snapshot()['tables']['items'] if row['name']=='STUDIO_CHARM')
        self.assertEqual(saved['studio_held'],row['studio_held']);self.assertEqual(saved['battle_usage'],0)
        self.assertEqual(authoring.record_template('items','STUDIO_CHARM','STUDIO_COPY')['studio_held'],row['studio_held'])
    def test_consumption_requires_healing_and_boolean(self):
        row=self.item();row['studio_held_consume']=True
        ops=[dict(action='create',table='items',id='STUDIO_CHARM',value=row)]
        plan=authoring.plan(ops);authoring.save(dict(operations=ops),plan['revision'])
        self.assertTrue(authoring.record_template('items','STUDIO_CHARM','STUDIO_COPY')['studio_held_consume'])
        for value,rules in [(1,row['studio_held']),(True,[]),(True,row['studio_held'][:1])]:
            bad=self.item();bad['name']='STUDIO_OTHER';bad['studio_held_consume']=value;bad['studio_held']=rules
            with self.assertRaises(ValueError):authoring.plan([dict(action='create',table='items',id='STUDIO_OTHER',value=bad)])
    def test_after_hit_heal_is_valid_with_consumption(self):
        row=self.item();row['studio_held']=[dict(kind='after_hit_heal',hp_at_most=50,percent=20)];row['studio_held_consume']=True
        ops=[dict(action='create',table='items',id='STUDIO_CHARM',value=row)]
        plan=authoring.plan(ops);authoring.save(dict(operations=ops),plan['revision'])
        self.assertEqual(authoring.record_template('items','STUDIO_CHARM','STUDIO_COPY')['studio_held'],row['studio_held'])
    def test_invalid_held_rules_and_native_collision_rejected(self):
        for rules in [None,{},[dict(kind='entry_heal',hp_at_most=100,percent=10)],[dict(kind='turn_end_heal',hp_at_most=100,percent=0)],self.item()['studio_held']*5]:
            row=self.item();row['studio_held']=rules
            with self.subTest(rules=rules),self.assertRaises(ValueError):authoring.plan([dict(action='create',table='items',id='STUDIO_CHARM',value=row)])
        row=self.item();row['name']='LEFTOVERS'
        with self.assertRaisesRegex(ValueError,'STUDIO_'):authoring.plan([dict(action='put',table='items',id='LEFTOVERS',value=row)])

if __name__=='__main__':unittest.main()
