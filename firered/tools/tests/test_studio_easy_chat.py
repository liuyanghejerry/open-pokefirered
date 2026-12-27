import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content

def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
class ChatTests(unittest.TestCase):
 def setUp(self):
  original=studio.ROOT;self.temp=tempfile.TemporaryDirectory();root=Path(self.temp.name);(root/'assets').mkdir();(root/'crates').symlink_to(original/'crates')
  for p in (original/'assets').iterdir():
   if p.name=='editor':shutil.copytree(p,root/'assets'/p.name)
   else:(root/'assets'/p.name).symlink_to(p)
  self.patch=patch.object(studio,'ROOT',root);self.patch.start();self.root=root
 def tearDown(self):self.patch.stop();self.temp.cleanup()
 def test_native_records_and_new_group_preview_save(self):
  self.assertEqual(len(studio.records('easy-chat')),22);r=studio.read_record('easy-chat','GREETINGS');self.assertEqual(r['value']['words'][0],'THANKS');self.assertEqual(r['value']['availability'],'always')
  v=dict(name='OUR WORDS',words=['HELLO THERE','NICE DAY'],availability='always',hidden_words=[]);p=content.preview(dict(operations=[op('chat.group','CUSTOM_CHAT',**v)]));self.assertIsNone(studio.read_record('easy-chat','CUSTOM_CHAT')['value']);content.save_batch(p['drafts']);self.assertEqual(studio.read_record('easy-chat','CUSTOM_CHAT')['value'],dict(id='CUSTOM_CHAT',**v))
 def test_edit_append_hide_and_historical_aliases(self):
  original=(self.root/'assets/easy_chat/words.json').read_bytes();r=studio.read_record('easy-chat','GREETINGS');r['value']['words'][0]='HELLO THERE';r['value']['words'].append('NICE DAY');r['value']['hidden_words']=[1];studio.save_record('easy-chat','GREETINGS',r['value'],r['revision']);r=studio.read_record('easy-chat','GREETINGS');r['value']['words'][0]='STUDIO HI';studio.save_record('easy-chat','GREETINGS',r['value'],r['revision']);a=studio.studio_easy_chat.library(self.root)['aliases']['GREETINGS'];self.assertEqual(a['THANKS'],0);self.assertEqual(a['HELLO THERE'],0);self.assertEqual(original,(self.root/'assets/easy_chat/words.json').read_bytes())
 def test_invalid_text_order_and_hidden_indices_do_not_write(self):
  r=studio.read_record('easy-chat','GREETINGS');before=studio.studio_easy_chat.path(self.root).read_bytes();cases=[]
  for v in ['bad\nline','新短语','×'*12,' X','']:
   x=copy.deepcopy(r['value']);x['words'][0]=v;cases.append(x)
  x=copy.deepcopy(r['value']);x['words']=x['words'][1:];cases.append(x)
  x=copy.deepcopy(r['value']);x['words'][0],x['words'][1]=x['words'][1],x['words'][0];cases.append(x)
  for hidden in [[True],[-1],[512],[1,1]]:
   x=copy.deepcopy(r['value']);x['hidden_words']=hidden;cases.append(x)
  for x in cases:
   with self.subTest(value=x),self.assertRaises(ValueError):studio.save_record('easy-chat','GREETINGS',x,r['revision'])
  self.assertEqual(before,studio.studio_easy_chat.path(self.root).read_bytes())
 def test_prior_alias_cannot_be_reused_at_another_slot(self):
  r=studio.read_record('easy-chat','GREETINGS');r['value']['words'][0]='STUDIO HI';studio.save_record('easy-chat','GREETINGS',r['value'],r['revision']);r=studio.read_record('easy-chat','GREETINGS');r['value']['words'][1]='THANKS'
  with self.assertRaisesRegex(ValueError,'旧短语身份'):studio.save_record('easy-chat','GREETINGS',r['value'],r['revision'])
 def test_batch_failure_rolls_back_all_groups(self):
  a=studio.read_record('easy-chat','GREETINGS')['value'];a['name']='HI';b=dict(name='OUR WORDS',words=['GOOD DAY'],availability='league',hidden_words=[]);p=content.preview(dict(operations=[op('chat.group','GREETINGS',**a),op('chat.group','CUSTOM_CHAT',**b)]));before=studio.studio_easy_chat.path(self.root).read_bytes();write=studio.write_checked;calls=[]
  def fail(path,*args):
   calls.append(path)
   if len(calls)==2:raise OSError('write failed')
   return write(path,*args)
  with patch.object(studio,'write_checked',side_effect=fail),self.assertRaises(OSError):content.save_batch(p['drafts'])
  self.assertEqual(before,studio.studio_easy_chat.path(self.root).read_bytes())
 def test_cross_group_collision_and_historical_alias_reuse_reject(self):
  base=dict(name='OUR WORDS',words=['UNIQUE WORD'],availability='always',hidden_words=[])
  with self.assertRaisesRegex(ValueError,'其他词组重复'):content.preview(dict(operations=[op('chat.group','CUSTOM_ONE',**base),op('chat.group','CUSTOM_TWO',**base)]))
  r=studio.read_record('easy-chat','GREETINGS');r['value']['words'][0]='STUDIO HI';studio.save_record('easy-chat','GREETINGS',r['value'],r['revision']);base['words']=['THANKS']
  with self.assertRaisesRegex(ValueError,'旧短语身份'):content.preview(dict(operations=[op('chat.group','CUSTOM_ONE',**base)]))
 def test_record_patch_can_edit_and_append(self):
  r=studio.read_record('easy-chat','GREETINGS');words=r['value']['words']+['NICE DAY'];p=content.preview(dict(operations=[op('record.patch','easy-chat:GREETINGS',path=['words'],value=words)]));content.save_batch(p['drafts']);self.assertEqual(studio.read_record('easy-chat','GREETINGS')['value']['words'][-1],'NICE DAY')
 def test_new_custom_group_does_not_renumber_saved_group_ids(self):
  def create(name,word):
   plan=content.preview(dict(operations=[op('chat.group',name,name=name.replace('_',' '),words=[word],availability='always',hidden_words=[])]));content.save_batch(plan['drafts'])
  create('ZZ_OLD','OLD WORD');old=studio.studio_easy_chat.library(self.root)['group_ids']['ZZ_OLD']
  create('AA_NEW','NEW WORD');ids=studio.studio_easy_chat.library(self.root)['group_ids']
  self.assertEqual(old,22);self.assertEqual(ids['ZZ_OLD'],22);self.assertEqual(ids['AA_NEW'],23)
if __name__=='__main__':unittest.main()
