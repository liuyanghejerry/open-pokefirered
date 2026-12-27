import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_map_shift as shift

class MapShiftTests(unittest.TestCase):
    def test_wrap_preserves_raw_attributes_and_sentinels(self):
        value=dict(width=3,height=2,blocks=[0x3001,0x6c01,0x1001,0x2001,0x4001,0x5001])
        events=dict(objects=[dict(local_id='A',object_id=4,x=2,y=1),dict(local_id='OFF',x=-1,y=99)],warps=[dict(x=0,y=0,dest_map_name='B',dest_warp_id=3)],retired_objects=[dict(local_id='OLD',object_id=2)])
        before=copy.deepcopy((value,events));moved,spots=shift.shift(value,events,dict(dx=1,dy=-1))
        self.assertEqual(moved['blocks'],[0x5001,0x2001,0x4001,0x1001,0x3001,0x6c01])
        self.assertEqual((spots['objects'][0]['x'],spots['objects'][0]['y']),(0,0));self.assertEqual(spots['objects'][1],events['objects'][1]);self.assertEqual(spots['warps'][0]['dest_warp_id'],3)
        self.assertEqual((value,events),before)
        self.assertEqual(shift.shift(moved,spots,dict(dx=-1,dy=1)),before)
    def test_invalid_offset_and_fixed_source_rejected(self):
        for args in (dict(dx=True,dy=0),dict(dx=1.5,dy=0),dict(dx=10001,dy=0),dict(dx=1),dict(dx=1,dy=1,other=True)):
            with self.assertRaises(ValueError):shift.offsets(args,3,2)
        with self.assertRaises(ValueError):shift.shift(dict(source_document={'id':'fixed'}),{},dict(dx=1,dy=1))

if __name__=='__main__':unittest.main()
