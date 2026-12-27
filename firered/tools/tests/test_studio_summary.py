import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import firered_studio as studio
import studio_ui
import studio_summary as summary
import studio_authoring as a
import test_studio_authoring_transactions as fixtures

class SummaryStyle(unittest.TestCase):
    setUp=fixtures.ContentTransactionTests.setUp
    tearDown=fixtures.ContentTransactionTests.tearDown
    def test_shared_transaction_preserves_other_scenes_and_roundtrips(self):
        before=copy.deepcopy(a.snapshot()['tables']['ui_scenes'])
        value=summary.default(self.root);value.update(enabled=True,portrait=dict(x=16,y=24))
        value['page_titles']['info']='MON INFO';value['colors']['#FFFFFF']='#123456'
        op=dict(action='put',table='ui_scenes',id='summary',value=value)
        revision=a.read()['revision'];a.plan([op]);self.assertEqual(a.read()['revision'],revision)
        a.save({'operations':[op]},revision)
        after=a.snapshot()['tables']['ui_scenes'];self.assertEqual(after['summary'],value)
        for key in before:
            if key!='summary':self.assertEqual(after[key],before[key])
        self.assertEqual(a.record_template('ui_scenes','summary','summary'),value)
    def test_invalid_bounds_titles_and_palette_are_rejected(self):
        base=summary.default(self.root);glyphs=studio_ui.font(self.root)
        summary.validate(self.root,base,glyphs)
        for key,value in [('portrait',dict(x=True,y=24)),('portrait',dict(x=57,y=24)),('portrait',dict(x=16,y=36)),('page_titles',dict(info='W'*40,skills='SKILLS',moves='MOVES')),('page_titles',dict(info='中文',skills='SKILLS',moves='MOVES')),('colors',{}),('enabled',1)]:
            bad=copy.deepcopy(base);bad[key]=value
            with self.subTest(key=key,value=value),self.assertRaises(ValueError):summary.validate(self.root,bad,glyphs)

if __name__=='__main__':unittest.main()
