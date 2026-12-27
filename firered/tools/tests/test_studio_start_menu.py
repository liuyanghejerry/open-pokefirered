import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import firered_studio as studio
import studio_ui
import studio_start_menu as menus
import studio_authoring as authoring
import test_studio_authoring_transactions as transactions

class StartMenuTests(unittest.TestCase):
    def test_default_and_constraints(self):
        glyphs=studio_ui.font(studio.ROOT)
        menus.validate(menus.default(),glyphs)
        for mutate in [lambda v:v.update(x=200),lambda v:v.update(rows=6,row_height=24),lambda v:v['entries'].__setitem__(1,copy.deepcopy(v['entries'][0])),lambda v:[e.update(visible=False) for e in v['entries']],lambda v:v['entries'][0].update(label='W'*40),lambda v:v['entries'][0].update(description='a\nb\nc'),lambda v:v['entries'][0].update(action='script')]:
            value=menus.default();mutate(value)
            with self.assertRaises(ValueError):menus.validate(value,glyphs)
    def test_shared_transaction_and_reload(self):
        fixture=transactions.ContentTransactionTests();fixture.setUp()
        try:
            before=authoring.read()['revision'];value=menus.default();value['enabled']=True;value['entries'].reverse();value['entries'][-1]['visible']=False
            operations=[dict(action='put',table='ui_scenes',id='start_menu',value=value)]
            plan=authoring.plan(operations)
            self.assertEqual(plan['revision'],before)
            authoring.save(dict(operations=operations),before)
            self.assertEqual(authoring.record_template('ui_scenes','start_menu','start_menu'),value)
            self.assertIn('bag',authoring.schema()['ui_start_menu']['actions'])
        finally:fixture.tearDown()

if __name__=='__main__':unittest.main()
