import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import unittest
from pathlib import Path
from unittest.mock import patch
import studio_authoring as a
import studio_rematches
import studio_content_tools as content
import test_studio_authoring_transactions as fixtures

class Rematches(unittest.TestCase):
    setUp=fixtures.ContentTransactionTests.setUp
    tearDown=fixtures.ContentTransactionTests.tearDown
    def test_create_project_save_and_remove_chain(self):
        raw='STUDIO_REMATCH_COACH';trainer='TRAINER_'+raw
        ops=[dict(action='clone',table='trainers',id=trainer,template='TRAINER_YOUNGSTER_BEN'),dict(action='create',table='rematches',id=raw,value=dict(map='PalletTown',stages=[raw,'YOUNGSTER_BEN_2']))]
        preview=content.preview(dict(summary='再战配置',operations=[dict(tool='content.batch',target='project',args_json=json.dumps(dict(operations=ops)))]))
        self.assertTrue(preview['drafts'])
        before=(self.root/'assets/rematches.json').read_bytes()
        projected=a.projected_record('rematches',raw,ops)['value']
        self.assertEqual(projected['stages'],[raw,'YOUNGSTER_BEN_2']);self.assertEqual(before,(self.root/'assets/rematches.json').read_bytes())
        a.save({'operations':ops},a.read()['revision'])
        self.assertEqual(json.loads((self.root/'assets/rematches.json').read_text())[raw],projected)
        with self.assertRaisesRegex(ValueError,'引用'):a.plan([dict(action='delete',table='trainers',id=trainer,save_policy='forget')])
        a.save({'operations':[dict(action='delete',table='rematches',id=raw),dict(action='delete',table='trainers',id=trainer,save_policy='forget')]},a.read()['revision'])
        self.assertNotIn(raw,a.snapshot()['tables']['rematches'])
    def test_rename_base_and_stage_preserves_chains_and_rejects_old_names(self):
        old='STUDIO_REMATCH_SOURCE';stage='STUDIO_REMATCH_STAGE';new='STUDIO_REMATCH_RENAMED';final='STUDIO_REMATCH_FINAL'
        clone=lambda n:dict(action='clone',table='trainers',id='TRAINER_'+n,template='TRAINER_YOUNGSTER_BEN')
        rename=lambda x,y:dict(action='rename',table='trainers',id='TRAINER_'+x,new_id='TRAINER_'+y)
        chain=dict(map='PalletTown',stages=[old,stage,old])
        ops=[clone(old),clone(stage),dict(action='create',table='rematches',id=old,value=chain),dict(action='put',table='rematches',id='YOUNGSTER_BEN',value=dict(map='ROUTE3',stages=['YOUNGSTER_BEN',stage,old])),rename(old,new),rename(stage,final)]
        before=(self.root/'assets/rematches.json').read_bytes()
        projected=a.projected_record('rematches',new,ops)['value']
        self.assertEqual(projected,dict(map='PalletTown',stages=[new,final,new]))
        self.assertEqual((self.root/'assets/rematches.json').read_bytes(),before)
        a.save(dict(operations=ops),a.read()['revision'])
        state=a.snapshot();self.assertNotIn(old,state['tables']['rematches'])
        self.assertEqual(state['tables']['rematches'][new],projected)
        self.assertEqual(state['tables']['rematches']['YOUNGSTER_BEN']['stages'],['YOUNGSTER_BEN',final,new])
        for key,row in [(old,chain),(new,dict(map='PalletTown',stages=[new,stage]))]:
            with self.assertRaises(ValueError):a.plan([dict(action='create' if key==old else 'put',table='rematches',id=key,value=row)])
        again='STUDIO_REMATCH_AGAIN'
        files=[self.root/'assets/rematches.json',self.root/'assets/trainers.json',self.root/'assets/editor/trainers.json']
        before={p:p.read_bytes() for p in files};replace=Path.replace
        def fail(source,target):
            if target==self.root/'assets/rematches.json':raise OSError('rematch write failure')
            return replace(source,target)
        with patch.object(Path,'replace',fail),self.assertRaisesRegex(OSError,'rematch write failure'):
            a.save(dict(operations=[rename(new,again)]),a.read()['revision'])
        for p,raw in before.items():self.assertEqual(p.read_bytes(),raw)
        a.save(dict(operations=[rename(new,again)]),a.read()['revision'])
        self.assertEqual(a.snapshot()['tables']['rematches'][again]['stages'],[again,final,again])

    def test_scene_projection_includes_changed_deleted_and_renamed_chains(self):
        before=(self.root/'assets/rematches.json').read_bytes()
        self.assertEqual(a.projected_events_preview([],['Route3'])['rematches'],{})
        ops=[dict(action='delete',table='rematches',id='YOUNGSTER_CALVIN'),dict(action='clone',table='trainers',id='TRAINER_STUDIO_REMATCH_PROJECTION_SOURCE',template='TRAINER_YOUNGSTER_BEN'),dict(action='create',table='rematches',id='STUDIO_REMATCH_PROJECTION_SOURCE',value=dict(map='ROUTE3',stages=['STUDIO_REMATCH_PROJECTION_SOURCE','YOUNGSTER_BEN'])),dict(action='rename',table='trainers',id='TRAINER_STUDIO_REMATCH_PROJECTION_SOURCE',new_id='TRAINER_STUDIO_REMATCH_PROJECTION_TARGET')]
        result=a.projected_events_preview(ops,['Route3'])['rematches']
        self.assertEqual(result,{'YOUNGSTER_CALVIN':None,'STUDIO_REMATCH_PROJECTION_TARGET':dict(map='ROUTE3',stages=['STUDIO_REMATCH_PROJECTION_TARGET','YOUNGSTER_BEN'])})
        self.assertEqual((self.root/'assets/rematches.json').read_bytes(),before)

    def test_rematch_script_validation_and_rename(self):
        source='STUDIO_SCRIPT_REMATCH_SOURCE';target='STUDIO_SCRIPT_REMATCH_TARGET';entry='Studio_Rematch_Authored_Script'
        statements=[['trainerbattle_rematch',['TRAINER_'+source,'Studio_Rematch_Text','Studio_Rematch_Text']],['trainerbattle_rematch_double',['TRAINER_'+source,'Studio_Rematch_Text','Studio_Rematch_Text','Studio_Rematch_Text']],['end',[]]]
        ops=[dict(action='clone',table='trainers',id='TRAINER_'+source,template='TRAINER_YOUNGSTER_BEN'),dict(action='create',table='texts',id='Studio_Rematch_Text',value='AGAIN!$'),dict(action='create',table='scripts',id=entry,value=dict(runnable=True,gap=None,stmts={entry:statements})),dict(action='rename',table='trainers',id='TRAINER_'+source,new_id='TRAINER_'+target)]
        state=a.plan(ops,with_state=True)['state'];rows=state['tables']['scripts'][entry]['stmts'][entry]
        self.assertEqual([r[1][0] for r in rows[:2]],['TRAINER_'+target]*2)
        for command,args in [('trainerbattle_rematch',[]),('trainerbattle_rematch',['TRAINER_'+target,'Missing','Studio_Rematch_Text']),('trainerbattle_rematch_double',['TRAINER_'+target,'Studio_Rematch_Text','Studio_Rematch_Text'])]:
            with self.subTest(command=command,args=args),self.assertRaises(ValueError):a.validate_script(entry,dict(runnable=True,gap=None,stmts={entry:[[command,args],['end',[]]]}),state)
        with self.assertRaisesRegex(ValueError,'已迁移'):a.validate_script(entry,dict(runnable=True,gap=None,stmts={entry:statements}),state)

    def test_invalid_and_native_chains(self):
        s=a.snapshot();row=s['tables']['rematches']['YOUNGSTER_BEN']
        for id,value in s['tables']['rematches'].items():studio_rematches.validate(self.root,s,id,value)
        for patch in ({'map':'MissingMap'},{'stages':[]},{'stages':['YOUNGSTER_CALVIN','YOUNGSTER_BEN']},{'stages':['YOUNGSTER_BEN','MISSING']},{'extra':True}):
            with self.subTest(patch=patch),self.assertRaises(ValueError):studio_rematches.validate(self.root,s,'YOUNGSTER_BEN',dict(row,**patch))
        removed=a.plan([dict(action='delete',table='rematches',id='YOUNGSTER_BEN')],with_state=True)['state']
        self.assertNotIn('YOUNGSTER_BEN',removed['tables']['rematches'])
        self.assertTrue(any(t['id']=='YOUNGSTER_BEN' for t in removed['tables']['trainers']))
        change=copy.deepcopy(row);change['stages'].append('YOUNGSTER_BEN')
        data=a.studio.read_record('rematches','YOUNGSTER_BEN')
        a.studio.save_record('rematches','YOUNGSTER_BEN',change,data['revision'])
        self.assertEqual(a.studio.read_record('rematches','YOUNGSTER_BEN')['value'],change)

if __name__=='__main__':unittest.main()
