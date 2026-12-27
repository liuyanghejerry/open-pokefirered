import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content

class MoveTests(unittest.TestCase):
    def setUp(self):
        original=studio.ROOT;self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name)
        (self.root/'assets').mkdir();(self.root/'crates').symlink_to(original/'crates')
        for src in (original/'assets').iterdir():
            dst=self.root/'assets'/src.name
            if src.name in ('pokedex.json','move_anims.json','trainers.json'):shutil.copy2(src,dst)
            else:dst.symlink_to(src)
        self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
        self.before={name:(self.root/'assets'/name).read_bytes() for name in ('pokedex.json','move_anims.json','trainers.json')}
    def tearDown(self):self.patch.stop();self.temp.cleanup()
    def plan(self):
        def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
        return content.preview(dict(operations=[op('move.create','CUSTOM_STRIKE',template='TACKLE',changes=dict(power=80)),op('trainer.party','0',party=[dict(species='PIKACHU',level=20,iv=0,moves=['CUSTOM_STRIKE'])])]))
    def test_move_display_name_roundtrip_and_template_identity(self):
        native=studio.read_record('moves','POISON_STING');self.assertEqual(native['value']['display'],'');self.assertEqual(native['choices']['move_display_default'],'POISON STING')
        native['value']['display']='VENOM PIN';studio.save_record('moves','POISON_STING',native['value'],native['revision'])
        clone=studio.studio_moves.create(studio,'CUSTOM_PIN','POISON_STING');self.assertEqual(clone['display'],'');self.assertEqual(clone['name'],'CUSTOM_PIN')
        clone=studio.studio_moves.create(studio,'CUSTOM_NAMED','TACKLE',dict(display='ZEN STRIKE'));studio.save_record('moves','CUSTOM_NAMED',clone,'new');r=studio.read_record('moves','CUSTOM_NAMED');self.assertEqual(r['value']['display'],'ZEN STRIKE');self.assertEqual(r['value']['name'],'CUSTOM_NAMED')
        r['value']['display']='';studio.save_record('moves','CUSTOM_NAMED',r['value'],r['revision']);self.assertEqual(studio.read_record('moves','CUSTOM_NAMED')['value']['display'],'')
    def test_bad_display_name_never_changes_source(self):
        before=(self.root/'assets/pokedex.json').read_bytes()
        for label in [None,True,'A'*13,'×'*9,' NAME','NAME ','bad\nname','新招式']:
            with self.subTest(label=label):
                with self.assertRaises(ValueError):studio.studio_moves.create(studio,'CUSTOM_BAD_NAME','TACKLE',dict(display=label))
        self.assertEqual((self.root/'assets/pokedex.json').read_bytes(),before)

    def test_move_description_template_native_override_and_empty_roundtrip(self):
        native=studio.read_record('moves','TACKLE');self.assertEqual(native['value']['description'],json.loads((studio.ROOT/'assets/summary/move_text.json').read_text())['TACKLE'])
        v=studio.studio_moves.create(studio,'CUSTOM_EXPLAINED','TACKLE',dict(description='A careful strike.\nNo added effects.'))
        studio.save_record('moves','CUSTOM_EXPLAINED',v,'new');self.assertEqual(studio.read_record('moves','CUSTOM_EXPLAINED')['value']['description'],v['description'])
        native=studio.read_record('moves','TACKLE');native['value']['description']='A plain tackle.';studio.save_record('moves','TACKLE',native['value'],native['revision']);self.assertEqual(studio.read_record('moves','TACKLE')['value']['description'],'A plain tackle.')
        saved=studio.read_record('moves','CUSTOM_EXPLAINED');saved['value']['description']='';studio.save_record('moves','CUSTOM_EXPLAINED',saved['value'],saved['revision']);self.assertEqual(studio.read_record('moves','CUSTOM_EXPLAINED')['value']['description'],'')
    def test_description_bad_lines_width_and_glyphs_reject_without_writes(self):
        before=(self.root/'assets/pokedex.json').read_bytes()
        for text in [None,123,'a\n'*4,'W'*50,'新招式','bad\ttext']:
            with self.subTest(text=text):
                with self.assertRaises(ValueError):studio.studio_moves.create(studio,'CUSTOM_BAD_TEXT','TACKLE',dict(description=text))
        self.assertEqual((self.root/'assets/pokedex.json').read_bytes(),before)

    def test_authored_stat_change_roundtrip_and_restore_native(self):
        changes=dict(effect='EFFECT_STUDIO_STAT',stat_change=dict(stat='sp_def',stages=3))
        value=studio.studio_moves.create(studio,'CUSTOM_FOCUS','SWORDS_DANCE',changes)
        studio.save_record('moves','CUSTOM_FOCUS',value,'new')
        record=studio.read_record('moves','CUSTOM_FOCUS')
        self.assertEqual(record['value']['stat_change'],changes['stat_change'])
        record['value']['stat_change']['stages']=-2
        studio.validate_record_value('moves',value,record['value'])
        studio.save_record('moves','CUSTOM_FOCUS',record['value'],record['revision'])
        record=studio.read_record('moves','CUSTOM_FOCUS');record['value'].pop('stat_change')
        record['value']['effect']='EFFECT_ATTACK_UP_2'
        studio.validate_record_value('moves',value,record['value'])
        studio.save_record('moves','CUSTOM_FOCUS',record['value'],record['revision'])
        self.assertNotIn('stat_change',studio.read_record('moves','CUSTOM_FOCUS')['value'])

    def test_ai_authored_stat_preview_save_is_atomic(self):
        args=dict(template='GROWL',changes=dict(effect='EFFECT_STUDIO_STAT',stat_change=dict(stat='speed',stages=-3)))
        plan=dict(operations=[dict(tool='move.create',target='CUSTOM_SLOW',args_json=json.dumps(args))])
        proposal=content.preview(plan)
        for name,raw in self.before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)
        content.save_batch(proposal['drafts'])
        value=studio.read_record('moves','CUSTOM_SLOW')['value']
        self.assertEqual(value['stat_change'],dict(stat='speed',stages=-3))
        self.assertEqual(value['target'],8)
        self.assertFalse(value['target_user'])

    def test_ordered_multi_stat_roundtrip_and_atomic_validation(self):
        changes=[dict(stat='sp_atk',stages=2),dict(stat='sp_def',stages=1),dict(stat='speed',stages=-1)]
        v=studio.studio_moves.create(studio,'CUSTOM_MULTI_FOCUS','SWORDS_DANCE',dict(effect='EFFECT_STUDIO_STAT',stat_change=changes))
        studio.save_record('moves','CUSTOM_MULTI_FOCUS',v,'new')
        r=studio.read_record('moves','CUSTOM_MULTI_FOCUS');self.assertEqual(r['value']['stat_change'],changes)
        r['value']['stat_change'].pop(0);studio.save_record('moves','CUSTOM_MULTI_FOCUS',r['value'],r['revision'])
        self.assertEqual(studio.read_record('moves','CUSTOM_MULTI_FOCUS')['value']['stat_change'],changes[1:])
        before=(self.root/'assets/pokedex.json').read_bytes()
        bads=[[],changes+[changes[0]],[dict(stat='hp',stages=1)],[dict(stat='attack',stages=0)],changes*3]
        for bad in bads:
            with self.subTest(bad=bad):
                with self.assertRaises(ValueError):studio.studio_moves.create(studio,'CUSTOM_BAD_MULTI','SWORDS_DANCE',dict(effect='EFFECT_STUDIO_STAT',stat_change=bad))
        self.assertEqual((self.root/'assets/pokedex.json').read_bytes(),before)
        with self.assertRaises(ValueError):studio.studio_moves.create(studio,'CUSTOM_BAD_FOES','GROWL',dict(effect='EFFECT_STUDIO_STAT',stat_change=changes))

    def test_authored_stat_invalid_config_never_writes(self):
        base=studio.read_record('moves','SWORDS_DANCE')['value']
        base.update(effect='EFFECT_STUDIO_STAT',stat_change=dict(stat='attack',stages=2))
        cases=[dict(stat_change=v) for v in (None,{},dict(stat='hp',stages=1),dict(stat='attack',stages=True),dict(stat='attack',stages=0),dict(stat='attack',stages=7),dict(stat='attack',stages=1,extra=1))]
        cases += [dict(power=20),dict(secondary_effect_chance=30),dict(target_user=False),dict(target=8),dict(effect='EFFECT_ATTACK_UP_2')]
        for changes in cases:
            with self.subTest(changes=changes):
                value=copy.deepcopy(base);value.update(changes)
                with self.assertRaises(ValueError):studio.studio_moves.validate(studio,value)
        for name,raw in self.before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)

    def test_native_move_preview_rejects_invalid_effect_and_pp_without_writes(self):
        for path,value in [('effect','NOT_AN_ENGINE_EFFECT'),('pp',65),('secondary_effect_chance',101)]:
            with self.subTest(path=path):
                with self.assertRaises(ValueError):
                    content.preview(dict(operations=[dict(tool='record.patch',target='moves:TACKLE',args_json=json.dumps(dict(path=[path],value=value)))]))
                for name,raw in self.before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)
        proposal=content.preview(dict(operations=[dict(tool='record.patch',target='moves:TACKLE',args_json=json.dumps(dict(path=['effect'],value='EFFECT_POISON_HIT')))]))
        self.assertEqual(proposal['drafts'][0]['value']['effect'],'EFFECT_POISON_HIT')
    def test_effect_picker_matches_accepted_effect_catalog(self):
        expected=sorted({m['effect'] for m in studio.table_root('moves')[3]})
        self.assertEqual(studio.field_choices()['effect'],expected)
        move=studio.studio_moves.create(studio,'CUSTOM_EFFECT_PICK','TACKLE',dict(effect='EFFECT_POISON_HIT',secondary_effect_chance=30))
        self.assertEqual(move['effect'],'EFFECT_POISON_HIT')
        with self.assertRaisesRegex(ValueError,'未知招式效果'):
            studio.studio_moves.create(studio,'CUSTOM_EFFECT_BAD','TACKLE',dict(effect='NOT_AN_ENGINE_EFFECT'))
    def test_new_move_and_party_atomic_batch(self):
        proposal=self.plan()
        for name,raw in self.before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)
        content.save_batch(list(reversed(proposal['drafts'])))
        old=json.loads(self.before['pokedex.json']);new=json.loads((self.root/'assets/pokedex.json').read_text())
        self.assertEqual(new['moves'][:-1],old['moves']);self.assertEqual(new['species'],old['species'])
        move=studio.read_record('moves','CUSTOM_STRIKE')['value'];self.assertEqual(move['power'],80);self.assertEqual(move['animation'],'TACKLE')
        animations=json.loads((self.root/'assets/move_anims.json').read_text())
        self.assertEqual(animations['moves']['CUSTOM_STRIKE'],dict(entry=animations['moves']['TACKLE']['entry'],id=len(old['moves'])))
        self.assertEqual(studio.read_record('trainers','0')['value']['party'][0]['moves'],['CUSTOM_STRIKE'])
        with self.assertRaises(FileExistsError):self.plan()
    def test_batch_failure_restores_data_and_animation(self):
        proposal=self.plan();save=studio.save_record
        def fail(table,*args,**kwargs):
            if table=='trainers':raise OSError('late failure')
            return save(table,*args,**kwargs)
        with patch.object(studio,'save_record',side_effect=fail):
            with self.assertRaises(OSError):content.save_batch(proposal['drafts'])
        for name,raw in self.before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)
    def test_animation_write_failure_rolls_back_move(self):
        move=studio.studio_moves.create(studio,'CUSTOM_STRIKE','TACKLE');write=studio.write_checked
        def fail(path,*args):
            if path.name=='move_anims.json':raise OSError('animation failure')
            return write(path,*args)
        with patch.object(studio,'write_checked',side_effect=fail):
            with self.assertRaises(OSError):studio.save_record('moves','CUSTOM_STRIKE',move,'new')
        for name,raw in self.before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)
    def test_animation_alias_is_flattened(self):
        first=studio.studio_moves.create(studio,'CUSTOM_FIRST','TACKLE')
        studio.save_record('moves','CUSTOM_FIRST',first,'new')
        second=studio.studio_moves.create(studio,'CUSTOM_SECOND','TACKLE',dict(animation='CUSTOM_FIRST'))
        self.assertEqual(second['animation'],'TACKLE')
        studio.save_record('moves','CUSTOM_SECOND',second,'new')
        first=studio.read_record('moves','CUSTOM_FIRST');first['value']['animation']='EMBER'
        studio.save_record('moves','CUSTOM_FIRST',first['value'],first['revision'])
        animations=json.loads((self.root/'assets/move_anims.json').read_text())['moves']
        self.assertEqual(animations['CUSTOM_SECOND']['entry'],'Move_TACKLE')
        self.assertEqual(studio.read_record('moves','CUSTOM_SECOND')['value']['animation'],'TACKLE')

    def test_native_animation_change_restore_and_stale_conflict(self):
        original=studio.read_record('moves','TACKLE');native=json.loads(self.before['move_anims.json'])['moves']
        plan=dict(operations=[dict(tool='record.patch',target='moves:TACKLE',args_json=json.dumps(dict(path=['animation'],value='EMBER')))])
        proposal=content.preview(plan);content.save_batch(proposal['drafts'])
        record=studio.read_record('moves','TACKLE');expected=copy.deepcopy(original['value']);expected['animation']='EMBER'
        self.assertEqual(record['value'],expected)
        saved=json.loads((self.root/'assets/move_anims.json').read_text())
        self.assertEqual(saved['moves']['TACKLE']['entry'],native['EMBER']['entry'])
        self.assertEqual(saved['moves']['TACKLE']['id'],native['TACKLE']['id'])
        self.assertEqual(saved['studio_sources']['TACKLE'],native['TACKLE'])
        self.assertEqual(record['resources']['cards'],studio.read_record('moves','EMBER')['resources']['cards'])
        with self.assertRaises(FileExistsError):studio.save_record('moves','TACKLE',original['value'],original['revision'])
        record['value']['animation']='TACKLE';studio.save_record('moves','TACKLE',record['value'],record['revision'])
        restored=json.loads((self.root/'assets/move_anims.json').read_text())
        self.assertEqual(restored['moves']['TACKLE'],native['TACKLE'])
        self.assertEqual(studio.read_record('moves','TACKLE')['resources']['cards'],original['resources']['cards'])

    def test_two_remapped_native_sources_remain_independent(self):
        original=json.loads(self.before['move_anims.json'])['moves']
        for name,animation in [('TACKLE','EMBER'),('EMBER','WATER_GUN'),('TACKLE','EMBER')]:
            record=studio.read_record('moves',name);record['value']['animation']=animation
            studio.save_record('moves',name,record['value'],record['revision'])
        animations=json.loads((self.root/'assets/move_anims.json').read_text())
        self.assertEqual(animations['moves']['TACKLE']['entry'],original['EMBER']['entry'])
        self.assertEqual(animations['moves']['EMBER']['entry'],original['WATER_GUN']['entry'])

    def test_invalid_and_duplicate_identifiers_and_references(self):
        for name in ('bad name','lowercase','TACKLE','../bad'):
            with self.assertRaises((ValueError,FileExistsError)):studio.studio_moves.create(studio,name,'TACKLE')
        for changes in (dict(animation='MISSING'),dict(effect='UNKNOWN'),dict(pp=0),dict(power=256),dict(secondary_effect_chance=101)):
            with self.assertRaises(ValueError):studio.studio_moves.create(studio,'CUSTOM_STRIKE','TACKLE',changes)
        data=studio.read_record('moves','TACKLE');data['value']['name']='OTHER'
        with self.assertRaises(ValueError):studio.save_record('moves','TACKLE',data['value'],data['revision'])

if __name__=='__main__':unittest.main()
