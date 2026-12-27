import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
from pathlib import Path
from unittest.mock import patch
import test_studio_authoring_transactions as fixtures
import firered_studio as studio
import studio_authoring as authoring

PRINTER='CeladonCity_GameCorner_EventScript_PhotoPrinter'
class ScriptCatalogTests(unittest.TestCase):
    def setUp(self):
        fixtures.ContentTransactionTests.setUp(self)
        for name in ('triggers.json','map_scripts.json'):
            (self.root/'assets/scripts'/name).write_bytes((self.real/'assets/scripts'/name).read_bytes())
    tearDown=fixtures.ContentTransactionTests.tearDown
    def changed(self):
        record=copy.deepcopy(authoring.snapshot()['tables']['scripts'][PRINTER])
        for rows in record['stmts'].values():
            for row in rows:
                if row[0] in ('checkmoney','removemoney'):row[1][0]='60'
        return record
    def test_catalog_read_edit_and_clone_keep_native_ownership(self):
        self.assertIn(PRINTER,{r['id'] for r in studio.records('scripts')})
        self.assertEqual(studio.read_record('scripts',PRINTER)['source'],'assets/scripts/triggers.json')
        self.assertEqual(authoring.record_template('scripts',PRINTER,PRINTER),studio.read_record('scripts',PRINTER)['value'])
        before=json.loads((self.root/'assets/scripts/objects.json').read_text())['scripts']
        ops=[dict(action='put',table='scripts',id=PRINTER,value=self.changed()),dict(action='clone',table='scripts',id='STUDIO_PRINTER_COPY',template=PRINTER)]
        plan=authoring.plan(ops)
        self.assertIn(self.root/'assets/scripts/triggers.json',plan['writes'])
        self.assertNotIn(PRINTER,plan['writes'][self.root/'assets/scripts/objects.json']['scripts'])
        authoring.save({'operations':ops},plan['revision'])
        objects=json.loads((self.root/'assets/scripts/objects.json').read_text())['scripts']
        self.assertEqual({k:v for k,v in objects.items() if k!='STUDIO_PRINTER_COPY'},before)
        self.assertEqual(studio.read_record('scripts',PRINTER)['value'],self.changed())
        self.assertIn('STUDIO_PRINTER_COPY',objects)
    def test_map_callback_write_preserves_binding_table(self):
        name='CeladonCity_GameCorner_OnLoad';path=self.root/'assets/scripts/map_scripts.json'
        before=json.loads(path.read_text());record=copy.deepcopy(authoring.snapshot()['tables']['scripts'][name])
        record['stmts'][name].insert(0,['setvar',['VAR_STUDIO_CALLBACK_TEST','1']])
        ops=[dict(action='put',table='scripts',id=name,value=record)]
        authoring.save({'operations':ops},authoring.read()['revision'])
        after=json.loads(path.read_text())
        self.assertEqual(after['maps'],before['maps']);self.assertEqual(after['scripts'][name],record)
        self.assertNotIn(name,json.loads((self.root/'assets/scripts/objects.json').read_text())['scripts'])

    def test_native_file_participates_in_revision_and_rollback(self):
        ops=[dict(action='put',table='scripts',id=PRINTER,value=self.changed())]
        revision=authoring.read()['revision'];path=self.root/'assets/scripts/triggers.json'
        path.write_text(path.read_text()+'\n')
        with self.assertRaises(FileExistsError):authoring.save({'operations':ops},revision)
        before={p:p.read_bytes() for p in (self.root/'assets/scripts').glob('*.json')}
        replace=Path.replace;calls=0
        def fail_second(src,dest):
            nonlocal calls
            calls+=1
            if calls==2:raise OSError('injected write failure')
            return replace(src,dest)
        with patch.object(Path,'replace',fail_second):
            with self.assertRaises(OSError):authoring.save({'operations':ops},authoring.read()['revision'])
        for p,raw in before.items():self.assertEqual(p.read_bytes(),raw)
    def test_standalone_edit_and_map_callback_references(self):
        old=studio.read_record('scripts',PRINTER)
        studio.save_record('scripts',PRINTER,self.changed(),old['revision'])
        doc=json.loads((self.root/'assets/scripts/triggers.json').read_text())
        self.assertIn(PRINTER,doc['studio_authored_scripts'])
        self.assertEqual(doc['scripts'][PRINTER],self.changed())
        name='CeladonCity_GameCorner_OnLoad'
        self.assertIn(name,authoring.snapshot()['tables']['scripts'])
        refs=authoring.reference_report(name)['references']
        self.assertTrue(any(r.get('source')=='assets/scripts/map_scripts.json' and r['path'][0]=='maps' for r in refs))

if __name__=='__main__':unittest.main()
