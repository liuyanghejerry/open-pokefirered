import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content

class RecordRemovalTests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory();self.root=Path(self.tmp.name)
        (self.root/'crates').symlink_to(studio.ROOT/'crates');(self.root/'assets').mkdir()
        for p in (studio.ROOT/'assets').iterdir():
            if p.name in ('editor','text','scripts'):shutil.copytree(p,self.root/'assets'/p.name)
            else:(self.root/'assets'/p.name).symlink_to(p)
        self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
        content.save_batch(content.preview({'operations':[self.op('text.create','Studio_Delete_Text',value='Unused dialogue.$'),self.op('script.dialogue','Studio_Delete_Script',text='Studio_Delete_Text')]})['drafts'])
    def tearDown(self):self.patch.stop();self.tmp.cleanup()
    def op(self,tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
    def plan(self,*ops):return content.preview({'operations':list(ops)})
    def test_references_and_whole_group_delete(self):
        with self.assertRaisesRegex(ValueError,'objects.json'):
            self.plan(self.op('record.remove','texts:Studio_Delete_Text'))
        before={table:studio.table_root(table)[1] for table in ('scripts','texts')}
        proposal=self.plan(self.op('record.remove','texts:Studio_Delete_Text'),self.op('record.remove','scripts:Studio_Delete_Script'))
        self.assertEqual({t:studio.table_root(t)[1] for t in before},before)
        content.save_batch(proposal['drafts'])
        self.assertNotIn('Studio_Delete_Text',studio.table_root('texts')[3]);self.assertNotIn('Studio_Delete_Script',studio.table_root('scripts')[3])
        with self.assertRaises(FileExistsError):content.save_batch(proposal['drafts'])
    def test_npc_and_engine_references_block_direct_save(self):
        studio.create_map('Custom_DeleteRefs','PalletTown',8,8,0x3001)
        content.save_batch(self.plan(self.op('npc.create','Custom_DeleteRefs',local_id='LOCALID_DELETE',graphics_id='OBJ_EVENT_GFX_BOY',x=3,y=3,script='Studio_Delete_Script'))['drafts'])
        old=studio.read_record('scripts','Studio_Delete_Script')
        with self.assertRaisesRegex(ValueError,'events:Custom_DeleteRefs'):
            studio.save_record('scripts','Studio_Delete_Script',{'_studio_delete':True},old['revision'])
        refs=studio.studio_record_removal.references(studio,'texts','Text_PutItemAway')
        self.assertTrue(any('game.rs:' in r for r in refs),refs)
        with self.assertRaises(ValueError):self.plan(self.op('record.remove','texts:Text_PutItemAway'))
    def test_removing_map_hook_and_script_together(self):
        name='Studio_Delete_Load'
        content.save_batch(self.plan(self.op('script.program','map-scripts:'+name,stmts={name:[['end',[]]]}),self.op('map.bind-script','PalletTown',tag='on_load',script=name))['drafts'])
        with self.assertRaisesRegex(ValueError,'map_scripts.json'):
            self.plan(self.op('record.remove','map-scripts:'+name))
        value=self.plan(self.op('map.bind-script','PalletTown',tag='on_load',script=None),self.op('record.remove','map-scripts:'+name))
        content.save_batch(value['drafts']);self.assertNotIn(name,studio.table_root('map-scripts')[3])
    def test_reference_created_after_preview_blocks_save(self):
        proposal=self.plan(self.op('record.remove','texts:Studio_Delete_Text'),self.op('record.remove','scripts:Studio_Delete_Script'))
        studio.create_map('Custom_LateReference','PalletTown',8,8,0x3001)
        content.save_batch(self.plan(self.op('npc.create','Custom_LateReference',local_id='LOCALID_LATE',graphics_id='OBJ_EVENT_GFX_BOY',x=3,y=3,script='Studio_Delete_Script'))['drafts'])
        with self.assertRaisesRegex(ValueError,'events:Custom_LateReference'):content.save_batch(proposal['drafts'])
        self.assertIn('Studio_Delete_Text',studio.table_root('texts')[3]);self.assertIn('Studio_Delete_Script',studio.table_root('scripts')[3])
    def test_trigger_script_deletion_updates_counts(self):
        name='Studio_Delete_Trigger'
        content.save_batch(self.plan(self.op('script.program','trigger-scripts:'+name,stmts={name:[['end',[]]]}))['drafts'])
        old=studio.table_root('trigger-scripts')[2]['compiled']
        content.save_batch(self.plan(self.op('record.remove','trigger-scripts:'+name))['drafts'])
        doc=studio.table_root('trigger-scripts')[2];self.assertEqual(doc['compiled'],old-1);self.assertEqual(doc['triggers'],len(doc['scripts']))
    def test_atomic_rollback_on_second_delete_failure(self):
        proposal=self.plan(self.op('record.remove','texts:Studio_Delete_Text'),self.op('record.remove','scripts:Studio_Delete_Script'))
        before={t:studio.table_root(t)[1] for t in ('texts','scripts')};original=studio.studio_record_removal.save
        def fail(adapter,table,*args,**kwargs):
            if table=='scripts':raise OSError('injected deletion failure')
            return original(adapter,table,*args,**kwargs)
        with patch.object(studio.studio_record_removal,'save',side_effect=fail),self.assertRaises(OSError):content.save_batch(proposal['drafts'])
        self.assertEqual({t:studio.table_root(t)[1] for t in before},before)

if __name__=='__main__':unittest.main()
