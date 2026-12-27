import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import unittest
from pathlib import Path
from unittest.mock import patch
import studio_authoring as a
import firered_studio as studio
import studio_trainers as trainers
import test_studio_authoring_transactions as transactions

class TrainerDelete(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown
    id='TRAINER_STUDIO_REMOVE_COACH'
    def save(self,ops):return a.save(dict(operations=ops),a.read()['revision'])
    def create(self):return dict(action='clone',table='trainers',id=self.id,template='TRAINER_YOUNGSTER_BEN')
    def delete(self,policy='forget'):return dict(action='delete',table='trainers',id=self.id,save_policy=policy)
    def test_retains_slot_hides_template_and_prevents_revival(self):
        count=len(a.snapshot()['tables']['trainers']);self.save([self.create()])
        before=(self.root/'assets/trainers.json').read_bytes()
        with self.assertRaisesRegex(ValueError,'forget'):self.save([self.delete(None)])
        self.assertEqual((self.root/'assets/trainers.json').read_bytes(),before)
        self.save([self.delete()]);s=a.snapshot();meta=s['docs'][trainers.path(self.root)]
        self.assertEqual(s['tables']['trainers'][count],trainers.tombstone(self.id[8:]));self.assertEqual(meta['retired'][self.id[8:]],dict(index=count,save_policy='forget'))
        self.assertNotIn(self.id,[r['id'] for r in a.schema(preview=False)['templates']['trainers']])
        self.assertNotIn(str(count),[r['id'] for r in studio.records('trainers')])
        with self.assertRaisesRegex(ValueError,'旧存档'):self.save([self.create()])
        with self.assertRaisesRegex(ValueError,'已删除'):a.record_template('trainers',self.id,'TRAINER_STUDIO_COPY')
        with self.assertRaisesRegex(ValueError,'不可编辑'):trainers.validate_standalone(self.root,'trainers',s['tables']['trainers'][count])
        self.save([dict(action='clone',table='trainers',id='TRAINER_STUDIO_AFTER_REMOVE',template='TRAINER_YOUNGSTER_BEN')])
        self.assertEqual(a.snapshot()['tables']['trainers'][count+1]['id'],'STUDIO_AFTER_REMOVE')
    def test_requires_reference_cleanup_in_same_transaction(self):
        script=dict(gap=None,runnable=True,stmts={'Studio_DeleteCoach':[['trainerbattle_single',[self.id,'Studio_DeleteText','Studio_DeleteText']],['end',[]]]})
        self.save([self.create(),dict(action='create',table='texts',id='Studio_DeleteText',value='Battle?$'),dict(action='create',table='scripts',id='Studio_DeleteCoach',value=script)])
        with self.assertRaisesRegex(ValueError,'引用'):self.save([self.delete()])
        script['stmts']['Studio_DeleteCoach']=[['end',[]]]
        self.save([self.delete(),dict(action='put',table='scripts',id='Studio_DeleteCoach',value=script)])
        script['stmts']['Studio_DeleteCoach']=[['settrainerflag',[self.id]],['end',[]]]
        with self.assertRaisesRegex(ValueError,'已迁移'):trainers.validate_standalone(self.root,'scripts',script)
    def test_failed_write_restores_roster_and_identity_metadata(self):
        self.save([self.create()]);paths=(self.root/'assets/trainers.json',trainers.path(self.root));before={p:p.read_bytes() for p in paths}
        replace=Path.replace
        def fail(source,target):
            if target==paths[0]:raise OSError('delete write failure')
            return replace(source,target)
        with patch.object(Path,'replace',fail):
            with self.assertRaisesRegex(OSError,'delete write failure'):self.save([self.delete()])
        for p,raw in before.items():self.assertEqual(p.read_bytes(),raw)

    def test_aliases_numeric_and_derived_flags_are_protected(self):
        self.save([self.create()]);state=a.snapshot();index=len(state['tables']['trainers'])-1
        for command,arg in [('settrainerflag',str(index)),('checkflag','FLAG_DEFEATED_REMOVE_COACH')]:
            state=a.snapshot();state['tables']['scripts']['Studio_Indirect']={'stmts':{'Studio_Indirect':[[command,[arg]]]}}
            with self.assertRaisesRegex(ValueError,'引用'):trainers.delete(self.root,state,self.id,'forget')
        new='TRAINER_STUDIO_REMOVE_RENAMED';self.save([dict(action='rename',table='trainers',id=self.id,new_id=new)])
        self.save([dict(action='delete',table='trainers',id=new,save_policy='forget')])
        meta=a.snapshot()['docs'][trainers.path(self.root)];self.assertEqual(meta['aliases'][self.id[8:]],new[8:]);self.assertIn(new[8:],meta['retired'])
        with self.assertRaisesRegex(ValueError,'已登记'):self.save([dict(action='delete',table='trainers',id='TRAINER_YOUNGSTER_BEN',save_policy='forget')])

if __name__=='__main__':unittest.main()
