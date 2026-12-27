import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_authoring as a
import studio_interfaces as ui
import studio_ui
import test_studio_authoring_transactions as fixture

class Interfaces(unittest.TestCase):
    setUp=fixture.ContentTransactionTests.setUp
    tearDown=fixture.ContentTransactionTests.tearDown

    def test_create_copy_edit_delete_and_native_guard(self):
        value=ui.default();op=dict(action='create',table='ui_scenes',id='STUDIO_UI_QUEST',value=value)
        revision=a.read()['revision'];a.plan([op]);self.assertEqual(a.read()['revision'],revision)
        a.save(dict(operations=[op]),revision)
        source=studio_ui.path(self.root).read_bytes()
        clone=dict(action='clone',table='ui_scenes',id='STUDIO_UI_COPY',template='STUDIO_UI_QUEST')
        result=a.plan([clone],with_state=True)['state']['tables']['ui_scenes']['STUDIO_UI_COPY']
        self.assertEqual(result,value)
        self.assertEqual(studio_ui.path(self.root).read_bytes(),source)
        a.save(dict(operations=[dict(action='delete',table='ui_scenes',id=op['id'])]),a.read()['revision'])
        self.assertNotIn(op['id'],a.snapshot()['tables']['ui_scenes'])
        with self.assertRaises(ValueError):a.plan([dict(action='delete',table='ui_scenes',id='title')])

    def test_invalid_interaction_and_same_batch_images(self):
        for field,val in [('initial',1),('cancel_result',65536),('buttons',[]),('colors',{}),('navigation','invalid'),('navigation',None)]:
            v=ui.default();v[field]=val
            with self.subTest(field=field),self.assertRaises(ValueError):studio_ui.validate(self.root,'STUDIO_UI_TEST',v)
        for field,val in [('x',230),('label','X'*80),('result',True),('id','bad id')]:
            v=ui.default();v['buttons'][0][field]=val
            with self.subTest(field=field),self.assertRaises(ValueError):studio_ui.validate(self.root,'STUDIO_UI_TEST',v)
        bundle=dict(version=1,id='interface-art',name='Art',palette=['#000000']*16,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='logo',name='Logo',width=8,height=8,frames=[[1]*64],fps=6)])
        v=ui.default();v['layout']['layers']=[dict(kind='image',x=0,y=0,asset=bundle['id'],sprite='logo',frame=0,scale=1)]
        ops=[dict(action='create',table='ui_scenes',id='STUDIO_UI_ART',value=v),dict(action='create',table='assets',id=bundle['id'],value=bundle)]
        a.save(dict(operations=ops),a.read()['revision'])
        before=studio_ui.path(self.root).read_bytes()
        with self.assertRaisesRegex(ValueError,'引用未知图片'):a.plan([dict(action='delete',table='assets',id=bundle['id'])])
        self.assertEqual(studio_ui.path(self.root).read_bytes(),before)

    def test_button_conditions_validation_and_state_migration(self):
        import studio_states
        v=ui.default();v['buttons'][0]['condition']={'kind':'flag','id':'FLAG_STUDIO_UI_LOCK','value':True}
        scene=dict(action='create',table='ui_scenes',id='STUDIO_UI_LOCK',value=v)
        state=dict(action='create',table='states',id='FLAG_STUDIO_UI_LOCK',value=studio_states.template('FLAG_STUDIO_UI_LOCK'))
        a.save(dict(operations=[scene,state]),a.read()['revision'])
        renamed=dict(action='rename',table='states',id='FLAG_STUDIO_UI_LOCK',new_id='FLAG_STUDIO_UI_READY')
        projected=a.plan([renamed],with_state=True)['state']
        self.assertEqual(projected['tables']['ui_scenes']['STUDIO_UI_LOCK']['buttons'][0]['condition']['id'],'FLAG_STUDIO_UI_READY')
        a.save(dict(operations=[renamed]),a.read()['revision'])
        with self.assertRaises(ValueError):a.plan([dict(action='put',table='ui_scenes',id='STUDIO_UI_LOCK',value=v)])
        for c in ({'kind':'flag','id':'VAR_BAD','value':True},{'kind':'flag','id':'FLAG_A','value':1},
                  {'kind':'var','id':'VAR_A','op':'gt','value':1},{'kind':'var','id':'VAR_A','op':'ge','value':65536},None):
            invalid=ui.default();invalid['buttons'][0]['condition']=c
            with self.subTest(c=c),self.assertRaises(ValueError):studio_ui.validate(self.root,'STUDIO_UI_TEST',invalid)
        valid=ui.default();valid['buttons'][0]['condition']={'kind':'var','id':'VAR_A','op':'ge','value':3};studio_ui.validate(self.root,'STUDIO_UI_TEST',valid)
        valid['cancel_result']=None
        with self.assertRaises(ValueError):studio_ui.validate(self.root,'STUDIO_UI_TEST',valid)

    def test_dynamic_text_bounds_and_variable_migration(self):
        import studio_states
        v=ui.default();layer=dict(kind='text',x=10,y=10,text='COUNT: ',color='#FFFFFF',scale=1,blink=0,binding=dict(var='VAR_STUDIO_UI_COUNT',suffix=' / 9'));v['layout']['layers']=[layer]
        state=dict(action='create',table='states',id='VAR_STUDIO_UI_COUNT',value=studio_states.template('VAR_STUDIO_UI_COUNT'))
        scene=dict(action='create',table='ui_scenes',id='STUDIO_UI_COUNT',value=v)
        a.save(dict(operations=[state,scene]),a.read()['revision'])
        rename=dict(action='rename',table='states',id='VAR_STUDIO_UI_COUNT',new_id='VAR_STUDIO_UI_TOTAL')
        a.save(dict(operations=[rename]),a.read()['revision'])
        self.assertEqual(a.snapshot()['tables']['ui_scenes']['STUDIO_UI_COUNT']['layout']['layers'][0]['binding']['var'],'VAR_STUDIO_UI_TOTAL')
        with self.assertRaises(ValueError):a.plan([dict(scene,action='put')])
        for binding in ({'var':'FLAG_BAD','suffix':''},{'var':'VAR_TEST','suffix':1},{'var':'VAR_TEST','suffix':'','extra':0}):
            invalid=copy.deepcopy(v);invalid['layout']['layers'][0]['binding']=binding
            with self.subTest(binding=binding),self.assertRaises(ValueError):studio_ui.validate(self.root,'STUDIO_UI_TEST',invalid)
        invalid=copy.deepcopy(v);invalid['layout']['layers'][0]['x']=230
        with self.assertRaises(ValueError):studio_ui.validate(self.root,'STUDIO_UI_TEST',invalid)
        with self.assertRaises(ValueError):studio_ui.validate(self.root,'title',v['layout'])
        valid=copy.deepcopy(v);valid['layout']['layers'][0]['text']='';valid['layout']['layers'][0]['binding']['suffix']='';studio_ui.validate(self.root,'STUDIO_UI_TEST',valid)

    def test_scene_rename_migrates_only_typed_references_atomically(self):
        import json
        from pathlib import Path
        from unittest.mock import patch
        old='STUDIO_UI_RENAME_SOURCE';new='STUDIO_UI_RENAME_TARGET'
        scene=dict(action='create',table='ui_scenes',id=old,value=ui.default())
        script=dict(action='create',table='scripts',id='Studio_UI_Rename_Caller',value=dict(runnable=True,gap=None,stmts={'Studio_UI_Rename_Caller':[['showinterface',[old]],['end',[]]]}))
        text=dict(action='create',table='texts',id='Studio_UI_Rename_Prose',value=old)
        rename=dict(action='rename',table='ui_scenes',id=old,new_id=new)
        state=a.plan([scene,script,text,rename],with_state=True)['state']
        self.assertNotIn(old,state['tables']['ui_scenes']);self.assertEqual(state['tables']['scripts'][script['id']]['stmts'][script['id']][0][1],[new]);self.assertEqual(state['tables']['texts'][text['id']],old)
        a.save(dict(operations=[scene,script,text]),a.read()['revision'])
        extra=self.root/'assets/ui-rename-extra.json';extra.write_text(json.dumps({'interface':old}))
        with self.assertRaisesRegex(ValueError,'未支持迁移'):a.plan([rename])
        extra.unlink()
        extra=self.root/'assets/editor/ui-rename-extra.json';extra.write_text(json.dumps({'interface':old}))
        with self.assertRaisesRegex(ValueError,'未支持迁移'):a.plan([rename])
        extra.unlink()
        before={f:f.read_bytes() for f in (self.root/'assets').rglob('*.json')};real=Path.replace;count=0
        def fail(path,target):
            nonlocal count
            if path.suffix=='.authoring-tmp':
                count+=1
                if count==2:raise OSError('interface rename failure')
            return real(path,target)
        with patch.object(Path,'replace',fail),self.assertRaisesRegex(OSError,'interface rename failure'):a.save(dict(operations=[rename]),a.read()['revision'])
        self.assertEqual({f:f.read_bytes() for f in (self.root/'assets').rglob('*.json')},before)
        a.save(dict(operations=[rename]),a.read()['revision'])
        final=a.snapshot();self.assertIn(new,final['tables']['ui_scenes']);self.assertNotIn(old,final['tables']['ui_scenes'])
        for invalid in [dict(rename,id='title'),dict(rename,id=new,new_id='title'),dict(rename,id=new,new_id=new)]:
            with self.assertRaises(ValueError):a.plan([invalid])

    def test_navigation_default_and_legacy_contract(self):
        value=ui.default();self.assertEqual(value['navigation'],'spatial')
        studio_ui.validate(self.root,'STUDIO_UI_TEST',value)
        value['navigation']='list';studio_ui.validate(self.root,'STUDIO_UI_TEST',value)
        del value['navigation'];studio_ui.validate(self.root,'STUDIO_UI_TEST',value)

    def test_script_reference_and_atomic_deletion(self):
        scene=dict(action='create',table='ui_scenes',id='STUDIO_UI_STORY',value=ui.default())
        script=dict(action='create',table='scripts',id='Studio_Interface_Story',value=dict(runnable=True,gap=None,stmts={'Studio_Interface_Story':[['showinterface',['STUDIO_UI_STORY']],['end',[]]]}))
        with self.assertRaisesRegex(ValueError,'showinterface'):a.plan([script])
        a.save(dict(operations=[script,scene]),a.read()['revision'])
        before=studio_ui.path(self.root).read_bytes()
        with self.assertRaisesRegex(ValueError,'仍被引用'):a.plan([dict(action='delete',table='ui_scenes',id=scene['id'])])
        self.assertEqual(studio_ui.path(self.root).read_bytes(),before)
        a.plan([dict(action='delete',table='ui_scenes',id=scene['id']),dict(action='delete',table='scripts',id=script['id'])])

    def test_scroll_list_bounds_and_transaction_roundtrip(self):
        v=ui.default();v['navigation']='list';v['list_layout']=dict(x=20,y=20,width=200,row_height=24,rows=5)
        button=v['buttons'][0];v['buttons']=[dict(button,id=f'ROW_{i}',label=f'OPTION {i}',result=i) for i in range(64)];v['initial']=63
        op=dict(action='create',table='ui_scenes',id='STUDIO_UI_SCROLL',value=v)
        a.save(dict(operations=[op]),a.read()['revision'])
        self.assertEqual(a.snapshot()['tables']['ui_scenes'][op['id']],v)
        for field,bad in [('rows',0),('rows',6),('rows',True),('width',221),('row_height',19),('x',-1)]:
            invalid=copy.deepcopy(v);invalid['list_layout'][field]=bad
            with self.subTest(field=field,bad=bad),self.assertRaises(ValueError):studio_ui.validate(self.root,'STUDIO_UI_TEST',invalid)
        for patch in ({'list_layout':None},{'navigation':'spatial'},{'buttons':v['buttons']+[dict(button,id='EXTRA')]}):
            invalid=copy.deepcopy(v);invalid.update(patch)
            with self.assertRaises(ValueError):studio_ui.validate(self.root,'STUDIO_UI_TEST',invalid)
        invalid=copy.deepcopy(v);del invalid['list_layout']
        with self.assertRaises(ValueError):studio_ui.validate(self.root,'STUDIO_UI_TEST',invalid)
        single=copy.deepcopy(v);single['list_layout']['rows']=1
        studio_ui.validate(self.root,'STUDIO_UI_TEST',single)

    def test_selected_description_validation_and_save(self):
        v=ui.default();v['details']=dict(x=20,y=20,width=200,height=32,color='#FFFFFF');v['buttons'][0]['description']='QUEST\nReturn to town.'
        op=dict(action='create',table='ui_scenes',id='STUDIO_UI_DETAILS',value=v)
        a.save(dict(operations=[op]),a.read()['revision']);self.assertEqual(a.snapshot()['tables']['ui_scenes'][op['id']],v)
        for description in (None,42,'BAD\tTEXT','X'*81,'\n'*10,'line\nline\nline'):
            invalid=copy.deepcopy(v);invalid['buttons'][0]['description']=description
            with self.subTest(description=description),self.assertRaises(ValueError):studio_ui.validate(self.root,'STUDIO_UI_TEST',invalid)
        for details in (None,{},dict(v['details'],x=50),dict(v['details'],height=15),dict(v['details'],width=1),dict(v['details'],color='red')):
            invalid=copy.deepcopy(v);invalid['details']=details
            with self.subTest(details=details),self.assertRaises(ValueError):studio_ui.validate(self.root,'STUDIO_UI_TEST',invalid)
        v.pop('details');studio_ui.validate(self.root,'STUDIO_UI_TEST',v)
        v['buttons'][0]['description']='';studio_ui.validate(self.root,'STUDIO_UI_TEST',v)

    def test_unknown_resource_key_references_block_scene_lifecycle(self):
        import json
        id='STUDIO_UI_KEY_REFERENCE'
        a.save(dict(operations=[dict(action='create',table='ui_scenes',id=id,value=ui.default())]),a.read()['revision'])
        for relative in ('assets/key-reference.json','assets/editor/key-reference.json'):
            extra=self.root/relative;extra.write_text(json.dumps({'lookup':[{id:123}]}))
            try:
                refs=a.references(a.snapshot(),id)
                self.assertTrue(any(r.get('source')==relative and r['path']==['lookup',0,id] for r in refs),refs)
                for op in (dict(action='delete',table='ui_scenes',id=id),dict(action='rename',table='ui_scenes',id=id,new_id='STUDIO_UI_KEY_TARGET')):
                    before=studio_ui.path(self.root).read_bytes()
                    with self.subTest(relative=relative,action=op['action']),self.assertRaises(ValueError):a.plan([op])
                    self.assertEqual(studio_ui.path(self.root).read_bytes(),before)
            finally:extra.unlink()
        a.plan([dict(action='rename',table='ui_scenes',id=id,new_id='STUDIO_UI_KEY_TARGET')])
