import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
from pathlib import Path
from unittest.mock import patch
import unittest
import firered_studio as studio
import studio_authoring as a
from test_studio_authoring_transactions import ContentTransactionTests

class SpeciesRename(unittest.TestCase):
    setUp=ContentTransactionTests.setUp
    tearDown=ContentTransactionTests.tearDown
    old='STUDIO_RENAME_BIRD';new='STUDIO_RENAMED_BIRD'
    def create(self,name=None):
        name=name or self.old
        return dict(action='create',table='pokemon',id=name,value=a.record_template('pokemon','PIDGEY',name))
    def rename(self,old=None,new=None):return dict(action='rename',table='pokemon',id=old or self.old,new_id=new or self.new)
    def save(self,ops):return a.save({'operations':ops},a.read()['revision'])
    def test_typed_references_preserve_indices_prose_and_alias_chains(self):
        old_rows=copy.deepcopy(studio.table_root('species')[3]);mon=self.create();mon['value']['dex']['desc']=self.old
        other=self.create('STUDIO_RENAME_CHICK');other['value']['evolutions']=[dict(kind='EVO_LEVEL',param='20',to=self.old)]
        trainer=a.record_template('trainers','TRAINER_YOUNGSTER_BEN','TRAINER_STUDIO_RENAME_BIRD');trainer['party'][0]['species']=self.old
        enc=copy.deepcopy(studio.table_root('encounters')[3]['Route1']);enc['mons'][0]['species']=self.old
        start=copy.deepcopy(a.snapshot()['tables']['starts']['firered']);start['party']=[dict(species=self.old,level=8)]
        self.save([mon,other,dict(action='create',table='trainers',id='TRAINER_STUDIO_RENAME_BIRD',value=trainer),dict(action='put',table='encounters',id='Route1',value=enc),dict(action='put',table='starts',id='firered',value=start),dict(action='create',table='texts',id='Studio_Rename_Prose',value=self.old)])
        before=a.read()['revision'];result=a.plan([self.rename()],with_state=True);self.assertEqual(a.read()['revision'],before)
        state=result['state'];self.assertEqual(state['tables']['species'][:len(old_rows)],old_rows)
        self.assertEqual(state['tables']['species'][len(old_rows)]['name'],self.new)
        self.assertEqual(state['tables']['pokemon'][self.new]['dex']['desc'],self.old)
        self.assertEqual(state['tables']['pokemon']['STUDIO_RENAME_CHICK']['evolutions'][0]['to'],self.new)
        self.assertEqual(state['tables']['encounters']['Route1']['mons'][0]['species'],self.new)
        self.assertEqual(state['tables']['starts']['firered']['party'][0]['species'],self.new)
        self.assertEqual(state['tables']['trainers'][-1]['party'][0]['species'],self.new)
        self.assertIn(self.old,state['docs'][self.root/'assets/editor/trainers.json']['custom_trainers'])
        self.assertEqual(state['tables']['texts']['Studio_Rename_Prose'],self.old)
        self.assertEqual(a.projected_record('pokemon',self.new,[self.rename()])['value']['species']['name'],self.new)
        with self.assertRaisesRegex(ValueError,'不存在'):a.projected_record('pokemon',self.old,[self.rename()])
        self.save([self.rename(),self.rename(self.new,'STUDIO_FINAL_BIRD')])
        aliases=json.loads((self.root/'assets/editor/species.json').read_text())['aliases']
        self.assertEqual(aliases,{self.old:'STUDIO_FINAL_BIRD',self.new:'STUDIO_FINAL_BIRD'})
        with self.assertRaisesRegex(ValueError,'旧存档别名'):self.save([self.create()])
    def test_script_species_operands_migrate_and_old_ids_cannot_return(self):
        name='Studio_Species_Script'
        commands=[['givemon',['SPECIES_'+self.old,'5','ITEM_NONE']],
                  ['showmonpic',['SPECIES_'+self.old,'1','1']],
                  ['playmoncry',['SPECIES_'+self.old,'CRY_MODE_NORMAL']],
                  ['bufferspeciesname',['STR_VAR_1','SPECIES_'+self.old]],
                  ['setwildbattle',[self.old,'5']],
                  ['setvar',['VAR_0x8004','SPECIES_'+self.old]],
                  ['goto_if_eq',['VAR_0x8004','SPECIES_'+self.old,'Done']],
                  ['givemon',['VAR_0x8004','5','ITEM_NONE']],
                  ['setvar',['VAR_0x8005','500']],['end',[]]]
        value=dict(runnable=True,gap=None,stmts={name:commands,'EggBranch':[['giveegg',['SPECIES_'+self.old]],['end',[]]],'Done':[['end',[]]]})
        self.save([self.create(),dict(action='create',table='scripts',id=name,value=value)])
        self.save([self.rename()])
        row=studio.read_record('scripts',name);migrated=row['value']['stmts'][name]
        for i,j in ((0,0),(1,0),(2,0),(3,1),(5,1),(6,1)):
            self.assertEqual(migrated[i][1][j],'SPECIES_'+self.new)
        self.assertEqual(row['value']['stmts']['EggBranch'][0][1][0],'SPECIES_'+self.new)
        self.assertEqual(migrated[4][1][0],self.new)
        self.assertEqual(migrated[7:],commands[7:])
        bad=copy.deepcopy(row['value']);bad['stmts'][name][0][1][0]='SPECIES_'+self.old
        with self.assertRaisesRegex(ValueError,'已迁移的物种'):
            a.plan([dict(action='put',table='scripts',id=name,value=bad)])
        with self.assertRaisesRegex(ValueError,'已迁移的物种'):
            studio.save_record('scripts',name,bad,row['revision'])

    def test_teaching_item_species_allowlist_follows_rename(self):
        item=a.record_template('items','POTION','STUDIO_RENAME_BOOK')
        item['studio_effect']=dict(kind='teach',move_name='TACKLE',all_species=False,species=[self.old],consume=False)
        self.save([self.create(),dict(action='create',table='items',id=item['name'],value=item)])
        projected=a.projected_record('items',item['name'],[self.rename()])['value']
        self.assertEqual(projected['studio_effect']['species'],[self.new])
        self.save([self.rename()])
        result=next(row for row in a.snapshot()['tables']['items'] if row['name']==item['name'])
        self.assertEqual(result['studio_effect']['species'],[self.new])

    def test_graphics_binding_moves_without_changing_pixels_or_asset_identity(self):
        sprite=dict(id='front',name=self.old,width=64,height=64,frames=[[1]*4096],resource=dict(kind='battle_front',target=self.old))
        bundle=dict(version=1,id='rename-bird-art',name=self.old,palette=['#000000']+['#448844']*15,sprites=[sprite])
        self.save([self.create(),dict(action='create',table='assets',id=bundle['id'],value=bundle)])
        self.save([self.rename()])
        result=a.snapshot()['assets']['tilesets'][-1]
        self.assertEqual(result['name'],self.old)
        self.assertEqual(result['sprites'][0]['name'],self.old)
        self.assertEqual(result['sprites'][0]['frames'],sprite['frames'])
        self.assertEqual(result['sprites'][0]['resource']['target'],self.new)

    def test_same_batch_create_rename_edit_and_invalid_targets(self):
        self.save([self.create(),self.rename()])
        value=copy.deepcopy(a.snapshot()['tables']['pokemon'][self.new]);value['species']['base_hp']=99
        self.save([dict(action='put',table='pokemon',id=self.new,value=value)])
        self.assertEqual(a.snapshot()['tables']['pokemon'][self.new]['species']['base_hp'],99)
        for op in (self.rename('PIDGEY','STUDIO_NATIVE'),self.rename(self.new,'PIDGEY'),self.rename(self.new,'bad name')):
            with self.assertRaises(ValueError):a.plan([op])
    def test_unknown_references_and_write_failure_leave_assets_intact(self):
        self.save([self.create()]);extra=self.root/'assets/species_dependency.json';extra.write_text(json.dumps({self.old:[]}))
        with self.assertRaisesRegex(ValueError,'外部资源'):a.plan([self.rename()])
        extra.unlink()
        registry=self.root/'assets/editor/trainers.json';original=registry.read_text() if registry.exists() else None;doc=json.loads(original) if original else dict(version=1,custom_trainers=[],aliases={});doc['unknown_species_reference']=self.old;registry.write_text(json.dumps(doc))
        with self.assertRaisesRegex(ValueError,'未支持迁移'):a.plan([self.rename()])
        if original is None:registry.unlink()
        else:registry.write_text(original)
        before={p:p.read_bytes() for p in (self.root/'assets').rglob('*.json')}
        replace=Path.replace;calls=0
        def fail(path,target):
            nonlocal calls
            calls+=1
            if calls==2:raise OSError('species migration write failure')
            return replace(path,target)
        with patch.object(Path,'replace',fail),self.assertRaisesRegex(OSError,'species migration'):self.save([self.rename()])
        self.assertEqual({p:p.read_bytes() for p in before},before)
        self.assertIn(self.old,a.snapshot()['tables']['pokemon'])

if __name__=='__main__':unittest.main()
