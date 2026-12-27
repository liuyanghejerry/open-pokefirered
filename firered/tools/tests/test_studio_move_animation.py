import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
import studio_authoring as a
import studio_move_animation as animation
from test_studio_authoring_transactions import ContentTransactionTests

class AnimationSequences(unittest.TestCase):
    setUp=ContentTransactionTests.setUp
    tearDown=ContentTransactionTests.tearDown
    def test_transaction_sources_rename_and_disable(self):
        name='STUDIO_SEQUENCE';row=a.record_template('moves','EMBER',name)
        row['animation_steps']=[dict(kind='particle',preset='ember',side='attacker'),dict(kind='delay',frames=12),dict(kind='particle',preset='hit',side='target')]
        dependent=a.record_template('moves','EMBER','STUDIO_SEQUENCE_COPY');dependent['animation_source']=name
        ops=[dict(action='create',table='moves',id=dependent['name'],value=dependent),dict(action='create',table='moves',id=name,value=row)]
        rev=a.read()['revision'];state=a.plan(ops,with_state=True)['state'];self.assertEqual(rev,a.read()['revision'])
        doc=state['docs'][self.root/'assets/move_anims.json'];label=doc['moves'][name]['entry']
        self.assertEqual(doc['moves'][dependent['name']]['entry'],label)
        self.assertEqual(doc['labels'][label],animation.compile(row['animation_steps']))
        a.save(dict(operations=ops),rev)
        a.save(dict(operations=[dict(action='rename',table='moves',id=name,new_id='STUDIO_SEQUENCE_NEW')]),a.read()['revision'])
        self.assertEqual(a.snapshot()['docs'][self.root/'assets/move_anims.json']['moves']['STUDIO_SEQUENCE_NEW']['entry'],label)
        row=a.projected_record('moves','STUDIO_SEQUENCE_NEW',[])['value'];del row['animation_steps'];row['animation_source']='EMBER'
        a.save(dict(operations=[dict(action='put',table='moves',id=row['name'],value=row)]),a.read()['revision'])
        doc=a.snapshot()['docs'][self.root/'assets/move_anims.json'];self.assertEqual(doc['moves'][row['name']]['entry'],doc['moves']['EMBER']['entry'])
    def test_custom_sprite_same_batch_and_deletion_protection(self):
        import studio_assets
        bundle=dict(version=1,id='particle-test',name='Particle',palette=['#000000','#ff0000']+['#ffffff']*14,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='spark',name='Spark',width=8,height=8,frames=[[1]*64,[0]*64])])
        name='STUDIO_CUSTOM_PARTICLE';row=a.record_template('moves','EMBER',name)
        row['animation_steps']=[dict(kind='custom_particle',asset=bundle['id'],sprite='spark',side='target',x=5,y=-3,duration=24,frame_ticks=4)]
        ops=[dict(action='create',table='moves',id=name,value=row),dict(action='create',table='assets',id=bundle['id'],value=bundle)]
        before=a.read()['revision'];preview=animation.preview(row['animation_steps'],dict(tilesets=[bundle]));self.assertEqual(a.read()['revision'],before)
        self.assertEqual(preview['assets']['tilesets'][0]['sprites'][0]['frames'],bundle['sprites'][0]['frames'])
        self.assertNotIn('tiles',preview['assets']['tilesets'][0])
        with self.assertRaises(ValueError):animation.preview(row['animation_steps'])
        a.save(dict(operations=ops),a.read()['revision']);doc=a.snapshot()['docs'][self.root/'assets/move_anims.json']
        self.assertEqual(doc['labels'][doc['moves'][name]['entry']][0],['createsprite','StudioSprite:particle-test:spark:4',1,2,5,-3,24])
        empty=copy.deepcopy(bundle);empty['sprites']=[]
        with self.assertRaisesRegex(ValueError,'像素精灵不存在'):studio_assets.save(self.root,empty,studio_assets.read(self.root,bundle['id'])['revision'])
        with self.assertRaisesRegex(ValueError,'像素精灵不存在'):a.plan([dict(action='put',table='assets',id=bundle['id'],value=empty)])
        a.save(dict(operations=[dict(action='put',table='assets',id=bundle['id'],value=empty),dict(action='delete',table='moves',id=name,save_policy='forget')]),a.read()['revision'])
        self.assertEqual(studio_assets.read(self.root,bundle['id'])['value']['sprites'],[])

    def test_background_steps_catalog_cleanup_and_validation(self):
        self.assertIn(3,animation.backgrounds())
        steps=[dict(kind='background',id=3,fade=True),dict(kind='delay',frames=8),dict(kind='background',id=0,fade=False)]
        self.assertEqual(animation.compile(steps),[['fadetobg',3],['waitbgfadein'],['delay',8],['changebg',0],['waitforvisualfinish'],['changebg',0],['end']])
        row=a.record_template('moves','EMBER','STUDIO_BACKGROUND');row['animation_steps']=steps
        a.save(dict(operations=[dict(action='create',table='moves',id=row['name'],value=row)]),a.read()['revision'])
        self.assertEqual(a.projected_record('moves',row['name'],[])['value']['animation_steps'],steps)
        for step in [dict(kind='background',id=True,fade=True),dict(kind='background',id=255,fade=False),dict(kind='background',id=3,fade='yes')]:
            with self.assertRaises(ValueError):animation.compile([step])

    def test_malformed_sequences_reject_without_write(self):
        before=a.read()['revision']
        for steps in ([],[dict(kind='particle',preset=[],side='target')],[dict(kind='particle',preset='missing',side='target')],[dict(kind='delay',frames=True)],[dict(kind='delay',frames=0)],[dict(kind='wait',extra=1)],[dict(kind='delay',frames=600)]*7,[dict(kind='wait')]*65):
            with self.subTest(steps=steps),self.assertRaises(ValueError):animation.compile(steps)
        self.assertEqual(a.read()['revision'],before)

    def test_palette_compile_transaction_and_invalid_steps(self):
        step=dict(kind='palette',scope='target',color='#ff0080',start=0,end=16,delay=2)
        commands=animation.compile([step,dict(kind='delay',frames=12)])
        self.assertEqual(commands[1],['createsprite','gSimplePaletteBlendSpriteTemplate',0,5,4,2,0,16,31|(16<<10)])
        self.assertEqual(commands[-3:], [['createsprite','gSimplePaletteBlendSpriteTemplate',0,5,127,0,0,0,0],['waitforvisualfinish'],['end']])
        for scope,(_,mask) in animation.PALETTE_SCOPES.items():
            self.assertEqual(animation.compile([dict(step,scope=scope)])[1][4],mask)
        row=a.record_template('moves','EMBER','STUDIO_PALETTE');row['animation_steps']=[step]
        a.save(dict(operations=[dict(action='create',table='moves',id=row['name'],value=row)]),a.read()['revision'])
        self.assertEqual(a.projected_record('moves',row['name'],[])['value']['animation_steps'],[step])
        doc=a.snapshot()['docs'][self.root/'assets/move_anims.json']
        self.assertEqual(doc['labels'][doc['moves'][row['name']]['entry']],animation.compile([step]))
        before=a.read()['revision']
        for key,value in [('scope',[]),('scope','all'),('color','#fff'),('color',3),('start',True),('end',17),('delay',-1),('delay',31)]:
            with self.subTest(key=key,value=value),self.assertRaises(ValueError):animation.compile([dict(step,**{key:value})])
        with self.assertRaises(ValueError):animation.compile([dict(step,delay=30)]*4)
        self.assertEqual(a.read()['revision'],before)

if __name__=='__main__':unittest.main()
