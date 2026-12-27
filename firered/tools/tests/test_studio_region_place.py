"""Independent region placement: no invented connections, native preservation, atomic save."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
import studio_regions as regions
import test_studio_new_game as fixtures
from check_studio_assistant_script_catalog import hashes

def op(tool,selector,**args):return dict(tool=tool,target=selector,args_json=json.dumps(args))
class RegionPlaceTests(unittest.TestCase):
 setUp=fixtures.NewGameTests.setUp
 tearDown=fixtures.NewGameTests.tearDown
 def add_secondary_region(self,region_id='outlands'):
  current=regions.read();val=copy.deepcopy(current['value'])
  val['regions'].append(dict(id=region_id,name='外岛',positions={}))
  regions.save(val,current['revision'])
 def test_several_new_maps_receive_independent_final_membership(self):
  self.add_secondary_region('outlands')
  before=regions.read()['value'];proposal=content.preview(dict(operations=[op('map.create','Custom_Place_A',template='PalletTown',width=12,height=10,fill=0x3001),op('map.create','Custom_Place_B',template='PalletTown',width=8,height=8,fill=0x3001),op('region.place','Custom_Place_A',region='kanto',x=4000,y=-20),op('region.place','Custom_Place_B',region='outlands',x=-10000,y=10000)]));self.assertNotIn('Custom_Place_A',studio.map_registry());content.save_batch(proposal['drafts']);after=regions.read()['value'];self.assertEqual(after['links'],before['links'])
  for r in before['regions']:
   saved=next(v for v in after['regions'] if v['id']==r['id'])
   for name,position in r['positions'].items():self.assertEqual(saved['positions'][name],position)
  self.assertEqual(next(r for r in after['regions'] if r['id']=='kanto')['positions']['Custom_Place_A'],dict(x=4000,y=-20));self.assertEqual(next(r for r in after['regions'] if r['id']=='outlands')['positions']['Custom_Place_B'],dict(x=-10000,y=10000))
 def test_move_existing_map_changes_membership_once_without_topology_change(self):
  self.add_secondary_region('outlands')
  before=regions.read()['value'];content.save_batch(content.preview(dict(operations=[op('region.place','PalletTown',region='outlands',x=50,y=-30)]))['drafts']);after=regions.read()['value'];self.assertEqual(after['links'],before['links']);self.assertEqual(sum('PalletTown' in r['positions'] for r in after['regions']),1);self.assertEqual(next(r for r in after['regions'] if r['id']=='outlands')['positions']['PalletTown'],dict(x=50,y=-30))
 def test_invalid_identity_or_coordinates_never_write(self):
  before=hashes(self.root)
  for name,args in [('MISSING',dict(region='kanto',x=0,y=0)),('PalletTown',dict(region='missing',x=0,y=0)),* [('PalletTown',dict(region='kanto',x=x,y=0)) for x in [-10001,10001,1.5,True]]]:
   with self.subTest(name=name,args=args),self.assertRaises(ValueError):content.preview(dict(operations=[op('region.place',name,**args)]))
  self.assertEqual(before,hashes(self.root))
 def test_placing_pending_map_promotes_new_npc_dialogue_dependencies(self):
  staged=content.preview(dict(operations=[op('map.create','Custom_Place_A',template='PalletTown',width=12,height=10,fill=0x3001),op('text.create','Studio_Place_Text',value='Our new map.$'),op('script.dialogue','Studio_Place_Script',text='Studio_Place_Text'),op('npc.create','Custom_Place_A',local_id='LOCALID_PLACED',graphics_id='OBJ_EVENT_GFX_BOY',x=5,y=4,script='Studio_Place_Script')]))
  proposal=content.preview(dict(operations=[op('region.place','Custom_Place_A',region='kanto',x=4000,y=-20)]),dict(drafts=staged['drafts']));self.assertEqual({d['table'] for d in proposal['drafts']},{'maps','events','scripts','texts','regions'});content.save_batch(proposal['drafts']);self.assertEqual(studio.read_record('events','Custom_Place_A')['value']['objects'][0]['script'],'Studio_Place_Script')
 def test_pending_map_placement_failure_rolls_back(self):
  proposal=content.preview(dict(operations=[op('map.create','Custom_Place_A',template='PalletTown',width=12,height=10,fill=0x3001),op('region.place','Custom_Place_A',region='kanto',x=4000,y=-20)]));before=hashes(self.root)
  with patch.object(regions,'save',side_effect=OSError('placement save failed')),self.assertRaises(OSError):content.save_batch(proposal['drafts'])
  self.assertEqual(before,hashes(self.root));self.assertNotIn('Custom_Place_A',studio.map_registry())
if __name__=='__main__':unittest.main()
