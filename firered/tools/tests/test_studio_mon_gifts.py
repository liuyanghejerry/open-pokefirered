"""Held-item gift forms and once-only Pokémon gift templates share manual/AI guards."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
import firered_studio as studio
import studio_content_tools as content
import studio_mon_gifts as gifts
import test_studio_new_game as setup

def args():return dict(species='EEVEE',level=25,held_item='POTION',received='Studio_Mon_Received',boxed='Studio_Mon_Boxed',after='Studio_Mon_After',full='Studio_Mon_Full')
def plan():
 ops=[dict(tool='text.create',target=id,args_json=json.dumps(dict(value=text))) for id,text in [('Studio_Mon_Received','Your new friend is ready.$'),('Studio_Mon_Boxed','Your friend went to the PC.$'),('Studio_Mon_After','We already met.$'),('Studio_Mon_Full','Make room for a friend.$')]];ops.append(dict(tool='script.mon-gift',target='Studio_Mon_Gift',args_json=json.dumps(args())));return dict(operations=ops)
class MonGiftTests(unittest.TestCase):
 setUp=setup.NewGameTests.setUp
 tearDown=setup.NewGameTests.tearDown
 def test_catalog_exposes_held_item_form_and_variable_level(self):
  catalog=studio.studio_script_flow.commands(studio.ROOT);self.assertEqual(catalog['givemon']['arities'],[2,3]);self.assertEqual(catalog['givemon']['forms']['3'][2],'ITEM_NONE')
  for level in ['25','0x19','VAR_STUDIO_GIFT_LEVEL']:
   value=dict(gap=None,runnable=True,studio_flow=True,stmts={'Gift':[['givemon',['SPECIES_EEVEE',level,'ITEM_POTION']],['end',[]]]});studio.studio_script_flow.validate_program(studio.ROOT,value,name='Gift')
  for level in ['0','101','-1','garbage']:
   value['stmts']['Gift'][0][1][1]=level
   with self.assertRaisesRegex(ValueError,'赠送等级'):studio.studio_script_flow.validate_program(studio.ROOT,value,name='Gift')
 def test_template_success_and_full_paths_and_atomic_save(self):
  result=content.preview(plan());script=next(d['value'] for d in result['drafts'] if d['table']=='scripts');rows=script['stmts']['Studio_Mon_Gift'];self.assertEqual(rows[3],['givemon',['SPECIES_EEVEE','25','ITEM_POTION']]);self.assertEqual(rows[4],['goto_if_eq',['VAR_RESULT','2','Studio_Mon_Gift_Full']]);self.assertEqual(rows[5][0],'setflag');content.save_batch(result['drafts']);self.assertEqual(studio.read_record('scripts','Studio_Mon_Gift')['value'],script)
 def test_unknown_resources_and_missing_text_rejected(self):
  for field,value in [('species','STUDIO_MISSING'),('held_item','STUDIO_MISSING'),('received','Studio_Missing')]:
   p=plan();a=args();a[field]=value;p['operations'][-1]['args_json']=json.dumps(a)
   with self.subTest(field=field),self.assertRaises(ValueError):content.preview(p)
 def test_new_species_and_held_item_are_accepted_and_promoted(self):
  p=plan();a=args();a.update(species='STUDIO_GIFT_MON',held_item='STUDIO_GIFT_HELD');p['operations']=[dict(tool='species.create',target='STUDIO_GIFT_MON',args_json=json.dumps(dict(template='EEVEE'))),dict(tool='item.create',target='STUDIO_GIFT_HELD',args_json=json.dumps(dict(template='POTION'))),*p['operations']];p['operations'][-1]['args_json']=json.dumps(a);staged=content.preview(p);gift=next(d for d in staged['drafts'] if d['table']=='scripts');context=dict(drafts=staged['drafts']);follow=content.preview(dict(operations=[dict(tool='record.patch',target='scripts:Studio_Mon_Gift',args_json=json.dumps(dict(path=['stmts','Studio_Mon_Gift',3,1,1],value='30')))]),context);keys={(d['table'],d['id']) for d in follow['drafts']};self.assertIn(('species','STUDIO_GIFT_MON'),keys);self.assertIn(('items','STUDIO_GIFT_HELD'),keys);content.save_batch(follow['drafts'])
 def test_invalid_level_and_reuse_are_rejected(self):
  for value in [0,101,True,'25']:
   a=args();a['level']=value
   with self.assertRaises(ValueError):gifts.script('Gift',a)
  content.save_batch(content.preview(plan())['drafts'])
  with self.assertRaises(FileExistsError):content.preview(plan())
if __name__=='__main__':unittest.main()
