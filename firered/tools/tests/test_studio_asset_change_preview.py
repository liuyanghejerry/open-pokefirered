import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_authoring as a
import studio_assets
import studio_ui
import test_studio_authoring_transactions as fixture


class AssetChangePreview(unittest.TestCase):
    setUp = fixture.ContentTransactionTests.setUp
    tearDown = fixture.ContentTransactionTests.tearDown

    def bundle(self):
        return dict(version=1, id='delete-preview-art', name='Art',
                    palette=['#000000', '#ff8800']+['#ffffff']*14,
                    tiles=[], metatiles=[], prefabs=[],
                    sprites=[dict(id='logo', name='Logo', width=16, height=16,
                                  frames=[[1]*256], fps=6)])

    def test_new_preview_is_read_only_and_preserves_inputs(self):
        bundle = self.bundle()
        before = copy.deepcopy(bundle)
        revision = a.read()['revision']
        self.assertTrue(a.preview_asset_change(bundle, 'new')['valid'])
        self.assertEqual(bundle, before)
        self.assertEqual(a.read()['revision'], revision)
        with self.assertRaises(FileExistsError):
            a.preview_asset_change(bundle, 'stale')
        with self.assertRaisesRegex(ValueError, '同一草稿'):
            a.preview_asset_change(bundle, 'new', [dict(action='create', table='assets', id=bundle['id'], value=bundle)])

    def test_saved_and_pending_title_references(self):
        bundle = self.bundle()
        a.save(dict(operations=[dict(action='create', table='assets', id=bundle['id'], value=bundle)]), a.read()['revision'])
        revision = studio_assets.read(self.root, bundle['id'])['revision']
        removed = copy.deepcopy(bundle)
        removed['sprites'] = []
        title = studio_ui.default()
        title['layers'].append(dict(kind='image', x=10, y=80, asset=bundle['id'], sprite='logo', frame=0, scale=1))
        op = dict(action='put', table='ui_scenes', id='title', value=title)
        # A not-yet-saved scene must already protect its referenced sprite.
        with self.assertRaisesRegex(ValueError, '引用未知图片'):
            a.preview_asset_change(removed, revision, [op])
        a.save(dict(operations=[op]), a.read()['revision'])
        before = studio_assets.path(self.root).read_bytes()
        with self.assertRaisesRegex(ValueError, '引用未知图片'):
            a.preview_asset_change(removed, revision)
        # Explicitly removing that reference in the project draft allows it.
        clean = dict(op, value=studio_ui.default())
        self.assertTrue(a.preview_asset_change(removed, revision, [clean])['valid'])
        self.assertEqual(studio_assets.path(self.root).read_bytes(), before)

    def test_tileset_clone_and_delete_transaction(self):
        bundle = self.bundle()
        bundle['sprites'][0]['npc_graphics'] = 'OBJ_EVENT_GFX_STUDIO_COPY_TEST'
        bundle['sprites'][0]['frames'] *= 3
        create = dict(action='create', table='assets', id=bundle['id'], value=bundle)
        clone = dict(action='clone', table='assets', id='art-copy', source=bundle['id'], name='Copy')
        before = copy.deepcopy([create, clone])
        a.save(dict(operations=[create, clone]), a.read()['revision'])
        self.assertEqual([create, clone], before)
        copied = studio_assets.read(self.root, 'art-copy')['value']
        self.assertNotIn('npc_graphics', copied['sprites'][0])
        self.assertEqual(copied['sprites'][0]['frames'], bundle['sprites'][0]['frames'])
        title = studio_ui.default()
        title['layers'].append(dict(kind='image', x=10, y=80, asset='art-copy', sprite='logo', frame=0, scale=1))
        a.save(dict(operations=[dict(action='put', table='ui_scenes', id='title', value=title)]), a.read()['revision'])
        delete = dict(action='delete', table='assets', id='art-copy')
        revision = a.read()['revision']
        with self.assertRaisesRegex(ValueError, '引用未知图片'):
            a.plan([delete])
        self.assertEqual(a.read()['revision'], revision)
        # Final-state validation permits explicitly clearing a reference after deletion.
        a.save(dict(operations=[delete, dict(action='put', table='ui_scenes', id='title', value=studio_ui.default())]), revision)
        self.assertNotIn('art-copy', [v['id'] for v in studio_assets.library(self.root)['tilesets']])
        with self.assertRaisesRegex(ValueError, '不存在'):
            a.plan([delete])
        with self.assertRaisesRegex(ValueError, '不存在'):
            a.plan([dict(clone, source='missing')])

    def test_ai_clone_projection_freezes_each_snapshot(self):
        bundle = self.bundle()
        source = dict(action='create', table='assets', id=bundle['id'], value=bundle)
        copied = dict(action='clone', table='assets', id='ai-copy', source=bundle['id'])
        modified = copy.deepcopy(bundle)
        modified['sprites'][0]['frames'][0] = [2]*256
        later = dict(action='put', table='assets', id=bundle['id'], value=modified)
        chained = dict(action='clone', table='assets', id='ai-chain', source='ai-copy')
        ops = [source, copied, later, chained]
        before = copy.deepcopy(ops)
        projected = fixture.ContentTransactionTests.preview(self, ops)['drafts'][0]
        self.assertEqual(ops, before)
        result = projected['value']['operations']
        self.assertEqual(result[1]['action'], 'create')
        self.assertEqual(result[3]['action'], 'create')
        self.assertEqual(result[1]['value']['sprites'][0]['frames'][0], [1]*256)
        self.assertEqual(result[3]['value']['sprites'][0]['frames'][0], [1]*256)
        original = a.plan(ops)['writes']
        normalized = a.plan(result)['writes']
        self.assertEqual(original, normalized)
        self.assertEqual(studio_assets.library(self.root)['tilesets'], [])


if __name__ == '__main__':
    unittest.main()
