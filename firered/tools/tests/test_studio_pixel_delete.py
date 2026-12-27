import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
import test_studio_item_art as fixture
import studio_assets,studio_content_tools as content
class PixelDeleteTests(unittest.TestCase):
    setUp=fixture.ItemArtTests.setUp
    tearDown=fixture.ItemArtTests.tearDown
    def preview(self,tool,**args):return content.preview(dict(operations=[dict(tool=tool,target=self.bundle['id'],args_json=json.dumps(args))]))
    def test_frame_removal_order_and_last_frame(self):
        self.bundle['sprites'][0]['frames']=[[1]*576,[2]*576,[3]*576];studio_assets.save(self.root,self.bundle,'new')
        proposal=self.preview('assets.remove-frame',sprite='icon',frame=1)
        self.assertEqual(len(studio_assets.read(self.root,self.bundle['id'])['value']['sprites'][0]['frames']),3)
        self.assertEqual([f[0] for f in proposal['drafts'][0]['value']['sprites'][0]['frames']],[1,3]);content.save_batch(proposal['drafts'])
        content.save_batch(self.preview('assets.remove-frame',sprite='icon',frame=1)['drafts'])
        with self.assertRaisesRegex(ValueError,'至少保留'):self.preview('assets.remove-frame',sprite='icon',frame=0)
    def test_dependency_guard_and_remove(self):
        self.bundle.update(tiles=[dict(id='t',name='Tile',pixels=[1]*64)],metatiles=[dict(id='m',name='Meta',tiles=[dict(tile='t')]+[None]*7)],prefabs=[dict(id='p',name='House',width=1,height=1,cells=['m'])]);studio_assets.save(self.root,self.bundle,'new')
        for kind,identity in [('tiles','t'),('metatiles','m')]:
            with self.assertRaisesRegex(ValueError,'组合使用'):self.preview('assets.remove-item',kind=kind,id=identity)
        for kind,identity in [('prefabs','p'),('metatiles','m'),('tiles','t'),('sprites','icon')]:content.save_batch(self.preview('assets.remove-item',kind=kind,id=identity)['drafts'])
        saved=studio_assets.read(self.root,self.bundle['id'])['value'];self.assertTrue(all(saved[k]==[] for k in ('tiles','metatiles','prefabs','sprites')))
    def test_bound_sprite_cannot_be_saved_removed(self):
        content.save_batch(content.preview(fixture.ItemArtTests.plan(self))['drafts']);before=studio_assets.path(self.root).read_bytes();proposal=self.preview('assets.remove-item',kind='sprites',id='icon')
        with self.assertRaisesRegex(ValueError,'道具使用'):content.save_batch(proposal['drafts'])
        self.assertEqual(studio_assets.path(self.root).read_bytes(),before)
if __name__=='__main__':unittest.main()
