import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content

class CreditsTests(unittest.TestCase):
 def setUp(self):
  self.original=studio.ROOT;self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name);(self.root/'assets').mkdir();(self.root/'crates').symlink_to(self.original/'crates')
  for src in (self.original/'assets').iterdir():
   dst=self.root/'assets'/src.name
   if src.name=='credits_timeline.json':dst.write_text(json.dumps(dict(enabled=False,commands=[])))
   elif src.name=='credits.json':shutil.copy2(src,dst)
   elif src.name=='text':shutil.copytree(src,dst)
   else:dst.symlink_to(src)
  self.patch=patch.object(studio,'ROOT',self.root);self.patch.start();self.path=self.root/'assets/credits.json';self.before=self.path.read_bytes()
 def tearDown(self):self.patch.stop();self.temp.cleanup()
 def op(self,tool='credits.replace',target='overview',**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
 def test_native_pages_and_identity(self):
  record=studio.read_record('credits','overview');studio.validate_record_value('credits',record['value'],record['value']);self.assertEqual(len(record['value']['pages']),42);self.assertEqual(studio.records('credits')[0]['id'],'overview')
  with self.assertRaises(ValueError):studio.read_record('credits','0')
 def test_add_remove_reorder_patch_and_optimistic_version(self):
  pages=copy.deepcopy(studio.read_record('credits','overview')['value']['pages']);pages.pop(0);pages.reverse();pages.insert(1,dict(id='new_artist',title='Art Director',names='\nALICE'))
  proposal=content.preview(dict(operations=[self.op(pages=pages),self.op('record.patch','credits:overview',path=['pages',1,'names'],value='\nBOB')]))
  self.assertEqual(self.path.read_bytes(),self.before);content.save_batch(proposal['drafts']);pages[1]['names']='\nBOB';self.assertEqual(json.loads(self.path.read_text()),pages)
  with self.assertRaises(FileExistsError):content.save_batch(proposal['drafts'])
 def test_unsaved_context_preserved_and_conflicts(self):
  record=content.read_target('credits','overview');record['value']['pages'][0]['names']='\n\n\nALICE';record['value']['pages'].append(dict(title='Thanks',names='\nBOB'))
  proposal=content.preview(dict(operations=[self.op('record.patch','credits:overview',path=['pages',0,'title'],value='\n\nEditor')]),dict(drafts=[record]))
  self.assertEqual(proposal['drafts'][0]['value']['pages'][-1]['names'],'\nBOB');self.assertEqual(proposal['drafts'][0]['value']['pages'][0]['names'],'\n\n\nALICE')
  self.path.write_text('[]')
  with self.assertRaises(FileExistsError):content.preview(dict(operations=[self.op(pages=[])]),dict(drafts=[record]))
 def test_empty_roll_and_reject_bad_layouts(self):
  content.save_batch(content.preview(dict(operations=[self.op(pages=[])]))['drafts']);self.assertEqual(json.loads(self.path.read_text()),[])
  for pages in [None,[{}],[dict(title=3,names='')],[dict(title='A\n'*7,names='')],[dict(title='A',names='B')],[dict(title='W'*80,names='')],[dict(title='中文',names='')],[dict(title='{PAUSE 10}',names='')],[dict(title='',names='')]*257]:
   with self.subTest(pages=str(pages)[:60]),self.assertRaises(ValueError):content.preview(dict(operations=[self.op(pages=pages)]))
 def test_stable_ids_survive_rename_reorder_and_repeated_reads(self):
  old=studio.read_record('credits','overview');pages=copy.deepcopy(old['value']['pages']);self.assertEqual([p['id'] for p in pages],[f'native_{i:03}' for i in range(42)]);self.assertEqual(self.path.read_bytes(),self.before)
  first=pages[0]['id'];pages.reverse();pages[-1]['names']='\nALICE';pages.insert(0,dict(id='staff_new',title='Thanks',names='\nBOB'))
  content.save_batch(content.preview(dict(operations=[self.op(pages=pages)]))['drafts']);saved=studio.read_record('credits','overview')['value']['pages'];self.assertEqual(saved[-1]['id'],first);self.assertEqual(next(p for p in saved if p['id']==first)['names'],'\nALICE');self.assertEqual(saved[0]['id'],'staff_new');self.assertEqual(saved,studio.read_record('credits','overview')['value']['pages'])
 def test_legacy_import_and_deterministic_new_ids(self):
  previous=studio.read_record('credits','overview')['value'];legacy=copy.deepcopy(previous)
  for page in legacy['pages']:page.pop('id')
  legacy['pages'].reverse();new=dict(title='New Artist',names='\nALICE');legacy['pages'].append(new)
  a=content.preview(dict(operations=[self.op(**legacy)]))['drafts'][0]['value'];b=content.preview(dict(operations=[self.op(**legacy)]))['drafts'][0]['value'];self.assertEqual(a,b);self.assertEqual([p['id'] for p in a['pages'][:-1]],[p['id'] for p in reversed(previous['pages'])]);self.assertTrue(a['pages'][-1]['id'].startswith('staff_'));self.assertEqual(len({p['id'] for p in a['pages']}),43)
 def test_duplicate_bad_ids_and_identity_patch_rejected(self):
  original=studio.read_record('credits','overview')['value'];value=copy.deepcopy(original);value['pages'].append(copy.deepcopy(value['pages'][0]))
  with self.assertRaisesRegex(ValueError,'标识'):content.preview(dict(operations=[self.op(**value)]))
  for id in ['',3,'has space','1wrong','x'*65]:
   value=copy.deepcopy(original);value['pages'][0]['id']=id
   with self.assertRaises(ValueError):content.preview(dict(operations=[self.op(**value)]))
  for path,value in [(['pages',0,'id'],'other'),(['pages',-1,'names'],'ALICE'),(['pages',0],dict(id='new',title='Thanks',names='')),([],original)]:
   with self.assertRaises(ValueError):content.preview(dict(operations=[self.op('record.patch','credits:overview',path=path,value=value)]))

 def test_atomic_rollback_after_credit_write(self):
  text='PalletTown_Text_Girl';texts=studio.table_root('texts')[3];text=next(iter(texts));path=self.root/'assets/text/lines.json';original=path.read_bytes()
  proposal=content.preview(dict(operations=[self.op(pages=[dict(title='Director',names='\nALICE')]),self.op('record.patch','texts:'+text,path=[],value='HELLO$')]))
  write=studio.write_checked
  calls=[]
  def fail_second(*args):
   calls.append(args[0]);
   result=write(*args)
   if len(calls)==2:raise OSError('injected failure after write')
   return result
  with patch.object(studio,'write_checked',side_effect=fail_second),self.assertRaises(OSError):content.save_batch(proposal['drafts'])
  self.assertEqual(len(calls),2);self.assertEqual(self.path.read_bytes(),self.before);self.assertEqual(path.read_bytes(),original)

if __name__=='__main__':unittest.main()
