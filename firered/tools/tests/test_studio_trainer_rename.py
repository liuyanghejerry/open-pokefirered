import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
from pathlib import Path
from unittest.mock import patch
import unittest
import studio_authoring as a
import studio_trainers as trainers
import test_studio_authoring_transactions as transactions

class TrainerRename(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown
    old='TRAINER_STUDIO_RENAME_COACH';new='TRAINER_STUDIO_RENAMED_COACH'
    def create(self):
        row=a.record_template('trainers','TRAINER_YOUNGSTER_BEN',self.old)
        row['name']=self.old
        return dict(action='create',table='trainers',id=self.old,value=row)
    def rename(self,old=None,new=None):return dict(action='rename',table='trainers',id=old or self.old,new_id=new or self.new)
    def save(self,ops):return a.save(dict(operations=ops),a.read()['revision'])
    def test_preserves_order_migrates_script_npc_and_flattens_aliases(self):
        rows=copy.deepcopy(a.snapshot()['tables']['trainers'])
        events=copy.deepcopy(a.snapshot()['events']['PalletTown'])
        npc=copy.deepcopy(events['objects'][0]);npc.update(local_id='STUDIO_RENAME_NPC',script='Studio_RenameCoach',trainer_id=self.old[8:],x=9,y=9);events['objects'].append(npc)
        script=dict(gap=None,runnable=True,stmts={'Studio_RenameCoach':[['trainerbattle_single',[self.old,'Studio_CoachText','Studio_CoachText']],['end',[]]]})
        ops=[self.create(),dict(action='create',table='texts',id='Studio_CoachText',value=self.old),dict(action='create',table='scripts',id='Studio_RenameCoach',value=script),dict(action='put',table='events',id='PalletTown',value=events)]
        self.save(ops);self.save([self.rename()]);s=a.snapshot()
        self.assertEqual(s['tables']['trainers'][:-1],rows)
        self.assertEqual(s['tables']['trainers'][-1]['id'],self.new[8:]);self.assertEqual(s['tables']['trainers'][-1]['name'],self.old)
        self.assertEqual(s['tables']['texts']['Studio_CoachText'],self.old)
        self.assertEqual(s['tables']['scripts']['Studio_RenameCoach']['stmts']['Studio_RenameCoach'][0][1][0],self.new)
        self.assertEqual(s['events']['PalletTown']['objects'][-1]['trainer_id'],self.new[8:])
        with self.assertRaisesRegex(ValueError,'已迁移'):
            a.plan([dict(action='put',table='scripts',id='Studio_RenameCoach',value=script)])
        for table,value in [('scripts',script),('events',events)]:
            with self.assertRaisesRegex(ValueError,'已迁移'):trainers.validate_standalone(self.root,table,value)
        final='TRAINER_STUDIO_FINAL_COACH';self.save([self.rename(self.new,final)])
        meta=a.snapshot()['docs'][trainers.path(self.root)]
        self.assertEqual(meta['aliases'],{self.old[8:]:final[8:],self.new[8:]:final[8:]})
        with self.assertRaisesRegex(ValueError,'旧存档'):self.save([self.create()])
    def test_preview_no_write_native_and_unknown_reference_rejected(self):
        before=(self.root/'assets/trainers.json').read_bytes()
        projected=a.plan([self.create(),self.rename()],with_state=True)['state']
        self.assertEqual(projected['tables']['trainers'][-1]['id'],self.new[8:])
        self.assertEqual((self.root/'assets/trainers.json').read_bytes(),before)
        self.assertFalse(trainers.path(self.root).exists())
        with self.assertRaisesRegex(ValueError,'新训练师标识'):a.plan([self.create(),self.rename(new='TRAINER_TRAINER_DUPLICATE')])
        with self.assertRaisesRegex(ValueError,'已登记'):a.plan([self.rename('TRAINER_YOUNGSTER_BEN')])
        self.save([self.create()]);unknown=self.root/'assets/unknown-trainer.json';unknown.write_text(json.dumps({'reference':self.old}))
        before=(self.root/'assets/trainers.json').read_bytes()
        with self.assertRaisesRegex(ValueError,'外部资源'):self.save([self.rename()])
        self.assertEqual((self.root/'assets/trainers.json').read_bytes(),before)
    def test_atomic_rollback_and_invalid_metadata(self):
        self.save([self.create()]);before={p:p.read_bytes() for p in (trainers.path(self.root),self.root/'assets/trainers.json')}
        replace=Path.replace
        def fail(source,target):
            if target==self.root/'assets/trainers.json':raise OSError('injected trainer write failure')
            return replace(source,target)
        with patch.object(Path,'replace',fail):
            with self.assertRaisesRegex(OSError,'injected'):self.save([self.rename()])
        for p,raw in before.items():self.assertEqual(p.read_bytes(),raw)
        state=a.snapshot();doc=state['docs'][trainers.path(self.root)]
        for aliases in ({self.old[8:]:self.old[8:]},{'STUDIO_OLD':'YOUNGSTER_BEN'},{'STUDIO_OLD':'MISSING'}):
            doc['aliases']=aliases
            with self.assertRaises(ValueError):trainers.validate(self.root,state)

if __name__=='__main__':unittest.main()
