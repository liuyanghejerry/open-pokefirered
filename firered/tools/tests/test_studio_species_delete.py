import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
from pathlib import Path
from unittest.mock import patch
import unittest
import studio_authoring as a
import firered_studio as studio
import test_studio_authoring_transactions as fixtures

class SpeciesDelete(unittest.TestCase):
    setUp=fixtures.ContentTransactionTests.setUp
    tearDown=fixtures.ContentTransactionTests.tearDown
    name='STUDIO_DELETE_BIRD_FIXTURE'
    def create(self,name=None):
        name=name or self.name
        return dict(action='create',table='pokemon',id=name,value=a.record_template('pokemon','PIDGEY',name))
    def delete(self):return dict(action='delete',table='pokemon',id=self.name,save_policy={'replacement':'BULBASAUR'})
    def save(self,ops):return a.save({'operations':ops},a.read()['revision'])
    def test_delete_preserves_indices_aliases_and_requires_explicit_reference_cleanup(self):
        old='STUDIO_PREVIOUS_BIRD_FIXTURE'
        self.save([self.create(old),dict(action='rename',table='pokemon',id=old,new_id=self.name),self.create('STUDIO_LATER_BIRD_FIXTURE')])
        rows=copy.deepcopy(a.snapshot()['tables']['species']);index=len(rows)-2
        script='Studio_Delete_Bird_Reference'
        record=dict(runnable=True,gap=None,stmts={script:[['setwildbattle',['SPECIES_'+self.name,'5','ITEM_NONE']],['end',[]]]})
        self.save([dict(action='create',table='scripts',id=script,value=record)])
        with self.assertRaisesRegex(ValueError,'仍被引用'):a.plan([self.delete()])
        revision=a.read()['revision']
        plan=a.plan([self.delete(),dict(action='delete',table='scripts',id=script)],with_state=True)
        self.assertEqual(a.read()['revision'],revision)
        self.assertTrue(plan['state']['tables']['species'][index]['studio_retired'])
        self.assertEqual(plan['state']['tables']['species'][index+1],rows[index+1])
        self.save([self.delete(),dict(action='delete',table='scripts',id=script)])
        meta=json.loads((self.root/'assets/editor/species.json').read_text())
        self.assertEqual(meta['retired'][self.name],dict(index=index,replacement='BULBASAUR',growth_rate='GROWTH_MEDIUM_SLOW'))
        self.assertEqual(meta['aliases'][old],self.name)
        self.assertNotIn(self.name,a.snapshot()['tables']['pokemon'])
        for op in (self.create(),dict(action='create',table='scripts',id=script,value=record)):
            with self.assertRaises(ValueError):a.plan([op])
        self.save([self.create('STUDIO_NEXT_BIRD_FIXTURE')])
        self.assertEqual(a.snapshot()['tables']['species'][-1]['name'],'STUDIO_NEXT_BIRD_FIXTURE')
    def test_candidates_and_independent_editors_cannot_restore_retired_species(self):
        self.save([self.create()]);index=len(a.snapshot()['tables']['species'])-1
        script='Studio_Independent_Bird';record=dict(runnable=True,gap=None,stmts={script:[['setwildbattle',['SPECIES_PIDGEY','5','ITEM_NONE']],['end',[]]]})
        self.save([dict(action='create',table='scripts',id=script,value=record),self.delete()])
        self.assertNotIn(str(index),[r['id'] for r in studio.records('species')])
        self.assertNotIn(self.name,studio.field_choices()['species'])
        schema=a.schema(preview=False);self.assertNotIn(self.name,schema['species'])
        self.assertNotIn(self.name,[r['id'] for r in schema['templates']['pokemon']])
        for token in ('SPECIES_'+self.name,str(index)):
            entry=studio.read_record('scripts',script);entry['value']['stmts'][script][0][1][0]=token
            with self.subTest(token=token),self.assertRaisesRegex(ValueError,'已删除'):
                studio.save_record('scripts',script,entry['value'],entry['revision'])
        entry=studio.read_record('species',str(index))
        with self.assertRaisesRegex(ValueError,'已删除'):studio.save_record('species',str(index),entry['value'],entry['revision'])
        with self.assertRaisesRegex(ValueError,'已删除'):a.record_template('pokemon',self.name,'STUDIO_COPY_RETIRED')

    def test_policy_numeric_reference_and_rollback(self):
        self.save([self.create()]);index=len(a.snapshot()['tables']['species'])-1
        for policy in (None,{}, {'replacement':'NONE'},{'replacement':self.name},{'replacement':[]},{'replacement':'MISSING'}):
            with self.subTest(policy=policy),self.assertRaises(ValueError):a.plan([dict(self.delete(),save_policy=policy)])
        with self.assertRaisesRegex(ValueError,'自制'):a.plan([dict(self.delete(),id='PIDGEY')])
        script='Studio_Delete_Bird_Number';self.save([dict(action='create',table='scripts',id=script,value=dict(runnable=True,gap=None,stmts={script:[['setwildbattle',[str(index),'5','ITEM_NONE']],['end',[]]]}))])
        with self.assertRaisesRegex(ValueError,'数字编号'):a.plan([self.delete()])
        self.save([dict(action='delete',table='scripts',id=script)])
        before={p:p.read_bytes() for p in (self.root/'assets').rglob('*.json')};replace=Path.replace;calls=0
        def fail(path,target):
            nonlocal calls
            calls+=1
            if calls==2:raise OSError('species retirement failed')
            return replace(path,target)
        with patch.object(Path,'replace',fail),self.assertRaisesRegex(OSError,'retirement failed'):self.save([self.delete()])
        self.assertEqual({p:p.read_bytes() for p in before},before)
    def test_pixel_binding_cleanup_and_rebinding_protection(self):
        sprite=dict(id='front',name='Bird',width=64,height=64,frames=[[1]*4096],resource=dict(kind='battle_front',target=self.name))
        bundle=dict(version=1,id='delete-bird-art',name='Bird art',palette=['#000000']+['#448844']*15,sprites=[sprite])
        self.save([self.create(),dict(action='create',table='assets',id=bundle['id'],value=bundle)])
        with self.assertRaisesRegex(ValueError,'像素素材'):a.plan([self.delete()])
        updated=copy.deepcopy(bundle);updated['sprites'][0].pop('resource')
        self.save([self.delete(),dict(action='put',table='assets',id=bundle['id'],value=updated)])
        import studio_assets
        assets=a.snapshot()['assets'];after=copy.deepcopy(assets)
        after['tilesets'][-1]['sprites'][0]['resource']=sprite['resource']
        with self.assertRaisesRegex(ValueError,'已删除物种'):studio_assets.validate_resource_changes(self.root,assets,after)
        meta=json.loads((self.root/'assets/editor/species.json').read_text())['species'][self.name]
        self.assertTrue(meta['studio_retired']);self.assertEqual(meta['graphics_source'],'PIDGEY');self.assertEqual(meta['cry_source'],'PIDGEY')

    def test_evolution_and_saved_replacement_dependencies(self):
        self.save([self.create(),self.create('STUDIO_OTHER_BIRD_FIXTURE')])
        mon=a.record_template('pokemon','PIDGEY','STUDIO_EVOLVING_BIRD_FIXTURE')
        mon['evolutions']=[dict(kind='EVO_LEVEL',param='20',to=self.name)]
        with self.assertRaisesRegex(ValueError,'仍被引用'):a.plan([dict(action='create',table='pokemon',id=mon['species']['name'],value=mon),self.delete()])
        self.save([dict(self.delete(),save_policy={'replacement':'STUDIO_OTHER_BIRD_FIXTURE'})])
        with self.assertRaisesRegex(ValueError,'仍被引用'):a.plan([dict(self.delete(),id='STUDIO_OTHER_BIRD_FIXTURE')])

if __name__=='__main__':unittest.main()
