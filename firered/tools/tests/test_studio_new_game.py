import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content

def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
class NewGameTests(unittest.TestCase):
 def setUp(self):
  original=studio.ROOT;self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name);(self.root/'assets').mkdir();(self.root/'crates').symlink_to(original/'crates')
  for src in (original/'assets').iterdir():
   dst=self.root/'assets'/src.name
   if src.name in (*studio.studio_species.FILES,'items.json','item_icons.json','move_anims.json','trainers.json'):shutil.copy2(src,dst)
   elif src.name in ('editor','scripts','text'):shutil.copytree(src,dst)
   else:dst.symlink_to(src)
  self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
 def tearDown(self):self.patch.stop();self.temp.cleanup()
 def config(self):return copy.deepcopy(studio.read_record('new-game','overview')['value'])
 def test_default_and_manual_roundtrip(self):
  r=studio.read_record('new-game','overview');self.assertFalse(r['value']['enabled']);r['value']['money']=4321;studio.save_record('new-game','overview',r['value'],r['revision']);self.assertEqual(studio.read_record('new-game','overview')['value']['money'],4321)
 def test_same_batch_new_dependencies_and_pending_promotion(self):
  p=content.preview(dict(operations=[op('map.create','Custom_Start',template='PalletTown',width=12,height=10,fill=0x3001),op('species.create','CUSTOM_START_MON',template='RATTATA'),op('move.create','CUSTOM_START_MOVE',template='TACKLE'),op('item.create','CUSTOM_START_ITEM',template='POTION',changes=dict(heal=35))]))
  v=self.config();v.update(enabled=True,intro='skip',spawn=dict(map='Custom_Start',x=3,y=3,facing='left'),party=[dict(species='CUSTOM_START_MON',level=8,moves=['CUSTOM_START_MOVE'],held_item='POTION')],bag=[dict(item='CUSTOM_START_ITEM',quantity=3),dict(item='TM27',quantity=2),dict(item='TM_CASE',quantity=7)])
  proposal=content.preview(dict(operations=[op('new-game.configure','overview',**v)]),dict(drafts=p['drafts']));self.assertEqual({d['table'] for d in proposal['drafts']},{'new-game','maps','species','moves','items'});content.save_batch(proposal['drafts']);self.assertEqual(studio.read_record('new-game','overview')['value'],v)
  with self.assertRaisesRegex(ValueError,'引用|出生|删除'):content.preview(dict(operations=[op('record.remove','maps:Custom_Start')]))
 def test_invalid_values_do_not_write(self):
  r=studio.read_record('new-game','overview');p=studio.table_root('new-game')[0];before=p.read_bytes();cases=[]
  for field,value in [('money',-1),('coins',10000),('enabled',1),('party',[dict(species='RATTATA',level=101,moves=[],held_item='NONE')]),('bag',[dict(item='POTION',quantity=1000)]),('pc_items',[dict(item='MISSING',quantity=1)])]:
   v=self.config();v[field]=value;cases.append(v)
  for name in ['TOO LONG NAME','新玩家',' NAME']:
   v=self.config();v['identity']['name']=name;cases.append(v)
  v=self.config();v['spawn']['x']=65535;cases.append(v)
  v=self.config();v['party']=[dict(species='MISSING',level=5,moves=[],held_item='NONE')];cases.append(v)
  v=self.config();v['bag']=[dict(item='POTION',quantity=1)]*2;cases.append(v)
  for v in cases:
   with self.subTest(value=v),self.assertRaises(ValueError):studio.save_record('new-game','overview',v,r['revision'])
  self.assertEqual(before,p.read_bytes())
 def test_final_map_resize_or_collision_cannot_invalidate_birth_tile(self):
  p=content.preview(dict(operations=[op('map.create','Custom_Start',template='PalletTown',width=12,height=10,fill=0x3001)]));content.save_batch(p['drafts']);v=self.config();v.update(enabled=True,spawn=dict(map='Custom_Start',x=9,y=7,facing='down'));r=studio.read_record('new-game','overview');studio.save_record('new-game','overview',v,r['revision']);m=studio.read_map('Custom_Start');changed=copy.deepcopy(m['blocks']);changed[7*12+9]|=0x400
  with self.assertRaises(ValueError):studio.save_map('Custom_Start',changed,m['revision'],m['width'],m['height'],m['extra'],m['border_fill'])
 def test_linked_save_failure_restores_map_and_startup(self):
  v=self.config();v.update(enabled=True,spawn=dict(map='Custom_Start',x=3,y=3,facing='down'))
  p=content.preview(dict(operations=[op('map.create','Custom_Start',template='PalletTown',width=12,height=10,fill=0x3001),op('new-game.configure','overview',**v)]));names=['editor/map-layouts.json','editor/new-game.json'];before={n:(self.root/'assets'/n).read_bytes() for n in names};write=studio.write_checked
  def fail(path,*args):
   if path.name=='new-game.json':raise OSError('startup write failure')
   return write(path,*args)
  with patch.object(studio,'write_checked',side_effect=fail),self.assertRaises(OSError):content.save_batch(p['drafts'])
  self.assertEqual(before,{n:(self.root/'assets'/n).read_bytes() for n in names});self.assertNotIn('Custom_Start',studio.map_registry())
 def test_referenced_entities_require_migration_and_allow_same_batch_retirement(self):
  ops=[op('species.create','CUSTOM_START_MON',template='RATTATA'),op('move.create','CUSTOM_START_MOVE',template='TACKLE'),op('item.create','CUSTOM_START_ITEM',template='POTION')];content.save_batch(content.preview(dict(operations=ops))['drafts']);v=self.config();v['party']=[dict(species='CUSTOM_START_MON',level=8,moves=['CUSTOM_START_MOVE'],held_item='NONE')];v['bag']=[dict(item='CUSTOM_START_ITEM',quantity=1)];r=studio.read_record('new-game','overview');studio.save_record('new-game','overview',v,r['revision'])
  for table,name in [('species','CUSTOM_START_MON'),('moves','CUSTOM_START_MOVE'),('items','CUSTOM_START_ITEM')]:
   with self.assertRaisesRegex(ValueError,'仍被引用'):content.preview(dict(operations=[op('record.remove',table+':'+name)]))
  v['party']=[];v['bag']=[];index=next(i for i,r in enumerate(studio.table_root('items')[3]) if r['name']=='CUSTOM_START_ITEM');ops=[op('record.patch','new-game:overview',path=[],value=v),op('record.remove','species:CUSTOM_START_MON'),op('record.remove','moves:CUSTOM_START_MOVE'),op('record.remove','items:'+str(index))];content.save_batch(content.preview(dict(operations=ops))['drafts']);self.assertEqual(studio.read_record('new-game','overview')['value']['party'],[])
 def test_birth_map_can_be_migrated_and_removed_in_one_group(self):
  p=content.preview(dict(operations=[op('map.create','Custom_Start',template='PalletTown',width=12,height=10,fill=0x3001)]));content.save_batch(p['drafts']);v=self.config();v['spawn']=dict(map='Custom_Start',x=3,y=3,facing='down');r=studio.read_record('new-game','overview');studio.save_record('new-game','overview',v,r['revision']);v['spawn']=dict(map='PalletTown_PlayersHouse_2F',x=6,y=6,facing='down');p=content.preview(dict(operations=[op('record.patch','new-game:overview',path=[],value=v),op('record.remove','maps:Custom_Start')]));content.save_batch(p['drafts']);self.assertNotIn('Custom_Start',studio.map_registry())
 def test_story_manual_ai_and_legacy_compatibility(self):
  r=studio.read_record('new-game','overview');self.assertIn('FLAG_SYS_POKEDEX_GET',r['choices']['flags']);self.assertIn('VAR_STARTER_MON',r['choices']['vars'])
  v=self.config();v['story']=dict(flags=[dict(name='FLAG_SYS_POKEDEX_GET',value=True),dict(name='FLAG_STUDIO_GATE',value=False)],vars=[dict(name='VAR_STARTER_MON',value=1),dict(name='VAR_STUDIO_CHAPTER',value=23)])
  content.save_batch(content.preview(dict(operations=[op('new-game.configure','overview',**v)]))['drafts']);self.assertEqual(self.config(),v)
  old=copy.deepcopy(v);del old['story']
  with self.assertRaisesRegex(ValueError,'story'):content.preview(dict(operations=[op('new-game.configure','overview',**old)]))
  v['story']=dict(flags=[],vars=[]);content.save_batch(content.preview(dict(operations=[op('new-game.configure','overview',**v)]))['drafts'])
  r=studio.read_record('new-game','overview');studio.save_record('new-game','overview',old,r['revision']);self.assertNotIn('story',self.config())
 def test_story_invalid_state_rejected_without_write(self):
  r=studio.read_record('new-game','overview');p=studio.table_root('new-game')[0];before=p.read_bytes()
  cases=[dict(flags=[dict(name='FLAG_TYPO',value=True)],vars=[]),dict(flags=[dict(name='FLAG_SYS_POKEDEX_GET',value=1)],vars=[]),dict(flags=[dict(name='FLAG_STUDIO_GATE',value=True)]*2,vars=[])]
  for key in ['VAR_TEMP_0','VAR_0x8004','VAR_RESULT','VAR_LAST_TALKED','VAR_MAP_SCENE_TYPO']:
   cases.append(dict(flags=[],vars=[dict(name=key,value=1)]))
  for val in [-1,65536,True]:cases.append(dict(flags=[],vars=[dict(name='VAR_STUDIO_CHAPTER',value=val)]))
  for story in cases:
   v=self.config();v['story']=story
   with self.subTest(story=story),self.assertRaises(ValueError):studio.save_record('new-game','overview',v,r['revision'])
  self.assertEqual(p.read_bytes(),before)
 def test_record_patch_and_stale_revision(self):
  r=studio.read_record('new-game','overview');p=content.preview(dict(operations=[op('record.patch','new-game:overview',path=['money'],value=7654)]));content.save_batch(p['drafts']);self.assertEqual(studio.read_record('new-game','overview')['value']['money'],7654)
  with self.assertRaises(FileExistsError):studio.save_record('new-game','overview',r['value'],r['revision'])
 def test_storage_boxes_default_choices_and_targeted_patch_roundtrip(self):
  r=studio.read_record('new-game','overview');self.assertEqual(r['value']['storage_boxes'],[dict(name='BOX'+str(i+1),wallpaper=i%4) for i in range(14)]);self.assertEqual([w['id'] for w in r['choices']['wallpapers']],list(range(16)));self.assertTrue(all(w['image'].startswith('data:image/png;base64,') for w in r['choices']['wallpapers']))
  p=content.preview(dict(operations=[op('record.patch','new-game:overview',path=['storage_boxes',0,'name'],value='FOREST'),op('record.patch','new-game:overview',path=['storage_boxes',0,'wallpaper'],value=11)]));content.save_batch(p['drafts']);expected=copy.deepcopy(r['value']);expected['storage_boxes'][0]=dict(name='FOREST',wallpaper=11);self.assertEqual(self.config(),expected)
 def test_invalid_storage_boxes_do_not_write(self):
  r=studio.read_record('new-game','overview');p=studio.table_root('new-game')[0];before=p.read_bytes();cases=[]
  for boxes in [[],r['value']['storage_boxes'][:13],r['value']['storage_boxes']+[dict(name='BOX15',wallpaper=0)]]:
   v=copy.deepcopy(r['value']);v['storage_boxes']=boxes;cases.append(v)
  for field,n in [('name',''),('name','123456789'),('name',' BOX'),('name','盒子'),('wallpaper',16),('wallpaper',-1),('wallpaper',True)]:
   v=copy.deepcopy(r['value']);v['storage_boxes'][0][field]=n;cases.append(v)
  for v in cases:
   with self.subTest(boxes=v['storage_boxes']),self.assertRaises(ValueError):studio.save_record('new-game','overview',v,r['revision'])
  self.assertEqual(before,p.read_bytes())
 def test_legacy_storage_omission_cannot_discard_saved_custom_defaults(self):
  r=studio.read_record('new-game','overview');legacy=copy.deepcopy(r['value']);legacy.pop('storage_boxes');studio.save_record('new-game','overview',legacy,r['revision'])
  r=studio.read_record('new-game','overview');r['value']['storage_boxes'][1]=dict(name='SKY BOX',wallpaper=11);studio.save_record('new-game','overview',r['value'],r['revision']);fresh=studio.read_record('new-game','overview');before=studio.table_root('new-game')[0].read_bytes()
  with self.assertRaisesRegex(ValueError,'storage_boxes'):studio.save_record('new-game','overview',legacy,fresh['revision'])
  self.assertEqual(before,studio.table_root('new-game')[0].read_bytes());restored=copy.deepcopy(fresh['value']);restored['storage_boxes']=studio.studio_new_game.default_boxes();studio.save_record('new-game','overview',restored,fresh['revision']);self.assertEqual(self.config()['storage_boxes'],restored['storage_boxes'])
 def test_wallpaper_reference_cache_is_isolated_and_refreshes_source_changes(self):
  first=studio.studio_new_game.wallpaper_choices(studio);original=first[0]['image'];first[0]['image']='changed client data';self.assertEqual(studio.studio_new_game.wallpaper_choices(studio)[0]['image'],original)
  directory=self.root/'assets/pokemon_storage';source=directory.resolve();directory.unlink();shutil.copytree(source,directory);before=studio.studio_new_game.wallpaper_choices(studio)[0]['image'];p=directory/'wallpapers/forest.bin';raw=bytearray(p.read_bytes());i=next(i for i in range(0,len(raw),4) if raw[i+3]);raw[i:i+3]=b'\xff\x00\xff';p.write_bytes(raw);self.assertNotEqual(studio.studio_new_game.wallpaper_choices(studio)[0]['image'],before)
if __name__=='__main__':unittest.main()
