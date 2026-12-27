import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import unittest
import studio_authoring as a
import test_studio_authoring_transactions as transactions

class WildPreview(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown
    def test_wild_parameters_and_same_group_dependencies(self):
        name='STUDIO_SCRIPT_WILD_MON';item='STUDIO_SCRIPT_WILD_CHARM';script='Studio_Wild_Draft'
        ops=[dict(action='create',table='pokemon',id=name,value=a.record_template('pokemon','PIDGEY',name)),dict(action='create',table='items',id=item,value=a.record_template('items','POTION',item)),dict(action='create',table='scripts',id=script,value=dict(runnable=True,gap=None,stmts={script:[['setwildbattle',['SPECIES_'+name,'5','ITEM_'+item]],['dowildbattle',[]],['specialvar',['VAR_RESULT','GetBattleOutcome']],['end',[]]]}))]
        state=a.plan(ops,with_state=True)['state'];record=ops[-1]['value']
        self.assertEqual(state['tables']['scripts'][script],record)
        for args in (['SPECIES_MISSING','5'],['SPECIES_'+name,'0'],['SPECIES_'+name,'101'],['SPECIES_'+name,'5','ITEM_MISSING'],['SPECIES_'+name],['SPECIES_'+name,'5','ITEM_NONE','EXTRA']):
            bad=dict(runnable=True,gap=None,stmts={script:[['setwildbattle',args],['end',[]]]})
            with self.subTest(args=args),self.assertRaises(ValueError):a.validate_script(script,bad,state)
        before=a.read()['revision'];a.validate_script(script,record,state);self.assertEqual(a.read()['revision'],before)

    def test_event_parameters_and_same_group_dependencies(self):
        name='STUDIO_SCRIPT_WILD_MON';item='STUDIO_SCRIPT_WILD_CHARM';script='Studio_Wild_Draft'
        ops=[dict(action='create',table='pokemon',id=name,value=a.record_template('pokemon','PIDGEY',name)),dict(action='create',table='items',id=item,value=a.record_template('items','POTION',item)),dict(action='create',table='scripts',id=script,value=dict(runnable=True,gap=None,stmts={script:[['seteventmon',['SPECIES_'+name,'5','ITEM_'+item]],['dowildbattle',[]],['specialvar',['VAR_RESULT','GetBattleOutcome']],['end',[]]]}))]
        state=a.plan(ops,with_state=True)['state'];record=ops[-1]['value']
        self.assertEqual(state['tables']['scripts'][script],record)
        for args in (['SPECIES_MISSING','5'],['SPECIES_'+name,'0'],['SPECIES_'+name,'101'],['SPECIES_'+name,'5','ITEM_MISSING'],['SPECIES_'+name],['SPECIES_'+name,'5','ITEM_NONE','EXTRA']):
            bad=dict(runnable=True,gap=None,stmts={script:[['seteventmon',args],['end',[]]]})
            with self.subTest(args=args),self.assertRaises(ValueError):a.validate_script(script,bad,state)
        before=a.read()['revision'];a.validate_script(script,record,state);self.assertEqual(a.read()['revision'],before)

if __name__=='__main__':unittest.main()
