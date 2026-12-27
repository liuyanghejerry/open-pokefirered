import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import unittest
import studio_authoring as a
import studio_species
import test_studio_authoring_transactions as transactions

class Habitats(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown

    def test_save_reload_project_and_clear(self):
        record=a.record_template('pokemon','CHARMANDER','STUDIO_HABITAT_TEST');record['habitat']=3
        ops=[dict(action='create',table='pokemon',id='STUDIO_HABITAT_TEST',value=record)]
        before=a.read()['revision'];projected=a.projected_pokemon_preview(ops,['STUDIO_HABITAT_TEST'])
        self.assertEqual(projected['pokemon'][0]['habitat'],3);self.assertEqual(a.read()['revision'],before)
        a.save(dict(operations=ops),before)
        path=self.root/'assets/editor/species.json';self.assertEqual(json.loads(path.read_text())['species']['STUDIO_HABITAT_TEST']['habitat'],3)
        loaded=a.projected_record('pokemon','STUDIO_HABITAT_TEST')['value'];self.assertEqual(loaded['habitat'],3)
        loaded['habitat']=None;a.save(dict(operations=[dict(action='put',table='pokemon',id='STUDIO_HABITAT_TEST',value=loaded)]),a.read()['revision'])
        self.assertIsNone(a.projected_record('pokemon','STUDIO_HABITAT_TEST')['value']['habitat'])
        copied=a.record_template('pokemon','STUDIO_HABITAT_TEST','STUDIO_HABITAT_COPY');self.assertIsNone(copied['habitat'])

    def test_invalid_values_reject_without_writing(self):
        record=a.record_template('pokemon','CHARMANDER','STUDIO_HABITAT_BAD');before=a.read()['revision']
        for value in [-1,9,True,'3',1.5,{}]:
            invalid=copy.deepcopy(record);invalid['habitat']=value
            with self.assertRaisesRegex(ValueError,'生境'):a.plan([dict(action='create',table='pokemon',id='STUDIO_HABITAT_BAD',value=invalid)])
            self.assertEqual(a.read()['revision'],before)

if __name__=='__main__':unittest.main()
