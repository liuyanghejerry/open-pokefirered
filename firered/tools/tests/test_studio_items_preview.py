import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_authoring as a
import test_studio_authoring_transactions as transactions


class ItemsPreview(unittest.TestCase):
    def setUp(self):
        transactions.ContentTransactionTests.setUp(self)
        (self.root/'assets/item_icons.json').write_bytes((self.real/'assets/item_icons.json').read_bytes())
    tearDown=transactions.ContentTransactionTests.tearDown

    def bundle(self,target):
        return dict(version=1,id='item-preview-art',name='Item art',palette=['#000000','#112233']+['#ffffff']*14,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='icon',name='Icon',width=24,height=24,frames=[[1]*576],resource=dict(kind='item_icon',target=target))])

    def test_final_clone_rename_rules_and_art_are_isolated(self):
        name='STUDIO_PREVIEW_TONIC';new=name+'_FINAL';other='STUDIO_PREVIEW_COPY'
        item=a.record_template('items','POTION',name)
        item['studio_effect']['amount']=77
        item['studio_held']=[dict(kind='turn_end_heal',hp_at_most=100,percent=10)]
        item['studio_held_consume']=True
        ops=[dict(action='create',table='items',id=name,value=item),dict(action='clone',table='items',id=other,template=name),dict(action='create',table='assets',id='item-preview-art',value=self.bundle(name)),dict(action='rename',table='items',id=name,new_id=new)]
        original=copy.deepcopy(ops);before=a.read()['revision']
        result=a.projected_items_preview(ops,[name])
        self.assertEqual({r['name'] for r in result['items']},{new,other})
        self.assertEqual(result['item_effects'][new]['amount'],77)
        self.assertEqual(result['item_effects'][other]['amount'],77)
        self.assertEqual(result['item_assets']['tilesets'][0]['sprites'][0]['resource']['target'],new)
        self.assertEqual(result['held_items'][new]['rules'],item['studio_held'])
        self.assertTrue(result['held_items'][other]['consume'])
        result['item_assets']['tilesets'][0]['sprites'][0]['frames'][0][0]=7
        result['item_effects'][new]['amount']=1
        self.assertEqual(ops,original);self.assertEqual(a.read()['revision'],before)
        self.assertFalse((self.root/'assets/editor/tilesets.json').exists())

    def test_native_records_explicitly_clear_overrides(self):
        result=a.projected_items_preview([],['POTION'])
        self.assertEqual(result['item_effects'],{'POTION':None})
        self.assertEqual(result['held_items']['POTION']['rules'],[])
        self.assertEqual(result['item_assets'],dict(tilesets=[],authoritative_items=['POTION']))

    def test_removed_binding_restores_template_and_clears_rules(self):
        name='STUDIO_PREVIEW_UNBIND';item=a.record_template('items','POTION',name)
        item['studio_held']=[dict(kind='after_hit_heal',hp_at_most=50,percent=20)]
        bundle=self.bundle(name)
        a.save(dict(operations=[dict(action='create',table='items',id=name,value=item),dict(action='create',table='assets',id=bundle['id'],value=bundle)]),a.read()['revision'])
        removed=copy.deepcopy(bundle);removed['sprites'][0].pop('resource')
        cleared=copy.deepcopy(item);cleared['studio_held']=[]
        ops=[dict(action='put',table='assets',id=bundle['id'],value=removed),dict(action='put',table='items',id=name,value=cleared)]
        before=a.read()['revision'];result=a.projected_items_preview(ops,[])
        art_only=a.projected_items_preview(ops[:1],[])
        self.assertEqual(art_only['item_assets']['authoritative_items'],[name])
        self.assertEqual(art_only['held_items'][name]['rules'],item['studio_held'])
        self.assertEqual(result['item_assets'],dict(tilesets=[],authoritative_items=[name]))
        self.assertEqual(result['items'][0]['icon_source'],'POTION')
        self.assertEqual(result['held_items'][name]['rules'],[])
        self.assertEqual(a.read()['revision'],before)
        (self.root/'assets/item_icons.json').write_text('{}')
        with self.assertRaisesRegex(ValueError,'没有原生图可恢复'):a.projected_items_preview(ops,[])

    def test_retired_alias_is_excluded_from_final_payload(self):
        old='STUDIO_PROJECTION_DELETE_ORIGIN';new='STUDIO_PROJECTION_DELETE_FINAL'
        ops=[dict(action='create',table='items',id=old,value=a.record_template('items','POTION',old)),dict(action='rename',table='items',id=old,new_id=new),dict(action='delete',table='items',id=new,save_policy=dict(save_policy='discard',capture_ball='POKE_BALL'))]
        before=a.read()['revision'];result=a.projected_items_preview(ops,[old,new])
        self.assertEqual(result['items'],[])
        self.assertEqual(result['item_effects'],{})
        self.assertEqual(result['held_items'],{})
        self.assertEqual(result['item_assets'],dict(tilesets=[],authoritative_items=[]))
        self.assertEqual(a.read()['revision'],before)

    def test_missing_and_invalid_requests_do_not_write(self):
        before=a.read()['revision']
        for ids in (None,'POTION',[1],['POTION']*129,['MISSING_PREVIEW_ITEM']):
            with self.subTest(ids=ids),self.assertRaises(ValueError):a.projected_items_preview([],ids)
        self.assertEqual(a.read()['revision'],before)

if __name__=='__main__':unittest.main()
