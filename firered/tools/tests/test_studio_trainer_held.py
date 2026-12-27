import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_authoring as a
import firered_studio as studio
import test_studio_authoring_transactions as transactions

class TrainerHeld(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown
    def operations(self):
        item='STUDIO_ROSTER_CHARM'
        trainer=a.record_template('trainers','TRAINER_YOUNGSTER_BEN','TRAINER_STUDIO_HELD_ROSTER')
        trainer['party']=[dict(species='PIDGEY',level=10,iv=0,moves=['TACKLE'],held_item=item)]
        return [dict(action='create',table='trainers',id='TRAINER_STUDIO_HELD_ROSTER',value=trainer),dict(action='create',table='items',id=item,value=a.record_template('items','POTION',item))]
    def test_same_batch_saved_and_projected_then_renamed(self):
        ops=self.operations();ops.append(dict(action='rename',table='items',id='STUDIO_ROSTER_CHARM',new_id='STUDIO_ROSTER_CHARM_FINAL'))
        before=a.read()['revision'];row=a.projected_record('trainers','TRAINER_STUDIO_HELD_ROSTER',ops)['value']
        self.assertEqual(row['party'][0]['held_item'],'STUDIO_ROSTER_CHARM_FINAL');self.assertEqual(a.read()['revision'],before)
        a.save(dict(operations=ops),before)
        self.assertEqual(a.projected_record('trainers','TRAINER_STUDIO_HELD_ROSTER')['value']['party'],row['party'])
        delete=dict(action='delete',table='items',id='STUDIO_ROSTER_CHARM_FINAL',save_policy=dict(save_policy='discard',capture_ball='POKE_BALL'))
        with self.assertRaisesRegex(ValueError,'引用'):a.plan([delete])
        cleared=copy.deepcopy(row);cleared['party'][0]['held_item']=None
        a.save(dict(operations=[delete,dict(action='put',table='trainers',id='TRAINER_STUDIO_HELD_ROSTER',value=cleared)]),a.read()['revision'])
        self.assertIsNone(a.projected_record('trainers','TRAINER_STUDIO_HELD_ROSTER')['value']['party'][0]['held_item'])
    def test_invalid_held_ids_reject_without_writes(self):
        before=a.read()['revision']
        for held in (1,[],{},'', 'MISSING_ROSTER_ITEM','ITEM_POTION'):
            ops=self.operations();ops[0]['value']['party'][0]['held_item']=held
            with self.subTest(held=held),self.assertRaisesRegex(ValueError,'携带道具'):a.plan(ops)
        self.assertEqual(a.read()['revision'],before)
    def test_standalone_reference_validation(self):
        studio.validate_references({'held_item':'LEFTOVERS'})
        studio.validate_references({'held_item':None})
        for held in ('MISSING_ROSTER_ITEM',[],1):
            with self.subTest(held=held),self.assertRaisesRegex(ValueError,'携带道具'):studio.validate_references({'party':[{'held_item':held}]})

    def test_legacy_absent_and_explicit_null_are_valid(self):
        for held in ('absent',None,'LEFTOVERS'):
            ops=self.operations()
            if held=='absent':ops[0]['value']['party'][0].pop('held_item')
            else:ops[0]['value']['party'][0]['held_item']=held
            a.plan(ops)

if __name__=='__main__':unittest.main()
