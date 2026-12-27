import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
from pathlib import Path
from unittest.mock import patch
import unittest
import firered_studio as studio
import studio_authoring as a
from test_studio_authoring_transactions import ContentTransactionTests

class MoveRename(unittest.TestCase):
    setUp=ContentTransactionTests.setUp
    tearDown=ContentTransactionTests.tearDown
    old='STUDIO_OLD_FLAME';new='STUDIO_NEW_FLAME'
    def create(self,name=None,source='EMBER'):
        name=name or self.old;value=a.record_template('moves','EMBER',name);value['animation_source']=source
        return dict(action='create',table='moves',id=name,value=value)
    def rename(self,old=None,new=None):return dict(action='rename',table='moves',id=old or self.old,new_id=new or self.new)
    def save(self,ops):return a.save(dict(operations=ops),a.read()['revision'])
    def test_references_animation_indices_and_save_aliases(self):
        before=copy.deepcopy(studio.table_root('moves')[3])
        mon=a.record_template('pokemon','PIDGEY','STUDIO_FLAME_BIRD');mon['learnset']=[[1,self.old]]
        trainer=a.record_template('trainers','TRAINER_YOUNGSTER_BEN','TRAINER_STUDIO_FLAME');trainer['party'][0]['moves']=[self.old]
        item=a.record_template('items','POTION','STUDIO_FLAME_BOOK');item['studio_effect']=dict(kind='teach',move_name=self.old,all_species=True,species=[],consume=False)
        start=copy.deepcopy(a.snapshot()['tables']['starts']['firered']);start['party']=[dict(species='PIDGEY',level=5,moves=[self.old])]
        script='Studio_Move_Rename';stmts=[['setmonmove',['0','0','MOVE_'+self.old]],['checkpartymove',[self.old]],['buffermovename',['STR_VAR_1','MOVE_'+self.old]],['setvar',['VAR_0x8005','MOVE_'+self.old]],['end',[]]]
        self.save([self.create(),self.create('STUDIO_DEPENDENT',self.old),dict(action='create',table='pokemon',id='STUDIO_FLAME_BIRD',value=mon),dict(action='create',table='trainers',id='TRAINER_STUDIO_FLAME',value=trainer),dict(action='create',table='items',id=item['name'],value=item),dict(action='put',table='starts',id='firered',value=start),dict(action='create',table='scripts',id=script,value=dict(runnable=True,gap=None,stmts={script:stmts})),dict(action='create',table='texts',id='Studio_Move_Prose',value=self.old)])
        revision=a.read()['revision'];state=a.plan([self.rename()],with_state=True)['state'];self.assertEqual(a.read()['revision'],revision)
        self.assertEqual(state['tables']['moves'][:len(before)],before);self.assertEqual(state['tables']['moves'][len(before)]['name'],self.new)
        self.assertEqual(state['tables']['pokemon']['STUDIO_FLAME_BIRD']['learnset'],[[1,self.new]])
        self.assertEqual(state['tables']['trainers'][-1]['party'][0]['moves'],[self.new])
        self.assertEqual(state['tables']['starts']['firered']['party'][0]['moves'],[self.new])
        self.assertEqual(state['tables']['items'][-1]['studio_effect']['move_name'],self.new)
        self.assertEqual(state['tables']['texts']['Studio_Move_Prose'],self.old)
        self.assertEqual(state['tables']['scripts'][script]['stmts'][script][0][1][2],'MOVE_'+self.new)
        anims=state['docs'][self.root/'assets/move_anims.json'];self.assertNotIn(self.old,anims['moves'])
        self.assertEqual(anims['moves'][self.new]['id'],len(before));self.assertEqual(anims['moves']['STUDIO_DEPENDENT']['entry'],anims['moves']['EMBER']['entry'])
        self.assertEqual(a.projected_record('moves',self.new,[self.rename()])['value']['name'],self.new)
        self.save([self.rename(),self.rename(self.new,'STUDIO_FINAL_FLAME')])
        self.assertEqual(json.loads((self.root/'assets/move_anims.json').read_text())['aliases'],{self.old:'STUDIO_FINAL_FLAME',self.new:'STUDIO_FINAL_FLAME'})
        with self.assertRaisesRegex(ValueError,'旧存档别名'):self.save([self.create()])
        row=studio.read_record('scripts',script);row['value']['stmts'][script][0][1][2]='MOVE_'+self.old
        with self.assertRaisesRegex(ValueError,'已迁移的招式'):studio.save_record('scripts',script,row['value'],row['revision'])
    def test_same_batch_animation_sources_and_invalid_migration(self):
        self.save([self.create('STUDIO_DEPENDENT',self.old),self.create(),self.rename()])
        for op in (self.rename('EMBER'),self.rename(self.new,'TACKLE'),self.rename(self.new,'bad name')):
            with self.assertRaises(ValueError):a.plan([op])
        with self.assertRaisesRegex(ValueError,'循环'):
            a.plan([self.create('STUDIO_CYCLE_A','STUDIO_CYCLE_B'),self.create('STUDIO_CYCLE_B','STUDIO_CYCLE_A')])
    def test_unknown_dependency_and_atomic_rollback(self):
        self.save([self.create()]);extra=self.root/'assets/unknown_move.json';extra.write_text(json.dumps({self.old:[]}))
        with self.assertRaisesRegex(ValueError,'外部资源'):a.plan([self.rename()])
        extra.unlink();before={p:p.read_bytes() for p in (self.root/'assets').rglob('*.json')};replace=Path.replace;calls=0
        def fail(path,target):
            nonlocal calls
            calls+=1
            if calls==2:raise OSError('move migration failure')
            return replace(path,target)
        with patch.object(Path,'replace',fail),self.assertRaisesRegex(OSError,'move migration'):self.save([self.rename()])
        self.assertEqual({p:p.read_bytes() for p in before},before)

if __name__=='__main__':unittest.main()
