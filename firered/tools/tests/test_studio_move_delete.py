import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
from pathlib import Path
from unittest.mock import patch
import unittest
import studio_authoring as a
import firered_studio as studio
import studio_moves
from test_studio_authoring_transactions import ContentTransactionTests

class MoveDelete(unittest.TestCase):
    setUp=ContentTransactionTests.setUp
    tearDown=ContentTransactionTests.tearDown
    name='STUDIO_DELETE_MOVE'
    def create(self,name=None):
        name=name or self.name
        return dict(action='create',table='moves',id=name,value=a.record_template('moves','EMBER',name))
    def delete(self):return dict(action='delete',table='moves',id=self.name,save_policy='forget')
    def save(self,ops):return a.save(dict(operations=ops),a.read()['revision'])
    def test_delete_retains_slots_aliases_and_requires_reference_cleanup(self):
        self.save([self.create('STUDIO_MOVE_PREVIOUS_FIXTURE'),dict(action='rename',table='moves',id='STUDIO_MOVE_PREVIOUS_FIXTURE',new_id=self.name),self.create('STUDIO_MOVE_LATER_FIXTURE')])
        rows=copy.deepcopy(studio.table_root('moves')[3]);index=len(rows)-2
        script='Studio_Delete_Reference';record=dict(runnable=True,gap=None,stmts={script:[['setmonmove',['0','0','MOVE_'+self.name]],['end',[]]]})
        self.save([dict(action='create',table='scripts',id=script,value=record)])
        with self.assertRaisesRegex(ValueError,'仍被引用'):a.plan([self.delete()])
        revision=a.read()['revision'];plan=a.plan([self.delete(),dict(action='delete',table='scripts',id=script)],with_state=True);self.assertEqual(a.read()['revision'],revision)
        state=plan['state'];self.assertEqual(state['tables']['moves'][index],studio_moves.tombstone(self.name));self.assertEqual(state['tables']['moves'][index+1],rows[index+1])
        self.save([self.delete(),dict(action='delete',table='scripts',id=script)])
        doc=json.loads((self.root/'assets/move_anims.json').read_text());self.assertEqual(doc['retired'][self.name]['index'],index);self.assertEqual(doc['aliases']['STUDIO_MOVE_PREVIOUS_FIXTURE'],self.name)
        with self.assertRaises(ValueError):self.save([self.create()])
        with self.assertRaisesRegex(ValueError,'仍被引用'):self.save([dict(action='create',table='scripts',id=script,value=record)])
        self.save([self.create('STUDIO_NEXT_MOVE')]);self.assertEqual(studio.table_root('moves')[3][-1]['name'],'STUDIO_NEXT_MOVE')
    def test_deleted_moves_hidden_and_standalone_script_protected(self):
        self.save([self.create()]);index=len(studio.table_root('moves')[3])-1
        script='Studio_Retired_Move_Single';record=dict(runnable=True,gap=None,stmts={script:[['setmonmove',['0','0','MOVE_TACKLE']],['end',[]]]})
        self.save([dict(action='create',table='scripts',id=script,value=record),self.delete()])
        self.assertNotIn(str(index),[r['id'] for r in studio.records('moves')])
        schema=a.schema(preview=False);self.assertNotIn(self.name,schema['moves']);self.assertNotIn(self.name,schema['move_options']['animations'])
        self.assertNotIn(self.name,[r['id'] for r in schema['templates']['moves']])
        self.assertNotIn(self.name,studio.field_choices()['moves'])
        for token in ('MOVE_'+self.name,str(index)):
            entry=studio.read_record('scripts',script);entry['value']['stmts'][script][0][1][2]=token
            with self.subTest(token=token),self.assertRaisesRegex(ValueError,'已删除'):studio.save_record('scripts',script,entry['value'],entry['revision'])
        entry=studio.read_record('moves',str(index))
        with self.assertRaisesRegex(ValueError,'已删除'):studio.save_record('moves',str(index),entry['value'],entry['revision'])
        with self.assertRaisesRegex(ValueError,'已删除'):a.record_template('moves',self.name,'STUDIO_RETIRED_COPY')

    def test_learning_teaching_and_animation_dependencies_block_deletion(self):
        self.save([self.create()])
        mon=a.record_template('pokemon','PIDGEY','STUDIO_DELETE_LEARNER');mon['learnset']=[[1,self.name]]
        item=a.record_template('items','POTION','STUDIO_DELETE_BOOK');item['studio_effect']=dict(kind='teach',move_name=self.name,all_species=True,species=[],consume=True)
        move=a.record_template('moves','EMBER','STUDIO_DELETE_ANIMATION');move['animation_source']=self.name
        for op in [dict(action='create',table='pokemon',id='STUDIO_DELETE_LEARNER',value=mon),dict(action='create',table='items',id=item['name'],value=item),dict(action='create',table='moves',id=move['name'],value=move)]:
            before=a.read()['revision']
            with self.subTest(table=op['table']),self.assertRaisesRegex(ValueError,'仍被引用'):a.plan([op,self.delete()])
            self.assertEqual(a.read()['revision'],before)

    def test_policy_native_numeric_references_and_rollback(self):
        self.save([self.create()]);index=len(studio.table_root('moves')[3])-1
        for operation in (dict(action='delete',table='moves',id=self.name),dict(self.delete(),id='EMBER')):
            with self.assertRaises(ValueError):a.plan([operation])
        script='Studio_Numeric_Move';self.save([dict(action='create',table='scripts',id=script,value=dict(runnable=True,gap=None,stmts={script:[['setmonmove',['0','0',str(index)]],['end',[]]]}))])
        with self.assertRaisesRegex(ValueError,'数字编号'):a.plan([self.delete()])
        self.save([dict(action='delete',table='scripts',id=script)])
        before={p:p.read_bytes() for p in (self.root/'assets').rglob('*.json')};replace=Path.replace;calls=0
        def fail(path,target):
            nonlocal calls
            calls+=1
            if calls==2:raise OSError('retirement failed')
            return replace(path,target)
        with patch.object(Path,'replace',fail),self.assertRaisesRegex(OSError,'retirement failed'):self.save([self.delete()])
        self.assertEqual({p:p.read_bytes() for p in before},before)

if __name__=='__main__':unittest.main()
