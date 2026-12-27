import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,unittest
import studio_npcs as npcs
import firered_studio as studio
import studio_content_tools as content
import test_studio_new_game as fixture


def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))


class IdentityTests(unittest.TestCase):
 def test_names_and_numbers_preserve_native_order_and_are_idempotent(self):
  old=dict(objects=[dict(x=3,y=4),dict(local_id='ALREADY',object_id=8,x=5,y=6)],retired_objects=[dict(local_id='LOCALID_STUDIO_NATIVE_1',object_id=7)],warps=[dict(x=1,y=1)])
  result=npcs.identify(old);self.assertEqual(result['objects'][0],dict(local_id='LOCALID_STUDIO_NATIVE_1_2',object_id=1,x=3,y=4));self.assertEqual(result['objects'][1],old['objects'][1]);self.assertEqual(npcs.identify(result),result);self.assertNotIn('local_id',old['objects'][0]);self.assertEqual(npcs.identity_shape(old,result),result)
 def test_ambiguous_numbers_or_names_never_renumber(self):
  for events in [dict(objects=[dict(object_id=2),{}]),dict(objects=[dict(object_id=255)]),dict(objects=[dict(object_id=True)]),dict(objects=[dict(local_id='DUP'),dict(local_id='DUP')]),dict(objects=[{}],retired_objects=[dict(local_id='OLD',object_id=1)])]:
   before=copy.deepcopy(events)
   with self.subTest(events=events),self.assertRaises(ValueError):npcs.identify(events)
   self.assertEqual(events,before)
 def test_identity_shape_rejects_arbitrary_names_or_numbers(self):
  old=dict(objects=[dict(x=1,y=1),dict(x=2,y=2)]);valid=npcs.identify(old)
  for field,value in [('local_id','CHANGED'),('object_id',9)]:
   bad=copy.deepcopy(valid);bad['objects'][0][field]=value
   with self.subTest(field=field),self.assertRaises(ValueError):npcs.identity_shape(old,bad)
  removed=copy.deepcopy(valid);removed['objects'].pop(0)
  with self.assertRaisesRegex(ValueError,'先保存'):npcs.identity_shape(old,removed)
 def test_existing_named_removal_still_uses_removal_validator(self):
  old=dict(objects=[dict(local_id='A'),dict(local_id='B')]);value=dict(objects=[dict(local_id='B',object_id=2)])
  self.assertEqual(npcs.identity_shape(old,value),old)


class UnlabeledNpcIdentityTests(unittest.TestCase):
 def setUp(self):
  fixture.NewGameTests.setUp(self)
  self.name='Custom_Unlabeled_Npcs';studio.create_map(self.name,'PalletTown',20,18,0x3001)
  raw_events=dict(objects=[dict(graphics_id='OBJ_EVENT_GFX_BOY',x=5,y=5,movement_type='MOVEMENT_TYPE_FACE_DOWN',script='PalletTown_EventScript_FatMan',flag='0'),dict(graphics_id='OBJ_EVENT_GFX_WOMAN_1',x=8,y=5,movement_type='MOVEMENT_TYPE_FACE_DOWN',script='PalletTown_EventScript_SignLady',flag='0')],warps=[],coord_events=[],bg_events=[],connections=[])
  layer=studio.studio_layouts.entry(self.root,self.name);layer['events_json']=json.dumps(raw_events);studio.studio_layouts.put(self.root,self.name,layer)
  self.original=content.read_target('events',self.name)
 def tearDown(self):fixture.NewGameTests.tearDown(self)
 def test_identify_and_move_same_group_then_save_reload(self):
  before=copy.deepcopy(self.original['value']);self.assertTrue(any(not n.get('local_id') for n in before['objects']))
  p=content.preview(dict(operations=[op('npc.identify',self.name),op('npc.update',self.name,local_id='LOCALID_STUDIO_NATIVE_1',changes=dict(x=7,y=5))]));row=next(d for d in p['drafts'] if d['table']=='events');self.assertEqual(row['before'],before);self.assertEqual(row['value']['objects'][0]['object_id'],1);self.assertEqual((row['value']['objects'][0]['x'],row['value']['objects'][0]['y']),(7,5));content.save_batch(p['drafts']);saved=content.read_target('events',self.name);self.assertEqual(saved['value'],row['value'])
  for i,(old,new) in enumerate(zip(before['objects'],saved['value']['objects'])):
   self.assertEqual(new['object_id'],old.get('object_id',i+1));self.assertEqual(new['script'],old['script']);self.assertEqual(new.get('text'),old.get('text'))
  self.assertEqual(before['warps'],saved['value']['warps'])
  with self.assertRaises(FileExistsError):content.save_batch(p['drafts'])
 def test_identity_save_is_metadata_only_and_tampering_rejected(self):
  p=content.preview(dict(operations=[op('npc.identify',self.name)]));row=p['drafts'][0]
  for old,new in zip(self.original['value']['objects'],row['value']['objects']):self.assertEqual({k:v for k,v in new.items() if k not in ('local_id','object_id')},old)
  bad=copy.deepcopy(row);bad['value']['objects'][0]['object_id']=99
  with self.assertRaises(ValueError):content.save_batch([bad])
  self.assertEqual(content.read_target('events',self.name)['value'],self.original['value']);content.save_batch(p['drafts']);self.assertEqual(content.read_target('events',self.name)['value'],row['value'])

if __name__=='__main__':unittest.main()
