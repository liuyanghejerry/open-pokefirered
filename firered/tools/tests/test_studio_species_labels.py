import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_authoring as authoring
import studio_content_tools as content
import test_studio_authoring_transactions as fixtures

class SpeciesLabels(unittest.TestCase):
    setUp=fixtures.ContentTransactionTests.setUp
    tearDown=fixtures.ContentTransactionTests.tearDown

    def test_label_roundtrip_and_invalid_labels(self):
        value=copy.deepcopy(content.read_target('pokemon','PIDGEY')['value'])
        value['species']['name']='STUDIO_LABEL_BIRD';value['display_name']='SPRINGFIN'
        op=dict(action='create',table='pokemon',id='STUDIO_LABEL_BIRD',value=value)
        for bad in ('', ' TOO LONG ', 'ABCDEFGHIJK', '春泉鸟', 'HI\nTHERE', 123):
            invalid=copy.deepcopy(op);invalid['value']['display_name']=bad
            with self.subTest(bad=bad),self.assertRaises(ValueError):authoring.plan([invalid])
        authoring.save(dict(operations=[op]),authoring.read()['revision'])
        saved=content.read_target('pokemon','STUDIO_LABEL_BIRD')['value']
        self.assertEqual(saved['display_name'],'SPRINGFIN')
        self.assertEqual(saved['species']['name'],'STUDIO_LABEL_BIRD')
        saved['display_name']=None
        authoring.save(dict(operations=[dict(op,action='put',value=saved)]),authoring.read()['revision'])
        self.assertIsNone(content.read_target('pokemon','STUDIO_LABEL_BIRD')['value']['display_name'])

if __name__=='__main__':unittest.main()
