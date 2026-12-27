import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,unittest,shutil
from unittest.mock import patch
import test_studio_item_art as fixture
import studio_assets
import studio_content_tools as content
import firered_studio as studio

class AssetRemovalBatchTests(unittest.TestCase):
    def setUp(self):
        fixture.ItemArtTests.setUp(self)
        target=self.root/'assets/text';source=target.resolve();target.unlink();shutil.copytree(source,target)
    tearDown=fixture.ItemArtTests.tearDown
    def plan(self):return dict(operations=[dict(tool='record.remove',target='assets:'+self.bundle['id'],args_json='{}')])
    def test_preview_save_and_revision(self):
        studio_assets.save(self.root,self.bundle,'new');before=studio_assets.path(self.root).read_bytes()
        proposal=content.preview(self.plan());self.assertEqual(studio_assets.path(self.root).read_bytes(),before)
        content.save_batch(proposal['drafts']);self.assertFalse(any(b['id']==self.bundle['id'] for b in studio_assets.library(self.root)['tilesets']))
        with self.assertRaises(FileExistsError):content.save_batch(proposal['drafts'])
    def test_late_failure_restores_deleted_bundle(self):
        studio_assets.save(self.root,self.bundle,'new')
        plan=self.plan();plan['operations'].append(dict(tool='text.create',target='RemovalRollbackText',args_json=json.dumps(dict(value='test$'))))
        proposal=content.preview(plan);before=studio_assets.path(self.root).read_bytes()
        remove=studio.studio_record_removal.save
        def fail(*args,**kwargs):
            remove(*args,**kwargs);raise OSError('late deletion failure')
        with patch.object(studio.studio_record_removal,'save',side_effect=fail):
            with self.assertRaises(OSError):content.save_batch(proposal['drafts'])
        self.assertEqual(studio_assets.path(self.root).read_bytes(),before)
    def test_unbind_and_remove_in_one_batch(self):
        content.save_batch(content.preview(fixture.ItemArtTests.plan(self))['drafts'])
        original=studio.read_record('items','POTION')['value']['icon']
        plan=self.plan();plan['operations'].append(dict(tool='record.patch',target='items:ART_POTION',args_json=json.dumps(dict(path=['icon'],value=original))))
        before=studio_assets.path(self.root).read_bytes();proposal=content.preview(plan)
        self.assertEqual(studio_assets.path(self.root).read_bytes(),before)
        content.save_batch(proposal['drafts'])
        self.assertEqual(studio.read_record('items','ART_POTION')['value']['icon'],original)
        self.assertFalse(any(b['id']==self.bundle['id'] for b in studio_assets.library(self.root)['tilesets']))
    def test_incomplete_unbind_still_rejected(self):
        content.save_batch(content.preview(fixture.ItemArtTests.plan(self))['drafts'])
        plan=self.plan();plan['operations'].append(dict(tool='record.patch',target='items:ART_POTION',args_json=json.dumps(dict(path=['price'],value=100))))
        with self.assertRaisesRegex(ValueError,'仍被引用'):content.preview(plan)
    def test_failed_batch_restores_binding_and_asset(self):
        content.save_batch(content.preview(fixture.ItemArtTests.plan(self))['drafts'])
        plan=self.plan();plan['operations'].append(dict(tool='record.patch',target='items:ART_POTION',args_json=json.dumps(dict(path=['icon'],value=studio.read_record('items','POTION')['value']['icon']))))
        proposal=content.preview(plan);paths=[self.root/'assets/items.json',self.root/'assets/item_icons.json',studio_assets.path(self.root)];before={p:p.read_bytes() for p in paths}
        remove=studio.studio_record_removal.studio_asset_removal.remove
        def fail(*args,**kwargs):remove(*args,**kwargs);raise OSError('after removal')
        with patch.object(studio.studio_record_removal.studio_asset_removal,'remove',side_effect=fail):
            with self.assertRaises(OSError):content.save_batch(proposal['drafts'])
        self.assertEqual({p:p.read_bytes() for p in paths},before)
    def test_bound_asset_is_rejected(self):
        content.save_batch(content.preview(fixture.ItemArtTests.plan(self))['drafts'])
        record=content.read_target('assets',self.bundle['id'])
        self.assertTrue(any('item_icons.json' in ref for ref in record['references']))
        self.assertIn('unsaved drafts excluded',record['references_scope'])
        with self.assertRaisesRegex(ValueError,'仍被引用'):content.preview(self.plan())

if __name__=='__main__':unittest.main()
