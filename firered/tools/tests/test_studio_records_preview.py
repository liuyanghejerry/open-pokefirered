import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
from unittest.mock import patch
import studio_authoring as a
import test_studio_authoring_transactions as transactions

class RecordsPreview(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown

    def test_batch_plans_once_and_returns_independent_final_records(self):
        ops=transactions.ContentTransactionTests.operations(self);before=a.read()['revision'];original=copy.deepcopy(ops)
        requests=[dict(table=o['table'],id=o['id']) for o in ops]+[dict(table='moves',id='TACKLE')]*24
        with patch.object(a,'plan',wraps=a.plan) as plan:
            result=a.projected_records(requests,ops)
            self.assertEqual(plan.call_count,1)
        self.assertEqual(len(result['records']),28)
        for request,row in zip(requests,result['records']):
            self.assertEqual((row['table'],row['id']),(request['table'],request['id']));self.assertEqual(row['revision'],result['revision'])
        self.assertEqual(result['records'][0]['value'],'Hello, trainer!$')
        result['records'][4]['value']['power']=999
        self.assertNotEqual(result['records'][5]['value']['power'],999)
        self.assertEqual(ops,original);self.assertEqual(a.read()['revision'],before)

    def test_asset_reads_use_final_transaction_and_independent_pixels(self):
        bundle=dict(version=1,id='studio-batch-art',name='Art',palette=['#000000']+['#ffffff']*15,tiles=[dict(id='tile',name='Tile',pixels=[1]*64)],metatiles=[],prefabs=[],sprites=[])
        ops=[dict(action='create',table='assets',id=bundle['id'],value=bundle)]
        result=a.projected_record('assets',bundle['id'],ops)
        self.assertEqual(result['value'],bundle)
        result['value']['tiles'][0]['pixels'][0]=2
        self.assertEqual(bundle['tiles'][0]['pixels'][0],1)
        self.assertEqual(a.projected_records([dict(table='assets',id=bundle['id'])],ops)['records'][0]['value'],bundle)

    def test_bounds_missing_record_and_fresh_call(self):
        for requests in [None,[],[{}],[dict(table='unknown_table',id='x')],[dict(table='moves',id=1)],[dict(table='moves',id='TACKLE')]*257]:
            with patch.object(a,'plan') as plan, self.assertRaises(ValueError):a.projected_records(requests,[{}])
            plan.assert_not_called()
        ops=[dict(action='create',table='texts',id='Studio_Batch_Text',value='FIRST$')]
        requests=[dict(table='texts',id='Studio_Batch_Text')]
        first=a.projected_records(requests,ops)
        ops[0]['value']='SECOND$';second=a.projected_records(requests,ops)
        self.assertEqual(first['records'][0]['value'],'FIRST$');self.assertEqual(second['records'][0]['value'],'SECOND$')
        with self.assertRaises(ValueError):a.projected_records(requests+[dict(table='moves',id='MISSING')],ops)
        self.assertNotIn('Studio_Batch_Text',a.snapshot()['tables']['texts'])

if __name__=='__main__':unittest.main()
