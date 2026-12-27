import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_shop as shop
import studio_authoring as a
import test_studio_authoring_transactions as fixtures

class ShopPresentation(unittest.TestCase):
    setUp=fixtures.ContentTransactionTests.setUp
    tearDown=fixtures.ContentTransactionTests.tearDown
    def test_shared_transaction_roundtrip(self):
        before=copy.deepcopy(a.snapshot()['tables']['ui_scenes'])
        value=shop.default();value['enabled']=True
        value['rows']=dict(normal=4,tm=3)
        value['shop_positions']['list']=dict(x=96,y=16)
        value['colors']['panel']='#123456'
        op=dict(action='put',table='ui_scenes',id='shop',value=value)
        rev=a.read()['revision'];a.plan([op]);self.assertEqual(a.read()['revision'],rev)
        a.save({'operations':[op]},rev)
        after=a.snapshot()['tables']['ui_scenes'];self.assertEqual(after['shop'],value)
        for key in before:
            if key!='shop':self.assertEqual(after[key],before[key])
    def test_bounds_rows_and_types(self):
        base=shop.default();shop.validate(base)
        cases=[('enabled',1),('rows',dict(normal=7,tm=5)),('rows',dict(normal=6,tm=True)),('colors',{})]
        for key,value in cases:
            bad=copy.deepcopy(base);bad[key]=value
            with self.subTest(key=key,value=value),self.assertRaises(ValueError):shop.validate(bad)
        for name,pos in [('money',dict(x=177,y=8)),('description',dict(x=40,y=113)),('list',dict(x=88,y=0)),('quantity',dict(x=136,y=130)),('icon',dict(x=True,y=124))]:
            bad=copy.deepcopy(base);bad['shop_positions'][name]=pos
            with self.subTest(name=name),self.assertRaises(ValueError):shop.validate(bad)
        bad=copy.deepcopy(base);bad['rows']['normal']=2;bad['shop_positions']['list']=dict(x=88,y=112);shop.validate(bad)
        bad['rows']['normal']=6
        with self.assertRaises(ValueError):shop.validate(bad)

if __name__=='__main__':unittest.main()
