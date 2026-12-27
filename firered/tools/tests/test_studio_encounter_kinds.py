import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import test_studio_authoring_transactions as fixture
import studio_authoring as a
import firered_studio as studio

class EncounterKinds(unittest.TestCase):
    setUp=fixture.ContentTransactionTests.setUp
    tearDown=fixture.ContentTransactionTests.tearDown
    def test_all_groups_save_validate_rename_and_preserve(self):
        old='STUDIO_AQUATIC_TEST';new='STUDIO_AQUATIC_RENAMED'
        mon=a.record_template('pokemon','MAGIKARP',old)
        table=dict(rate=0,mons=[])
        for kind,n in [('water',5),('fishing',10),('rock_smash',5)]:table[kind]=dict(rate=40,mons=[dict(species=old,min_level=7,max_level=9) for _ in range(n)])
        op=dict(action='put',table='encounters',id='PalletTown',value=table)
        a.save({'operations':[dict(action='create',table='pokemon',id=old,value=mon),op]},a.read()['revision'])
        self.assertEqual(studio.table_root('encounters')[3]['PalletTown'],table)
        for kind in ('water','fishing','rock_smash'):
            for change in ('slots','species','level','rate'):
                bad=copy.deepcopy(table)
                if change=='slots':bad[kind]['mons'].pop()
                elif change=='species':bad[kind]['mons'][0]['species']='MISSING'
                elif change=='level':bad[kind]['mons'][0]['min_level']=10
                else:bad[kind]['rate']=True
                with self.assertRaises(ValueError):a.plan([dict(op,value=bad)])
        a.save({'operations':[dict(action='rename',table='pokemon',id=old,new_id=new)]},a.read()['revision'])
        updated=studio.table_root('encounters')[3]['PalletTown']
        for kind in ('water','fishing','rock_smash'):
            self.assertTrue(all(m['species']==new for m in updated[kind]['mons']))
        with self.assertRaises(ValueError):a.plan([dict(action='delete',table='pokemon',id=new,save_policy=dict(replacement='MAGIKARP'))])
        updated['water']=None
        a.save({'operations':[dict(op,value=updated)]},a.read()['revision'])
        saved=studio.table_root('encounters')[3]['PalletTown'];self.assertIsNone(saved['water']);self.assertEqual(len(saved['fishing']['mons']),10)

if __name__=='__main__':unittest.main()
