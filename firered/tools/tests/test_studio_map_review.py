import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_authoring as authoring
import studio_map_review as review

class MapReviewTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):cls.state=authoring.snapshot()

    def test_deleted_map_and_unchanged_map(self):
        before=self.state;after={**before,'registry':dict(before['registry'])};after['registry'].pop('PalletTown')
        result=review.reviews(before,after,[dict(table='maps',id='PalletTown',action='delete')])
        self.assertEqual(len(result),1);self.assertIsNone(result[0]['after']);self.assertIsNotNone(result[0]['before'])
        self.assertEqual(review.reviews(before,before,[dict(table='maps',id='PalletTown',action='put')]),[])
        self.assertIn('PalletTown',before['registry'])

    def test_pending_npc_position_changes_image(self):
        before=self.state;after={**before,'events':dict(before['events'])};after['events']['PalletTown']=copy.deepcopy(before['events']['PalletTown'])
        npc=after['events']['PalletTown']['objects'][0];npc.update(x=4,y=4)
        result=review.reviews(before,after,[dict(table='events',id='PalletTown',action='put')])
        self.assertNotEqual(result[0]['before']['image'],result[0]['after']['image'])
        self.assertNotEqual(before['events']['PalletTown']['objects'][0],npc)

    def test_large_map_labels_downsampling(self):
        before=self.state;name='Studio_Image_Size'
        after=authoring.plan([dict(table='maps',action='create',id=name,value=dict(template_map='PalletTown',width=50,height=10,fill=0x3001))],with_state=True)['state']
        result=review.reviews(before,after,[dict(table='maps',action='create',id=name)])[0]
        self.assertIsNone(result['before']);image=result['after']
        self.assertEqual((image['pixel_width'],image['pixel_height']),(640,128));self.assertTrue(image['downsampled'])
        self.assertEqual((image['width'],image['height']),(50,10))

if __name__=='__main__':unittest.main()
