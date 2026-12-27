import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_authoring as a
import test_studio_authoring_transactions as fixtures

class MoveLabels(unittest.TestCase):
    setUp=fixtures.ContentTransactionTests.setUp
    tearDown=fixtures.ContentTransactionTests.tearDown
    def test_labels_validate_and_survive_save_rename_and_reset(self):
        name='STUDIO_LABEL_GUST';value=a.record_template('moves','GUST',name);value['display_name']='SPRING GUST';value['description']='A fresh breeze.'
        op=dict(action='create',table='moves',id=name,value=value)
        for bad in ('', ' LONG ', 'ABCDEFGHIJKLM', '春风', '\\n', 123):
            invalid=copy.deepcopy(op);invalid['value']['display_name']=bad
            with self.subTest(bad=bad),self.assertRaises(ValueError):a.plan([invalid])
        for bad in ('春风', 'A'*100, '\n'*4, 123):
            invalid=copy.deepcopy(op);invalid['value']['description']=bad
            with self.subTest(description=bad),self.assertRaises(ValueError):a.plan([invalid])
        a.save(dict(operations=[op]),a.read()['revision'])
        a.save(dict(operations=[dict(action='rename',table='moves',id=name,new_id='STUDIO_LABEL_WIND')]),a.read()['revision'])
        value=a.record_template('moves','STUDIO_LABEL_WIND','STUDIO_LABEL_WIND')
        self.assertEqual(value['description'],'A fresh breeze.');self.assertEqual(value['display_name'],'SPRING GUST');self.assertEqual(value['pp'],35)
        value['display_name']=None
        a.save(dict(operations=[dict(action='put',table='moves',id='STUDIO_LABEL_WIND',value=value)]),a.read()['revision'])
        self.assertIsNone(a.record_template('moves','STUDIO_LABEL_WIND','STUDIO_LABEL_WIND')['display_name'])
if __name__=='__main__':unittest.main()
