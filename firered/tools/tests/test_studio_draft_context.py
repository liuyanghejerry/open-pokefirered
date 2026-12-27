"""Map relationships resolve browser-only records without writing source content."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest,shutil
import firered_studio as studio
import studio_content_tools as content
import studio_links as links
import test_studio_new_game as setup
from check_studio_assistant_script_catalog import hashes
from studio_lifecycle_fixture import plan as lifecycle_plan
class DraftContextTests(unittest.TestCase):
 def setUp(self):
  original=studio.ROOT;setup.NewGameTests.setUp(self)
  for name in ('crates','assets/maps'):
   path=self.root/name;path.unlink();shutil.copytree(original/name,path)
 tearDown=setup.NewGameTests.tearDown
 def staged(self):
  def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
  p=lifecycle_plan();p['operations'] += [op('text.create','Studio_Context_Text',value='Draft context.$'),op('script.dialogue','Studio_Context_Script',text='Studio_Context_Text'),op('npc.create','Custom_Lifecycle',local_id='LOCALID_CONTEXT',graphics_id='OBJ_EVENT_GFX_BOY',x=5,y=4,script='Studio_Context_Script')];return content.preview(p)['drafts']
 def test_new_map_pending_npc_script_text_and_hooks_resolve_without_writes(self):
  staged=self.staged();before=hashes(self.root);result=links.context(studio,'Custom_Lifecycle','objects',0,dict(drafts=staged));rows={(r['table'],r['id']):r for r in result['records']};self.assertEqual(rows['events','Custom_Lifecycle']['value']['objects'][0]['script'],'Studio_Context_Script');self.assertIn(('scripts','Studio_Context_Script'),rows);self.assertIn(('texts','Studio_Context_Text'),rows);self.assertIn(('map-scripts','Studio_Lifecycle_Load'),rows);self.assertEqual(rows['texts','Studio_Context_Text']['revision'],'new');self.assertTrue(rows['texts','Studio_Context_Text']['draft']);self.assertIn('Studio_Context_Script',result['script_choices']);self.assertEqual(before,hashes(self.root))
 def test_source_undo_restores_old_relationships_and_deleted_choices_disappear(self):
  staged=self.staged();content.save_batch(staged);ctx=links.context(studio,'Custom_Lifecycle','objects',0);self.assertFalse(any(r.get('draft') for r in ctx['records']));d=content.read_target('scripts','Studio_Context_Script');d['value']={'_studio_delete':True};result=links.context(studio,'Custom_Lifecycle','objects',0,dict(drafts=[d]));self.assertNotIn('Studio_Context_Script',result['script_choices']);self.assertFalse(any(r['id']=='Studio_Context_Script' for r in result['records']));self.assertIn('Studio_Context_Script',links.context(studio,'Custom_Lifecycle','objects',0)['script_choices'])
 def test_active_text_snapshot_is_used_and_stale_relevant_snapshot_rejects(self):
  staged=self.staged();active=copy.deepcopy(next(d for d in staged if d['table']=='texts' and d['id']=='Studio_Context_Text'));active['value']='Edited in place.$';result=links.context(studio,'Custom_Lifecycle','objects',0,dict(drafts=staged,**active));self.assertEqual(next(r['value'] for r in result['records'] if r['id']=='Studio_Context_Text'),'Edited in place.$');active['revision']='stale'
  with self.assertRaises(FileExistsError):links.context(studio,'Custom_Lifecycle','objects',0,dict(drafts=[d for d in staged if d['id']!='Studio_Context_Text'],**active))
 def test_new_map_property_and_binding_revisions_match_saving_api(self):
  staged=self.staged();result=links.context(studio,'Custom_Lifecycle','map',0,dict(drafts=staged));bindings=next(r for r in result['records'] if r['table']=='map-bindings');self.assertEqual(bindings['revision'],content.read_target('map-bindings','Custom_Lifecycle')['revision']);settings=next(r for r in result['records'] if r['table']=='map-settings');self.assertEqual(settings['revision'],content.read_target('map-settings','Custom_Lifecycle')['revision']);self.assertTrue(settings['value']['map_type'])
 def test_pending_hook_choices_include_new_scripts_and_exclude_removed_or_condition_tables(self):
  staged=self.staged();script=next(d for d in staged if d['table']=='scripts' and d['id']=='Studio_Context_Script');removed=copy.deepcopy(script);removed['id']='Studio_Context_Removed';removed['value']={'_studio_delete':True};condition=copy.deepcopy(script);condition['id']='Studio_Context_Condition';condition['value']={'runnable':True,'stmts':{'Studio_Context_Condition':[['map_script_2',['VAR_STUDIO_EVENT','0','Studio_Context_Script']]]}};staged.extend([removed,condition]);before=hashes(self.root)
  result=links.context(studio,'Custom_Lifecycle','map',0,dict(drafts=staged));bindings=next(r for r in result['records'] if r['table']=='map-bindings');choices=bindings['choices']['script'];self.assertIn('Studio_Context_Script',choices);self.assertIn('Studio_Lifecycle_Load',choices);self.assertNotIn(removed['id'],choices);self.assertNotIn(condition['id'],choices);self.assertTrue(bindings['requires_workspace']);self.assertEqual(before,hashes(self.root))
 def test_pending_settings_keep_template_previews_without_copying_bindings(self):
  staged=self.staged();parent=next(d for d in staged if d['table']=='maps');result=links.context(studio,parent['id'],'map',0,dict(drafts=staged));settings=next(r for r in result['records'] if r['table']=='map-settings');template=studio.read_record('map-settings',parent['value']['template_map']);self.assertEqual(settings['resources'],template['resources']);self.assertTrue(settings['requires_workspace'])
if __name__=='__main__':unittest.main()
