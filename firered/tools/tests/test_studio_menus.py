import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
class MenuTests(unittest.TestCase):
 def setUp(self):
  self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name);(self.root/'assets').mkdir();original=studio.ROOT;(self.root/'crates').symlink_to(original/'crates')
  for src in (original/'assets').iterdir():
   if src.name=='multichoice.json':shutil.copy2(src,self.root/'assets'/src.name)
   else:(self.root/'assets'/src.name).symlink_to(src)
  self.patch=patch.object(studio,'ROOT',self.root);self.patch.start();self.path=self.root/'assets/multichoice.json';self.before=self.path.read_bytes()
 def tearDown(self):self.patch.stop();self.temp.cleanup()
 def op(self,tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
 def test_native_edits_preserve_menu_identity_and_indices(self):
  for key,value in studio.table_root('menus')[3].items():studio.studio_menus.validate(value,value)
  row=studio.read_record('menus','0');value=copy.deepcopy(row['value']);value['items'][0]='ACCEPT';studio.save_record('menus','0',value,row['revision']);self.assertEqual(studio.read_record('menus','0')['value']['items'],['ACCEPT','NO'])
  with self.assertRaises(FileExistsError):studio.save_record('menus','0',value,row['revision'])
  for bad in [dict(value,items=['ONE']),dict(value,name='MULTICHOICE_OTHER'),dict(value,items=['','NO'])]:
   with self.assertRaises(ValueError):studio.studio_menus.validate(value,bad)
 def test_create_and_conflicts(self):
  proposal=content.preview(dict(operations=[self.op('menu.create','65',name='MULTICHOICE_STUDIO',items=['Talk','Shop','Leave'])]));self.assertEqual(self.path.read_bytes(),self.before);content.save_batch(proposal['drafts']);saved=json.loads(self.path.read_text());self.assertEqual(saved['count'],66);self.assertEqual({k:v for k,v in saved['lists'].items() if k!='65'},json.loads(self.before)['lists'])
  with self.assertRaises(FileExistsError):content.save_batch(proposal['drafts'])
  with self.assertRaises(FileExistsError):content.preview(dict(operations=[self.op('menu.create','66',name='MULTICHOICE_STUDIO',items=['Other'])]))
 def test_batch_failure_rolls_back_all_menu_creations(self):
  proposal=content.preview(dict(operations=[self.op('menu.create',str(i),name='MULTICHOICE_STUDIO_'+str(i),items=['One','Two']) for i in [65,66]]))
  write=studio.write_checked;calls=0
  def fail(*args):
   nonlocal calls
   calls+=1
   if calls==2:raise OSError('second menu write failed')
   return write(*args)
  with patch.object(studio,'write_checked',side_effect=fail),self.assertRaises(OSError):content.save_batch(proposal['drafts'])
  self.assertEqual(self.path.read_bytes(),self.before)
 def test_menu_script_creates_all_branches_and_requires_complete_texts(self):
  scripts=self.root/'assets/scripts';original=scripts.resolve();scripts.unlink();shutil.copytree(original,scripts)
  text='Trade_Text_Thanks';args=dict(menu='65',responses=[text]*3,cancel=text)
  create=self.op('menu.create','65',name='MULTICHOICE_SCRIPT',items=['Talk','Shop','Leave'])
  proposal=content.preview(dict(operations=[create,self.op('script.menu','Studio_Menu',**args)]));content.save_batch(proposal['drafts']);saved=studio.read_record('scripts','Studio_Menu')['value'];self.assertEqual(len(saved['stmts']),5)
  self.assertIn(['multichoice',['0','0','MULTICHOICE_SCRIPT','FALSE']],saved['stmts']['Studio_Menu']);self.assertIn(['goto',['Studio_Menu_Cancel']],saved['stmts']['Studio_Menu'])
  for changed in [dict(args,responses=[text]),dict(args,cancel='Missing_Text'),dict(args,menu='99')]:
   with self.assertRaises(ValueError):content.preview(dict(operations=[self.op('script.menu','Studio_Invalid_Menu',**changed)]))
 def test_remove_custom_preserves_native_and_other_ids(self):
  proposal=content.preview(dict(operations=[self.op('menu.create',str(i),name='MULTICHOICE_REMOVE_'+str(i),items=['One']) for i in [65,66]]));content.save_batch(proposal['drafts'])
  with self.assertRaises(ValueError):content.preview(dict(operations=[self.op('record.remove','menus:0')]))
  proposal=content.preview(dict(operations=[self.op('record.remove','menus:65')]));content.save_batch(proposal['drafts'])
  saved=json.loads(self.path.read_text());self.assertNotIn('65',saved['lists']);self.assertIn('66',saved['lists']);self.assertEqual(saved['count'],66)
  self.assertEqual({k:v for k,v in saved['lists'].items() if k!='66'},json.loads(self.before)['lists'])
 def test_menu_removal_final_script_references(self):
  scripts=self.root/'assets/scripts';original=scripts.resolve();scripts.unlink();shutil.copytree(original,scripts)
  content.save_batch(content.preview(dict(operations=[self.op('menu.create','65',name='MULTICHOICE_REMOVE',items=['One']),self.op('script.menu','Studio_Remove_Menu',menu='65',responses=['Trade_Text_Thanks'],cancel='Trade_Text_Thanks')]))['drafts'])
  with self.assertRaisesRegex(ValueError,'引用'):content.preview(dict(operations=[self.op('record.remove','menus:65')]))
  for table in ['scripts','map-scripts','trigger-scripts']:
   for cmd in ['multichoice','multichoicedefault','multichoicegrid']:
    for arg in ['65','0x41','MULTICHOICE_REMOVE']:
     override={('scripts','Studio_Remove_Menu'):{'_studio_delete':True},(table,'Studio_Reference'):{'stmts':{'Studio_Reference':[[cmd,['0','0',arg,'FALSE']]]}}}
     self.assertTrue(studio.studio_menus.references(studio,'65',override))
  proposal=content.preview(dict(operations=[self.op('record.remove','scripts:Studio_Remove_Menu'),self.op('record.remove','menus:65')]))
  content.save_batch(proposal['drafts']);self.assertEqual(json.loads(self.path.read_bytes()),json.loads(self.before))
 def test_removal_failure_rolls_back(self):
  content.save_batch(content.preview(dict(operations=[self.op('menu.create',str(i),name='MULTICHOICE_ROLLBACK_'+str(i),items=['One']) for i in [65,66]]))['drafts'])
  before=self.path.read_bytes();proposal=content.preview(dict(operations=[self.op('record.remove','menus:65'),self.op('record.remove','menus:66')]))
  write=studio.write_checked;calls=0
  def fail(*args):
   nonlocal calls
   calls+=1
   if calls==2:raise OSError('second deletion failed')
   return write(*args)
  with patch.object(studio,'write_checked',side_effect=fail),self.assertRaises(OSError):content.save_batch(proposal['drafts'])
  self.assertEqual(self.path.read_bytes(),before)
 def test_invalid_create_and_pending_duplicate(self):
  for key,name,items in [('065','MULTICHOICE_X',['A']),('256','MULTICHOICE_X',['A']),('65','BAD',['A']),('65','MULTICHOICE_X',[]),('65','MULTICHOICE_X',['A']*13)]:
   with self.assertRaises(ValueError):content.preview(dict(operations=[self.op('menu.create',key,name=name,items=items)]))
  with self.assertRaises(FileExistsError):content.preview(dict(operations=[self.op('menu.create',k,name='MULTICHOICE_DUP',items=['A']) for k in ['65','66']]))
  self.assertEqual(self.path.read_bytes(),self.before)
if __name__=='__main__':unittest.main()
