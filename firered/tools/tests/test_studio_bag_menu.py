import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import unittest
import firered_studio as studio
import studio_ui
import studio_bag_menu as menus
import studio_authoring as authoring
import test_studio_authoring_transactions as transactions

class BagMenuTests(unittest.TestCase):
    def test_constraints_and_preview(self):
        glyphs=studio_ui.font(studio.ROOT)
        menus.validate(menus.default(),glyphs)
        for mutate in [lambda v:v.update(rows=6,row_height=24),lambda v:v['positions']['icon'].update(x=230),lambda v:v['positions']['list'].update(y=20),lambda v:v['actions'].update(USE='W'*30),lambda v:v['pockets'].pop('ITEMS'),lambda v:v['colors'].update(ink='red'),lambda v:v.update(rows=True)]:
            value=menus.default();mutate(value)
            with self.assertRaises(ValueError):menus.validate(value,glyphs)
        self.assertTrue(menus.schema(studio.ROOT)['images']['bag'].startswith('data:image/png'))
        self.assertNotIn('images',menus.schema(studio.ROOT,False))
    def test_shared_transaction_and_reload(self):
        fixture=transactions.ContentTransactionTests();fixture.setUp()
        try:
            before=authoring.read()['revision'];value=menus.default();value.update(enabled=True,rows=3);value['actions']['USE']='APPLY';value['pockets']['ITEMS']='TOOLS'
            operations=[dict(action='put',table='ui_scenes',id='bag_menu',value=value)]
            self.assertEqual(authoring.plan(operations)['revision'],before)
            authoring.save(dict(operations=operations),before)
            self.assertEqual(authoring.record_template('ui_scenes','bag_menu','bag_menu'),value)
            self.assertIn('USE',authoring.schema()['ui_bag_menu']['actions'])
        finally:fixture.tearDown()
if __name__=='__main__':unittest.main()
