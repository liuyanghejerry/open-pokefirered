import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
from types import SimpleNamespace
from unittest.mock import patch
import studio_warp_removal as removal

class WarpRemovalTests(unittest.TestCase):
    def setUp(self):
        self.studio=SimpleNamespace()
        self.events={'A':{'warps':[dict(x=x,y=2,dest_map_name='B',dest_warp_id=i) for i,x in enumerate((2,5,8))]},'B':{'warps':[dict(x=x,y=2,dest_map_name='A',dest_warp_id=i) for i,x in enumerate((2,5,8))]}}
        self.patches=[patch.object(removal,'script_references',return_value=[]),patch.object(removal,'snapshot',side_effect=lambda _:copy.deepcopy(self.events))]
        for p in self.patches:p.start()
    def tearDown(self):
        for p in reversed(self.patches):p.stop()
    def test_invalid_and_missing_replacement_leave_source_intact(self):
        old=copy.deepcopy(self.events)
        for args in (dict(index=1),dict(index=True),dict(index=-1),dict(index=1,replacement=1),dict(index=1,replacement=8)):
            with self.assertRaises(ValueError):removal.prepare(self.studio,'A',args)
        self.assertEqual(self.events,old)
    def test_new_incoming_reference_invalidates_old_proposal(self):
        args=dict(index=1,replacement=2);changes=removal.prepare(self.studio,'A',args)
        drafts=[dict(table='events',id=name,value=dict(warps=warps,**({removal.MARKER:args} if name=='A' else {}))) for name,warps in changes.items()]
        self.assertEqual(removal.validate_batch(self.studio,drafts),{'A':changes['A']})
        self.events['C']=dict(warps=[dict(x=1,y=1,dest_map_name='A',dest_warp_id=2)])
        with self.assertRaisesRegex(ValueError,'C'):removal.validate_batch(self.studio,drafts)
    def test_script_references_and_forged_group_are_rejected(self):
        with patch.object(removal,'script_references',return_value=['objects.json:Script[2]']):
            with self.assertRaisesRegex(ValueError,'Script'):removal.prepare(self.studio,'A',dict(index=1,replacement=2))
        args=dict(index=1,replacement=2);changes=removal.prepare(self.studio,'A',args)
        drafts=[dict(table='events',id='A',value=dict(warps=changes['A'],**{removal.MARKER:args}))]
        with self.assertRaises(ValueError):removal.validate_batch(self.studio,drafts)
    def test_self_references_adjust_once(self):
        self.events['A']['warps'][0].update(dest_map_name='A',dest_warp_id=2)
        result=removal.prepare(self.studio,'A',dict(index=1,replacement=2))
        self.assertEqual(result['A'][0]['dest_warp_id'],1)

if __name__=='__main__':unittest.main()
