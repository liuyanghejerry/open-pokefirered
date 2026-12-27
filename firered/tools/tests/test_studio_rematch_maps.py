import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
from pathlib import Path
from unittest.mock import patch
import studio_authoring as a
import test_studio_authoring_transactions as fixtures

class RematchMaps(unittest.TestCase):
    setUp=fixtures.ContentTransactionTests.setUp
    tearDown=fixtures.ContentTransactionTests.tearDown
    old='Studio_Rematch_Map_Source'
    new='Studio_Rematch_Map_Target'
    def create(self):return dict(action='create',table='maps',id=self.old,value=dict(template_map='PalletTown',width=8,height=8,fill=0x3001))
    def chain(self,map):return dict(action='put',table='rematches',id='YOUNGSTER_BEN',value=dict(map=map,stages=['YOUNGSTER_BEN','YOUNGSTER_BEN_2']))
    def rename(self):return dict(action='rename',table='maps',id=self.old,new_id=self.new)
    def save(self,ops):return a.save(dict(operations=ops),a.read()['revision'])
    def test_rename_projection_save_and_old_reference_protection(self):
        ops=[self.create(),self.chain(self.old),self.rename()]
        row=a.projected_record('rematches','YOUNGSTER_BEN',ops)['value']
        self.assertEqual(row['map'],self.new)
        self.assertEqual(a.projected_events_preview(ops,[self.new])['rematches']['YOUNGSTER_BEN'],row)
        self.save(ops);self.assertEqual(a.snapshot()['tables']['rematches']['YOUNGSTER_BEN'],row)
        with self.assertRaisesRegex(ValueError,'地图不存在'):a.plan([self.chain(self.old)])
        loaded=a.studio.read_record('rematches','YOUNGSTER_BEN')
        with self.assertRaisesRegex(ValueError,'地图不存在'):a.studio.save_record('rematches','YOUNGSTER_BEN',self.chain(self.old)['value'],loaded['revision'])
        self.save([dict(action='rename',table='maps',id=self.new,new_id='Studio_Rematch_Map_Final')])
        self.assertEqual(a.snapshot()['tables']['rematches']['YOUNGSTER_BEN']['map'],'Studio_Rematch_Map_Final')
    def test_delete_requires_explicit_chain_relocation_and_rollback(self):
        self.save([self.create(),self.chain(self.old)])
        files=[self.root/'assets/editor/map-layouts.json',self.root/'assets/rematches.json'];before={p:p.read_bytes() for p in files}
        replace=Path.replace
        def fail(source,target):
            if target==self.root/'assets/rematches.json':raise OSError('rematch map write failure')
            return replace(source,target)
        with patch.object(Path,'replace',fail),self.assertRaisesRegex(OSError,'rematch map write failure'):self.save([self.rename()])
        for p,raw in before.items():self.assertEqual(p.read_bytes(),raw)
        delete=dict(action='delete',table='maps',id=self.old,fallback=dict(map='PalletTown',x=8,y=9))
        with self.assertRaisesRegex(ValueError,'rematches'):a.plan([delete])
        self.save([self.chain('ROUTE3'),delete])
        state=a.snapshot();self.assertNotIn(self.old,state['registry']);self.assertEqual(state['tables']['rematches']['YOUNGSTER_BEN']['map'],'ROUTE3')

if __name__=='__main__':unittest.main()
