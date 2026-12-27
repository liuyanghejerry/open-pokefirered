import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import unittest
import firered_studio as studio
import studio_party_menu as party
import studio_authoring as authoring
import test_studio_authoring_transactions as transactions
class PartyMenuTests(unittest.TestCase):
    def test_layout_constraints_and_art(self):
        party.validate(studio.ROOT,party.default(studio.ROOT))
        for mutate in [lambda v:v['layouts']['single'][0].update(x=0),lambda v:v['layouts']['double'][0].update(y=80),lambda v:v['layouts']['single'][2].update(y=8),lambda v:v['layouts']['double'].pop(),lambda v:v['colors'].update(unknown='#FFFFFF'),lambda v:v['layouts']['single'][0].update(x=True)]:
            v=party.default(studio.ROOT);mutate(v)
            with self.assertRaises(ValueError):party.validate(studio.ROOT,v)
        self.assertIn('main_selected',party.schema(studio.ROOT)['images'])
        self.assertNotIn('images',party.schema(studio.ROOT,False))
    def test_shared_transaction_reload(self):
        fixture=transactions.ContentTransactionTests();fixture.setUp()
        try:
            rev=authoring.read()['revision'];v=party.default(studio.ROOT);v['enabled']=True;v['layouts']['single'][0].update(x=16,y=40)
            ops=[dict(action='put',table='ui_scenes',id='party_menu',value=v)]
            authoring.plan(ops);authoring.save(dict(operations=ops),rev)
            self.assertEqual(authoring.record_template('ui_scenes','party_menu','party_menu'),v)
            self.assertEqual(len(authoring.schema()['ui_party_menu']['layouts']['double']),6)
        finally:fixture.tearDown()
if __name__=='__main__':unittest.main()
