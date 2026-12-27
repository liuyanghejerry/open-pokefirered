import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,unittest
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
from test_studio_record_removal import RecordRemovalTests

class TextRenameTests(unittest.TestCase):
    setUp=RecordRemovalTests.setUp
    tearDown=RecordRemovalTests.tearDown
    op=RecordRemovalTests.op
    plan=RecordRemovalTests.plan
    def test_all_script_tables_and_current_text_draft(self):
        old='Studio_Delete_Text';new='Studio_Renamed_Text'
        content.save_batch(self.plan(self.op('script.trainer','Studio_Rename_Trainer',trainer='YOUNGSTER_BEN',intro=old,defeat=old,after=old))['drafts'])
        for table in ('map-scripts','trigger-scripts'):
            name='Studio_Rename_'+table.replace('-','_')
            content.save_batch(self.plan(self.op('script.program',table+':'+name,stmts={name:[['msgbox',[old,'MSGBOX_DEFAULT']],['end',[]]]}))['drafts'])
        record=content.read_target('texts',old);record['value']='Updated draft.$'
        before={t:studio.table_root(t)[1] for t in ('texts','scripts','map-scripts','trigger-scripts')}
        proposal=content.preview({'operations':[self.op('text.rename',old,name=new)]},{'drafts':[record]})
        self.assertEqual({t:studio.table_root(t)[1] for t in before},before)
        self.assertEqual(len(proposal['drafts']),6)
        content.save_batch(proposal['drafts'])
        self.assertNotIn(old,studio.table_root('texts')[3]);self.assertEqual(studio.table_root('texts')[3][new],'Updated draft.$')
        for table in ('scripts','map-scripts','trigger-scripts'):
            rows=studio.table_root(table)[3]
            changed=[r for name,r in rows.items() if name.startswith(('Studio_Delete','Studio_Rename'))]
            self.assertTrue(changed)
            for r in changed:self.assertTrue(any(args[0]==new for commands in r['stmts'].values() for op,args in commands if op=='msgbox'))
        trainer=studio.table_root('scripts')[3]['Studio_Rename_Trainer']['stmts']['Studio_Rename_Trainer']
        self.assertEqual(trainer[2][1][1:],[new,new])
    def test_conflicts_engine_refs_and_partial_save_are_safe(self):
        old='Studio_Delete_Text';new='Studio_Renamed_Text'
        for source,target in ((old,old),(old,'Text_PutItemAway'),('Text_PutItemAway',new)):
            with self.assertRaises(ValueError):self.plan(self.op('text.rename',source,name=target))
        proposal=self.plan(self.op('text.rename',old,name=new))
        deletion=next(d for d in proposal['drafts'] if d['id']==old)
        before=studio.table_root('texts')[1]
        with self.assertRaises(ValueError):content.save_batch([deletion])
        self.assertEqual(studio.table_root('texts')[1],before)
        real=studio.save_record
        def fail(table,*args,**kwargs):
            if table=='scripts':raise OSError('script write failed')
            return real(table,*args,**kwargs)
        with patch.object(studio,'save_record',side_effect=fail):
            with self.assertRaises(OSError):content.save_batch(proposal['drafts'])
        self.assertEqual(studio.table_root('texts')[1],before)

if __name__=='__main__':unittest.main()
