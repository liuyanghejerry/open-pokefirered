import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import unittest
import studio_authoring as a
import studio_trainers as trainers
import test_studio_authoring_transactions as transactions

class TrainerReferences(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown
    id='TRAINER_STUDIO_REFERENCE_COACH'
    def create(self):return dict(action='clone',table='trainers',id=self.id,template='TRAINER_YOUNGSTER_BEN')
    def test_bare_npc_derived_flags_and_numeric_operands(self):
        state=a.plan([self.create()],with_state=True)['state'];index=len(state['tables']['trainers'])-1
        state['events']['PalletTown']['objects'].append(dict(trainer_id=self.id[8:],flag='hidden:FLAG_DEFEATED_REFERENCE_COACH'))
        state['tables']['scripts']['Studio_TrainerRefs']={'stmts':{'entry':[['settrainerflag',[hex(index)]],['checkflag',['FLAG_DEFEATED_COACH']],['setvar',['VAR_0x8000',str(index)]]]}}
        refs=a.references(state,self.id)
        self.assertTrue(any(r.get('table')=='events' and r['path'][-1]=='trainer_id' for r in refs))
        self.assertTrue(any(r.get('table')=='events' and r['path'][-1]=='flag' for r in refs))
        numeric=[r for r in refs if r.get('kind')=='trainer_numeric']
        self.assertEqual(numeric,[dict(table='scripts',id='Studio_TrainerRefs',path=['stmts','entry',0,1,0],kind='trainer_numeric')])
        self.assertTrue(any(r.get('id')=='Studio_TrainerRefs' and r['path']==['stmts','entry',1,1,0] for r in refs))
    def test_draft_query_and_saved_alias_external_reference(self):
        script={'runnable':True,'gap':None,'stmts':{'Studio_DraftCoach':[['trainerbattle_single',[self.id,'Studio_DraftText','Studio_DraftText']],['end',[]]]}}
        ops=[self.create(),dict(action='create',table='texts',id='Studio_DraftText',value='Hello$'),dict(action='create',table='scripts',id='Studio_DraftCoach',value=script)]
        report=a.reference_report(self.id,ops)
        self.assertTrue(report['includes_draft']);self.assertTrue(any(r.get('id')=='Studio_DraftCoach' for r in report['references']))
        self.assertFalse(trainers.path(self.root).exists())
        a.save(dict(operations=ops),a.read()['revision']);new='TRAINER_STUDIO_REFERENCE_FINAL'
        a.save(dict(operations=[dict(action='rename',table='trainers',id=self.id,new_id=new)]),a.read()['revision'])
        source=self.root/'assets/extra-trainer.json';source.write_text(json.dumps({'condition':'hidden:FLAG_DEFEATED_REFERENCE_COACH'}))
        refs=a.reference_report(new)['references']
        self.assertTrue(any(r.get('source')=='assets/extra-trainer.json' and r['path']==['condition'] for r in refs))
    def test_external_derived_condition_blocks_rename(self):
        a.save(dict(operations=[self.create()]),a.read()['revision'])
        source=self.root/'assets/extra-trainer.json';source.write_text(json.dumps({'condition':'FLAG_DEFEATED_REFERENCE_COACH'}))
        before=(self.root/'assets/trainers.json').read_bytes()
        with self.assertRaisesRegex(ValueError,'外部资源'):a.plan([dict(action='rename',table='trainers',id=self.id,new_id='TRAINER_STUDIO_REFERENCE_NEW')])
        self.assertEqual((self.root/'assets/trainers.json').read_bytes(),before)

if __name__=='__main__':unittest.main()
