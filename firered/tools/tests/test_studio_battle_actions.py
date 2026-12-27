import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_battle_actions as actions
import studio_authoring as a
import studio_ui
import test_studio_authoring_transactions as fixtures

class BattleActionPresentation(unittest.TestCase):
    setUp=fixtures.ContentTransactionTests.setUp
    tearDown=fixtures.ContentTransactionTests.tearDown
    def test_shared_transaction_roundtrips(self):
        before=copy.deepcopy(a.snapshot()['tables']['ui_scenes'])
        value=actions.default();value['enabled']=True;value['action_origin']=dict(x=112,y=104)
        value['labels']['fight']='ATTACK';value['colors']['#FFFFFF']='#EFE8D0'
        op=dict(action='put',table='ui_scenes',id='battle_actions',value=value)
        rev=a.read()['revision'];a.plan([op]);self.assertEqual(a.read()['revision'],rev)
        a.save({'operations':[op]},rev);after=a.snapshot()['tables']['ui_scenes']
        self.assertEqual(after['battle_actions'],value)
        for key in before:
            if key!='battle_actions':self.assertEqual(before[key],after[key])
    def test_labels_geometry_and_types(self):
        base=actions.default();font=studio_ui.font(self.root);actions.validate(base,font)
        for key,value in [('enabled',1),('action_origin',dict(x=121,y=112)),('action_origin',dict(x=120,y=True)),('colors',{})]:
            bad=copy.deepcopy(base);bad[key]=value
            with self.subTest(key=key),self.assertRaises(ValueError):actions.validate(bad,font)
        for key,text in [('party','W'*20),('bait','中文'),('fight','')]:
            bad=copy.deepcopy(base);bad['labels'][key]=text
            with self.subTest(key=key),self.assertRaises(ValueError):actions.validate(bad,font)

if __name__=='__main__':unittest.main()
