import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import shutil
import tempfile
from pathlib import Path
import unittest
from unittest.mock import patch
import studio_authoring as authoring
import studio_packages as packages
import test_studio_authoring_transactions as transactions


class PackageTests(unittest.TestCase):
    def setUp(self):
        self.fixture=transactions.ContentTransactionTests();self.fixture.setUp()
        self.ops=self.fixture.operations();self.revision=authoring.read()['revision']
    def tearDown(self):self.fixture.tearDown()

    def test_large_package_and_ai_batch_share_limit_and_atomic_validation(self):
        import json
        import studio_content_tools as tools
        # Linked NPC/script/text records plus enough additions to exceed the old cap.
        extra=[dict(action='create',table='texts',id=f'Studio_Bulk_Text_{i}',value=f'Line {i}.$') for i in range(125)]
        ops=self.ops+extra;package=packages.export(ops,self.revision,'Large chapter')
        current=[dict(action='create',table='texts',id='Studio_Bulk_Preserved',value='Keep.$')]
        result=packages.preview(package,current,self.revision)
        self.assertTrue(result['ok']);self.assertEqual(result['added'],129)
        context=authoring.read();context['value']['operations']=current
        plan=dict(operations=[dict(tool='content.batch',target='project',args_json=json.dumps(dict(operations=ops)))])
        preview=tools.preview(plan,context)['drafts'][0]
        self.assertEqual(preview['value']['operations'],result['operations'])
        before=packages.base_manifest();bad=copy.deepcopy(result['operations']);bad[-1]['id']=bad[-2]['id']
        with self.assertRaises(ValueError):authoring.save(dict(operations=bad),self.revision)
        self.assertEqual(packages.base_manifest(),before)
        authoring.save(dict(operations=result['operations']),result['revision'])
        state=authoring.snapshot();self.assertIn(extra[-1]['id'],state['tables']['texts']);self.assertIn('Studio_Bulk_Preserved',state['tables']['texts'])
        self.assertEqual(state['events']['PalletTown']['objects'][-1]['script'],'Studio_Test_Script')

    def test_transaction_limit_is_shared_and_combined_draft_is_bounded(self):
        # Use a small patched budget to test boundary semantics without huge fixtures.
        with patch.object(authoring,'MAX_OPERATIONS',4):
            package=packages.export(self.ops,self.revision)
            self.assertTrue(packages.preview(package)['ok'])
            extra=dict(action='create',table='texts',id='Studio_Overflow',value='Overflow.$')
            with self.assertRaisesRegex(ValueError,'1–4'):packages.preview(package,[extra],self.revision)
            with self.assertRaisesRegex(ValueError,'1–4'):packages.export(self.ops+[extra],self.revision)
            bad=copy.deepcopy(package);bad['operations'].append(extra)
            with self.assertRaisesRegex(ValueError,'1–4'):packages.preview(bad)

    def test_roundtrip_merge_save_and_reimport_conflict(self):
        package=packages.export(self.ops,self.revision,'新训练师章节')
        before=packages.base_manifest()
        current=[dict(action='create',table='texts',id='Studio_Existing_Draft',value='Keep me.$')]
        result=packages.preview(package,current,self.revision)
        self.assertTrue(result['ok']);self.assertEqual(result['added'],4)
        self.assertEqual(result['operations'][0],current[0]);self.assertEqual(packages.base_manifest(),before)
        # Imported content uses the real save transaction in this isolated fixture.
        authoring.save(dict(operations=result['operations']),result['revision'])
        actual=authoring.snapshot();self.assertIn('Studio_Test_Text',actual['tables']['texts']);self.assertIn('Studio_Existing_Draft',actual['tables']['texts'])
        self.assertEqual(actual['events']['PalletTown']['objects'][-1]['script'],'Studio_Test_Script')
        conflict=packages.preview(package);self.assertFalse(conflict['ok']);self.assertEqual(conflict['conflicts'][0]['kind'],'base_changed')

    def test_overlap_stale_and_legacy_do_not_replace_draft(self):
        package=packages.export(self.ops,self.revision)
        current=[copy.deepcopy(self.ops[0])];before=copy.deepcopy(current)
        result=packages.preview(package,current,self.revision)
        self.assertFalse(result['ok']);self.assertEqual(result['conflicts'][0]['kind'],'draft_overlap');self.assertEqual(current,before)
        with self.assertRaises(FileExistsError):packages.preview(package,current,'stale')
        with self.assertRaises(FileExistsError):packages.export(self.ops,'stale')
        legacy=dict(value=dict(operations=self.ops),revision=self.revision)
        self.assertTrue(packages.preview(legacy)['ok']);legacy['revision']='stale';self.assertFalse(packages.preview(legacy)['ok'])
        self.assertEqual(packages.targets([dict(action='rename',table='texts',id='old',new_id='new')]),{('texts','old'),('texts','new')})

    def test_identical_base_in_another_checkout_has_same_fingerprint(self):
        package=packages.export(self.ops,self.revision)
        with tempfile.TemporaryDirectory() as temp:
            root=Path(temp);shutil.copytree(self.fixture.root/'assets',root/'assets')
            (root/'crates').symlink_to(self.fixture.real/'crates',target_is_directory=True)
            with patch.object(authoring.studio,'ROOT',root):
                self.assertEqual(packages.base_manifest(),package['base'])
                result=packages.preview(package)
                self.assertTrue(result['ok'])
                self.assertNotEqual(result['revision'],self.revision)

    def test_untrusted_package_is_data_and_shared_validation_runs(self):
        package=packages.export(self.ops,self.revision)
        bad=copy.deepcopy(package);bad['version']=2
        with self.assertRaises(ValueError):packages.preview(bad)
        bad=copy.deepcopy(package);bad['base']['../outside']='0'*64
        with self.assertRaises(ValueError):packages.preview(bad)
        bad=copy.deepcopy(package);bad['operations'][2]['value']['stmts']['Studio_Test_Script'][1][1]=['Missing_Text']
        with self.assertRaisesRegex(ValueError,'文本不存在'):packages.preview(bad)
        before=packages.base_manifest()
        bad=copy.deepcopy(package);bad['base'][next(iter(bad['base']))]='0'*64
        self.assertFalse(packages.preview(bad)['ok']);self.assertEqual(packages.base_manifest(),before)

if __name__=='__main__':unittest.main()
