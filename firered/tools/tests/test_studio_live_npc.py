import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
import studio_content_tools as content,firered_studio as studio,studio_npcs,studio_links,studio_ow,studio_resources
import test_studio_record_removal as base
import studio_live_npc_fixture as fixture
class LiveNpcTests(unittest.TestCase):
 setUp=base.RecordRemovalTests.setUp
 tearDown=base.RecordRemovalTests.tearDown
 op=base.RecordRemovalTests.op
 def test_pending_existing_and_new_ow_script_promoted_and_saved(self):
  content.save_batch(content.preview(fixture.seed())['drafts']);p=content.preview(fixture.pending());ctx=dict(drafts=p['drafts']);bundles=[d['value']for d in p['drafts']if d['table']=='assets'];opts=studio_npcs.options(studio.ROOT,bundles)
  for asset in [fixture.BUNDLE,'new_live_npc']:self.assertIn('OBJ_EVENT_GFX_'+studio_ow.name(asset,'walker').upper(),[g['id']for g in opts['graphics']])
  proposal=content.preview(dict(operations=fixture.create_ops()),ctx);self.assertEqual({(d['table'],d['id'])for d in proposal['drafts']},{('events',fixture.MAP),('assets',fixture.BUNDLE),('assets','new_live_npc'),('scripts','Studio_Live_Npc_Script'),('texts','Studio_Live_Npc_Text')})
  event=next(d for d in proposal['drafts']if d['table']=='events');linked=studio_links.context(studio,fixture.MAP,'objects',0,dict(drafts=proposal['drafts']));record=next(r for r in linked['records']if r['table']=='events');self.assertIn('OBJ_EVENT_GFX_'+studio_ow.name('new_live_npc','walker').upper(),record['choices']['graphics_id']);content.save_batch(proposal['drafts']);saved=studio.read_record('events',fixture.MAP)['value'];self.assertEqual(saved,event['value']);cards=studio_resources.npc_sprites(studio.ROOT,saved);self.assertEqual(len(cards),2);self.assertEqual(content.read_target('assets',fixture.BUNDLE)['value']['sprites'][0]['frames'][0][17],3)
 def test_modified_existing_script_is_promoted_with_pending_text(self):
  content.save_batch(content.preview(fixture.seed())['drafts']);content.save_batch(content.preview(dict(operations=[fixture.op('text.create','Studio_Saved_Npc_Text',value='Old.$'),fixture.op('script.dialogue','Studio_Saved_Npc_Script',text='Studio_Saved_Npc_Text')]))['drafts'])
  pending=content.preview(fixture.pending());record=content.read_target('scripts','Studio_Saved_Npc_Script');value=copy.deepcopy(record['value']);found=False
  for rows in value['stmts'].values():
   for command,args in rows:
    if command=='msgbox':args[0]='Studio_Live_Npc_Text';found=True
  self.assertTrue(found);ctx=dict(drafts=[*pending['drafts'],dict(record,value=value)]);ops=fixture.create_ops();args=json.loads(ops[0]['args_json']);args['script']='Studio_Saved_Npc_Script';ops[0]['args_json']=json.dumps(args);p=content.preview(dict(operations=ops),ctx);self.assertIn(('scripts','Studio_Saved_Npc_Script'),{(d['table'],d['id'])for d in p['drafts']});content.save_batch(p['drafts']);self.assertEqual(content.read_target('scripts','Studio_Saved_Npc_Script')['value'],value)
if __name__=='__main__':unittest.main()
