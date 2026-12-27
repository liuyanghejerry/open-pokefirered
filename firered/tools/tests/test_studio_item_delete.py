import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
from pathlib import Path
from unittest.mock import patch
import unittest
import studio_authoring as a
import firered_studio as studio
import studio_items
import test_studio_authoring_transactions as transactions

class ItemDelete(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown
    name='STUDIO_DELETE_ITEM'
    def create(self,name=None):
        name=name or self.name
        return dict(action='create',table='items',id=name,value=a.record_template('items','POTION',name))
    def delete(self):return dict(action='delete',table='items',id=self.name,save_policy=dict(save_policy='discard',capture_ball='POKE_BALL'))
    def save(self,ops):return a.save(dict(operations=ops),a.read()['revision'])
    def test_delete_retains_slots_aliases_and_requires_reference_cleanup(self):
        self.save([self.create('STUDIO_DELETE_PREVIOUS_FIXTURE'),dict(action='rename',table='items',id='STUDIO_DELETE_PREVIOUS_FIXTURE',new_id=self.name),self.create('STUDIO_DELETE_LATER_FIXTURE')])
        rows=copy.deepcopy(studio.table_root('items')[3]);index=len(rows)-2
        script='Studio_Delete_Reference';record=dict(runnable=True,gap=None,stmts={script:[['additem',['ITEM_'+self.name,'1']],['end',[]]]})
        self.save([dict(action='create',table='scripts',id=script,value=record)])
        with self.assertRaisesRegex(ValueError,'仍被引用'):a.plan([self.delete()])
        revision=a.read()['revision'];plan=a.plan([self.delete(),dict(action='delete',table='scripts',id=script)],with_state=True);self.assertEqual(a.read()['revision'],revision)
        state=plan['state'];self.assertEqual(state['tables']['items'][index],studio_items.tombstone(self.name));self.assertEqual(state['tables']['items'][index+1],rows[index+1])
        self.save([self.delete(),dict(action='delete',table='scripts',id=script)])
        doc=json.loads((self.root/'assets/editor/items.json').read_text());self.assertEqual(doc['retired'][self.name]['index'],index);self.assertEqual(doc['aliases']['STUDIO_DELETE_PREVIOUS_FIXTURE'],self.name)
        with self.assertRaisesRegex(ValueError,'旧存档别名'):self.save([self.create()])
        with self.assertRaisesRegex(ValueError,'仍被引用'):self.save([dict(action='create',table='scripts',id=script,value=record)])
        self.save([self.create('STUDIO_NEXT')]);self.assertEqual(studio.table_root('items')[3][-1]['name'],'STUDIO_NEXT')
    def test_retired_entries_hidden_and_standalone_saves_rejected(self):
        self.save([self.create()]);index=len(studio.table_root('items')[3])-1
        script='Studio_Retired_Single';record=dict(runnable=True,gap=None,stmts={script:[['additem',['ITEM_POTION','1']],['end',[]]]})
        events=copy.deepcopy(a.snapshot()['events']['PalletTown']);events['mart']=['POTION']
        self.save([dict(action='create',table='scripts',id=script,value=record),dict(action='put',table='events',id='PalletTown',value=events),self.delete()])
        self.assertNotIn(str(index),[r['id'] for r in studio.records('items')])
        schema=a.schema(preview=False);self.assertNotIn(self.name,schema['items']);self.assertNotIn(self.name,schema['item_options']['icons'])
        self.assertNotIn(self.name,[r['id'] for r in schema['templates']['items']])
        with self.assertRaisesRegex(ValueError,'已删除'):a.record_template('items',self.name,'STUDIO_COPY_RETIRED')
        for token in ('ITEM_'+self.name,'ITEM_STUDIO__DELETE_ITEM',str(index)):
            entry=studio.read_record('scripts',script);entry['value']['stmts'][script][0][1][0]=token
            with self.subTest(token=token),self.assertRaisesRegex(ValueError,'已删除'):studio.save_record('scripts',script,entry['value'],entry['revision'])
        entry=studio.read_record('events','PalletTown');entry['value']['mart']=[self.name]
        with self.assertRaisesRegex(ValueError,'已删除'):studio.save_record('events','PalletTown',entry['value'],entry['revision'])
        entry=studio.read_record('items',str(index))
        with self.assertRaisesRegex(ValueError,'已删除'):studio.save_record('items',str(index),entry['value'],entry['revision'])
        self.assertEqual(studio.read_record('scripts',script)['value'],record)
        import studio_assets
        art=dict(tilesets=[dict(id='retired-art',sprites=[dict(resource=dict(kind='item_icon',target=self.name))])])
        with self.assertRaisesRegex(ValueError,'已删除'):studio_assets.validate_resource_changes(self.root,dict(tilesets=[]),art)

    def test_policy_native_numeric_references_and_rollback(self):
        self.save([self.create()]);index=len(studio.table_root('items')[3])-1
        for operation in (dict(action='delete',table='items',id=self.name),dict(self.delete(),id='POTION')):
            with self.assertRaises(ValueError):a.plan([operation])
        script='Studio_Numeric_Item';self.save([dict(action='create',table='scripts',id=script,value=dict(runnable=True,gap=None,stmts={script:[['additem',[str(index),'1']],['end',[]]]}))])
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
