import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_pc as pc
import studio_authoring as authoring
import test_studio_authoring_transactions as fixtures


class PcPresentation(unittest.TestCase):
    setUp = fixtures.ContentTransactionTests.setUp
    tearDown = fixtures.ContentTransactionTests.tearDown

    def test_shared_transaction_roundtrip_and_preview(self):
        before = copy.deepcopy(authoring.snapshot()['tables']['ui_scenes'])
        value = pc.default(self.root)
        value.update(enabled=True, scroll_background=False,
                     box_grid=dict(x=88, y=32, dx=22, dy=22),
                     portrait=dict(x=12, y=20))
        value['colors'][next(iter(value['colors']))] = '#123456'
        op = dict(action='put', table='ui_scenes', id='pc_storage', value=value)
        revision = authoring.read()['revision']
        authoring.plan([op])
        self.assertEqual(authoring.read()['revision'], revision)
        authoring.save({'operations': [op]}, revision)
        after = authoring.snapshot()['tables']['ui_scenes']
        self.assertEqual(after['pc_storage'], value)
        for key in before:
            if key != 'pc_storage':
                self.assertEqual(after[key], before[key])
        self.assertEqual(authoring.record_template('ui_scenes', 'pc_storage', 'pc_storage'), value)

    def test_combined_bounds_and_field_types(self):
        base = pc.default(self.root)
        pc.validate(self.root, base)
        cases = [('box_grid', dict(x=100,y=28,dx=24,dy=24)),
                 ('box_grid', dict(x=84,y=40,dx=24,dy=24)),
                 ('box_grid', dict(x=True,y=28,dx=24,dy=24)),
                 ('box_grid', dict(x=84,y=28,dx=19,dy=24)),
                 ('portrait', dict(x=17,y=16)),
                 ('portrait', dict(x=8,y=25)),
                 ('portrait', dict(x=8,y=False)),
                 ('colors', {}), ('scroll_background', 1), ('enabled', 1)]
        for key, value in cases:
            bad = copy.deepcopy(base)
            bad[key] = value
            with self.subTest(key=key,value=value), self.assertRaises(ValueError):
                pc.validate(self.root, bad)
        meta = pc.schema(self.root)
        self.assertEqual(meta['columns'] * meta['rows'], 30)
        self.assertEqual(set(meta['colors']), set(base['colors']))


if __name__ == '__main__':
    unittest.main()
