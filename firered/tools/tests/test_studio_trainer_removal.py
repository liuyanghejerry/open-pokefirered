import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content

class TrainerRemovalTests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory();self.root=Path(self.tmp.name)
        (self.root/'crates').symlink_to(studio.ROOT/'crates');(self.root/'assets').mkdir()
        for p in (studio.ROOT/'assets').iterdir():
            if p.name in ('editor','text','scripts'):shutil.copytree(p,self.root/'assets'/p.name)
            elif p.name=='trainers.json':shutil.copy2(p,self.root/'assets'/p.name)
            else:(self.root/'assets'/p.name).symlink_to(p)
        self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
        self.start=len(studio.table_root('trainers')[3])
        content.save_batch(self.plan(*[self.op('trainer.create',name,template='0',party=[dict(species='RATTATA',level=5,moves=['TACKLE'],iv=0)]) for name in ('STUDIO_RETIRE_FIRST','STUDIO_RETIRE_LAST')])['drafts'])
    def tearDown(self):self.patch.stop();self.tmp.cleanup()
    def op(self,tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
    def plan(self,*ops):return content.preview({'operations':list(ops)})
    def test_map_script_trainer_reference_is_visible_and_protected(self):
        for filename in ('map_scripts.json','triggers.json'):
            with self.subTest(table=filename):
                path=self.root/'assets/scripts'/filename;original=path.read_bytes();doc=json.loads(original)
                doc['scripts']['Studio_Trainer_Map_Reference']={'runnable':True,'stmts':{'Studio_Trainer_Map_Reference':[['trainerbattle_single',['TRAINER_STUDIO_RETIRE_FIRST','Text_Intro','Text_Defeat']],['end',[]]]}}
                path.write_text(json.dumps(doc))
                try:
                    row=next(r for r in studio.records('trainers') if r['id']==str(self.start))
                    self.assertTrue(row['referenced'])
                    with self.assertRaisesRegex(ValueError,filename):self.plan(self.op('record.remove','trainers:STUDIO_RETIRE_FIRST'))
                finally:path.write_bytes(original)
    def test_alias_conflicts_reject_before_writing(self):
        path=self.root/'assets/trainers.json';before=path.read_bytes()
        party=[dict(species='RATTATA',level=9,moves=['TACKLE'],iv=0)]
        with self.assertRaisesRegex(ValueError,'混用编号'):
            self.plan(self.op('trainer.party',str(self.start),party=party),self.op('record.remove','trainers:STUDIO_RETIRE_FIRST'))
        numeric=content.read_target('trainers',str(self.start));symbolic=content.read_target('trainers','STUDIO_RETIRE_FIRST')
        numeric['value']['party']=party;symbolic['value']={'_studio_delete':True}
        resolved=content.preview({'operations':[self.op('record.remove','trainers:STUDIO_RETIRE_FIRST')]},{'drafts':[numeric]})
        self.assertEqual(len(resolved['drafts']),1)
        self.assertEqual(resolved['drafts'][0]['id'],str(self.start))
        self.assertEqual(resolved['drafts'][0]['before'],numeric['value'])
        self.assertEqual(resolved['drafts'][0]['value'],{'_studio_delete':True})
        with self.assertRaisesRegex(ValueError,'批次目标重复'):content.save_batch([numeric,symbolic])
        self.assertEqual(path.read_bytes(),before)
        # Either selector alone remains supported.
        content.save_batch(self.plan(self.op('trainer.party','STUDIO_RETIRE_FIRST',party=party))['drafts'])
        self.assertEqual(studio.read_record('trainers',str(self.start))['value']['party'],[{**mon,'held_item':mon.get('held_item','NONE')} for mon in party])
    def test_retirement_keeps_indices_reserves_identity_and_disappears(self):
        before=copy.deepcopy(studio.table_root('trainers')[3])
        proposal=self.plan(self.op('record.remove','trainers:STUDIO_RETIRE_FIRST'))
        self.assertEqual(studio.table_root('trainers')[3],before)
        content.save_batch(proposal['drafts']);rows=studio.table_root('trainers')[3]
        self.assertEqual(len(rows),len(before));self.assertEqual(rows[self.start+1],before[self.start+1]);self.assertTrue(rows[self.start]['studio_retired'])
        self.assertIsNone(studio.read_record('trainers',str(self.start))['value'])
        self.assertNotIn(str(self.start),{r['id'] for r in studio.records('trainers')})
        self.assertIn(str(self.start+1),{r['id'] for r in studio.records('trainers')})
        with self.assertRaises(FileExistsError):studio.create_trainer('STUDIO_RETIRE_FIRST','0')
        with self.assertRaises(ValueError):studio.save_record('trainers',str(self.start),before[self.start],studio.read_record('trainers',str(self.start))['revision'])
        content.save_batch(self.plan(self.op('trainer.create','STUDIO_RETIRE_NEW',template='0',party=before[self.start]['party']))['drafts'])
        self.assertEqual(studio.table_root('trainers')[3][-1]['id'],'STUDIO_RETIRE_NEW');self.assertEqual(len(studio.table_root('trainers')[3]),len(before)+1)
    def test_trainer_script_reference_and_same_batch_cleanup(self):
        ops=[self.op('text.create','Studio_Retire_Text',value='Battle.$'),self.op('script.trainer','Studio_Retire_Script',trainer='STUDIO_RETIRE_FIRST',intro='Studio_Retire_Text',defeat='Studio_Retire_Text',after='Studio_Retire_Text')]
        content.save_batch(self.plan(*ops)['drafts'])
        with self.assertRaisesRegex(ValueError,'objects.json'):self.plan(self.op('record.remove','trainers:'+str(self.start)))
        proposal=self.plan(self.op('record.remove','trainers:'+str(self.start)),self.op('record.remove','scripts:Studio_Retire_Script'))
        content.save_batch(proposal['drafts']);self.assertTrue(studio.table_root('trainers')[3][self.start]['studio_retired'])
        with self.assertRaisesRegex(ValueError,'训练师'):
            self.plan(self.op('script.trainer','Studio_Retire_Rebind',trainer='STUDIO_RETIRE_FIRST',intro='Studio_Retire_Text',defeat='Studio_Retire_Text',after='Studio_Retire_Text'))
        value={'runnable':True,'gap':None,'studio_flow':True,'stmts':{'Studio_Retire_Raw':[['trainerbattle_single',['TRAINER_STUDIO_RETIRE_FIRST','Studio_Retire_Text','Studio_Retire_Text']],['end',[]]]}}
        with self.assertRaisesRegex(ValueError,'已删除'):studio.save_record('scripts','Studio_Retire_Raw',value,'new')

if __name__=='__main__':unittest.main()
