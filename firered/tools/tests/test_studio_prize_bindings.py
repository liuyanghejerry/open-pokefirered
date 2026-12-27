import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
import test_studio_prizes as prize_tests
import firered_studio as studio
import studio_content_tools as content
MAP='Custom_Prize_Hall'
def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
def plan():
 ops=[op('map.create',MAP,template='PalletTown',width=10,height=8,fill=0x3001),op('text.create','Studio_Prize_Closed',value='The counter is closed.$'),op('script.dialogue','Studio_Prize_Fallback',text='Studio_Prize_Closed')]
 for kind,x in [('mons',3),('items',5),('tms',7)]:ops.append(op('npc.create',MAP,local_id='LOCALID_PRIZE_'+kind.upper(),graphics_id='OBJ_EVENT_GFX_GENTLEMAN',x=x,y=3,script='Studio_Prize_Fallback'))
 ops.append(op('prizes.replace',MAP,mons={'RATTATA':dict(coins=50,level=12)},items={'POTION':20},tms={'TM13':70},order=dict(mons=['RATTATA'],items=['POTION'],tms=['TM13'])))
 for kind in ('mons','items','tms'):ops.append(op('npc.bind-prize',MAP,local_id='LOCALID_PRIZE_'+kind.upper(),kind=kind))
 return dict(operations=ops)
class PrizeBindingTests(prize_tests.PrizeTests):
 def test_complete_new_map_config_and_three_bindings_save_and_unbind(self):
  result=content.preview(plan());self.assertEqual({d['table'] for d in result['drafts']},{'maps','events','texts','scripts','prizes'})
  content.save_batch(list(reversed(result['drafts'])))
  events=studio.read_record('events',MAP)['value'];self.assertEqual([n['prize_counter'] for n in events['objects']],['mons','items','tms']);self.assertTrue(all(n['script']=='Studio_Prize_Fallback' for n in events['objects']))
  content.save_batch(content.preview(dict(operations=[op('npc.bind-prize',MAP,local_id='LOCALID_PRIZE_MONS',kind=None)]))['drafts'])
  self.assertNotIn('prize_counter',studio.read_record('events',MAP)['value']['objects'][0]);self.assertEqual(studio.read_record('prizes',MAP)['value']['mons']['RATTATA']['level'],12)
 def test_pending_prizes_promoted_with_binding_and_late_failure_rolls_back(self):
  from unittest.mock import patch
  base=plan();base['operations']=[o for o in base['operations'] if o['tool'] not in ('prizes.replace','npc.bind-prize')];content.save_batch(content.preview(base)['drafts'])
  saved=content.read_target('prizes',MAP);saved['value']=dict(mons={'RATTATA':dict(coins=50,level=12)},items={},tms={},order=dict(mons=['RATTATA'],items=[],tms=[]))
  proposal=content.preview(dict(operations=[op('npc.bind-prize',MAP,local_id='LOCALID_PRIZE_MONS',kind='mons')]),dict(drafts=[saved]));self.assertEqual({d['table'] for d in proposal['drafts']},{'events','prizes'})
  paths=[self.root/'assets/prizes.json',self.root/'assets/editor/map-layouts.json'];before=[p.read_bytes() for p in paths];save=studio.save_record
  def fail(table,*args,**kw):
   if table=='events':raise OSError('late bind failure')
   return save(table,*args,**kw)
  with patch.object(studio,'save_record',side_effect=fail):
   with self.assertRaises(OSError):content.save_batch(proposal['drafts'])
  self.assertEqual([p.read_bytes() for p in paths],before);content.save_batch(proposal['drafts']);self.assertEqual(studio.read_record('events',MAP)['value']['objects'][0]['prize_counter'],'mons')
 def test_unknown_kind_missing_config_and_unknown_npc_reject(self):
  p=plan();p['operations']=[o for o in p['operations'] if o['tool']!='prizes.replace']
  with self.assertRaisesRegex(ValueError,'同地图奖品配置'):content.preview(p)
  p=plan();p['operations'][-1]['args_json']=json.dumps(dict(local_id='LOCALID_PRIZE_TMS',kind='bad'))
  with self.assertRaises(ValueError):content.preview(p)
  p=plan();p['operations'][-1]['args_json']=json.dumps(dict(local_id='NO_SUCH_NPC',kind='tms'))
  with self.assertRaises(ValueError):content.preview(p)
 def test_new_map_removal_cleans_only_its_own_prizes(self):
  native=studio.read_record('prizes','CeladonCity_GameCorner_PrizeRoom')['value'];content.save_batch(content.preview(plan())['drafts'])
  proposal=content.preview(dict(operations=[op('record.remove','maps:'+MAP)]));content.save_batch(proposal['drafts'])
  self.assertIsNone(studio.read_record('prizes',MAP)['value']);self.assertEqual(studio.read_record('prizes','CeladonCity_GameCorner_PrizeRoom')['value'],native)
if __name__=='__main__':unittest.main()
