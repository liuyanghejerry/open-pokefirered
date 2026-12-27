import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
from pathlib import Path
from unittest.mock import patch
import unittest
import firered_studio as studio
import studio_authoring as a
import test_studio_authoring_transactions as transactions

class ItemRename(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown
    old='STUDIO_OLD_TONIC';new='STUDIO_NEW_TONIC'
    def create(self):
        value=a.record_template('items','POTION',self.old);value['description']=self.old
        return dict(action='create',table='items',id=self.old,value=value)
    def rename(self,old=None,new=None):return dict(action='rename',table='items',id=old or self.old,new_id=new or self.new)
    def save(self,ops):return a.save(dict(operations=ops),a.read()['revision'])
    def test_references_indices_scripts_and_aliases(self):
        rows=copy.deepcopy(studio.table_root('items')[3])
        trainer=a.record_template('trainers','TRAINER_YOUNGSTER_BEN','TRAINER_STUDIO_ITEMS');trainer['items']=[self.old]
        mon=a.record_template('pokemon','PIDGEY','STUDIO_ITEM_BIRD');mon['evolutions']=[dict(kind='EVO_ITEM',param='ITEM_'+self.old,to='PIDGEOTTO')]
        start=copy.deepcopy(a.snapshot()['tables']['starts']['firered']);start['bag']=[dict(item=self.old,quantity=7)];start['party']=[dict(species='PIDGEY',level=5,held_item=self.old)]
        events=copy.deepcopy(a.snapshot()['events']['PalletTown']);events['mart']=[self.old];events['marts']={'Studio_ItemStock':[self.old]}
        events.setdefault('bg_events',[]).append(dict(type='hidden_item',x=8,y=11,script='0',item='ITEM_'+self.old,flag='FLAG_STUDIO_ITEM_PICKUP',quantity=2,underfoot=True))
        script='Studio_Item_Rename';statements=[['additem',['ITEM_'+self.old,'1']],['givemon',['SPECIES_PIDGEY','5','ITEM_'+self.old]],['setvar',['VAR_0x8000','ITEM_'+self.old]],['end',[]]]
        self.save([self.create(),dict(action='create',table='trainers',id='TRAINER_STUDIO_ITEMS',value=trainer),dict(action='create',table='pokemon',id='STUDIO_ITEM_BIRD',value=mon),dict(action='put',table='starts',id='firered',value=start),dict(action='put',table='events',id='PalletTown',value=events),dict(action='create',table='scripts',id=script,value=dict(runnable=True,gap=None,stmts={script:statements}))])
        revision=a.read()['revision'];plan=a.plan([self.rename()],with_state=True);state=plan['state'];self.assertEqual(a.read()['revision'],revision)
        self.assertEqual(state['tables']['items'][:-1],rows);self.assertEqual(state['tables']['items'][-1]['name'],self.new);self.assertEqual(state['tables']['items'][-1]['description'],self.old)
        self.assertEqual(state['tables']['trainers'][-1]['items'],[self.new]);self.assertEqual(state['tables']['pokemon']['STUDIO_ITEM_BIRD']['evolutions'][0]['param'],'ITEM_'+self.new)
        self.assertEqual(state['tables']['starts']['firered']['bag'][0]['item'],self.new);self.assertEqual(state['tables']['starts']['firered']['party'][0]['held_item'],self.new)
        self.assertEqual(state['events']['PalletTown']['marts']['Studio_ItemStock'],[self.new]);self.assertEqual(state['events']['PalletTown']['mart'],[self.new])
        self.assertEqual(state['events']['PalletTown']['bg_events'][-1]['item'],'ITEM_'+self.new)
        self.assertEqual(state['tables']['scripts'][script]['stmts'][script][0][1][0],'ITEM_'+self.new)
        self.save([self.rename(),self.rename(self.new,'STUDIO_FINAL_TONIC')])
        self.assertEqual(json.loads((self.root/'assets/editor/items.json').read_text())['aliases'],{self.old:'STUDIO_FINAL_TONIC',self.new:'STUDIO_FINAL_TONIC'})
        value=studio.read_record('scripts',script);value['value']['stmts'][script][0][1][0]='ITEM_'+self.old
        with self.assertRaisesRegex(ValueError,'已迁移的道具'):studio.save_record('scripts',script,value['value'],value['revision'])
    def test_icon_binding_keeps_pixels_and_asset_identity(self):
        sprite=dict(id='icon',name=self.old,width=24,height=24,frames=[[1]*576],resource=dict(kind='item_icon',target=self.old))
        bundle=dict(version=1,id='rename-item-art',name=self.old,palette=['#000000']+['#448844']*15,sprites=[sprite])
        self.save([self.create(),dict(action='create',table='assets',id=bundle['id'],value=bundle)])
        self.save([self.rename()]);result=a.snapshot()['assets']['tilesets'][-1]
        self.assertEqual(result['name'],self.old);self.assertEqual(result['sprites'][0]['frames'],sprite['frames'])
        self.assertEqual(result['sprites'][0]['resource']['target'],self.new)

    def test_same_batch_and_rejected_names(self):
        self.save([self.create(),self.rename()])
        for op in (self.rename('POTION'),self.rename(self.new,'POTION'),self.rename(self.new,'STUDIO__NEW_TONIC'),self.rename(self.new,'bad name')):
            with self.assertRaises(ValueError):a.plan([op])
        with self.assertRaisesRegex(ValueError,'旧存档别名'):self.save([self.create()])
    def test_unknown_dependency_and_rollback(self):
        self.save([self.create()]);extra=self.root/'assets/unknown_item.json';extra.write_text(json.dumps({self.old:[]}))
        with self.assertRaisesRegex(ValueError,'外部资源'):a.plan([self.rename()])
        extra.unlink();before={p:p.read_bytes() for p in (self.root/'assets').rglob('*.json')};replace=Path.replace;calls=0
        def fail(path,target):
            nonlocal calls
            calls+=1
            if calls==2:raise OSError('item migration failure')
            return replace(path,target)
        with patch.object(Path,'replace',fail),self.assertRaisesRegex(OSError,'item migration'):self.save([self.rename()])
        self.assertEqual({p:p.read_bytes() for p in before},before)

if __name__=='__main__':unittest.main()
