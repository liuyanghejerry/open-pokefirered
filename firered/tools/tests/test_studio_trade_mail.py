import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,unittest
from unittest.mock import patch
from test_studio_trades import TradeTests
import firered_studio as studio
import studio_content_tools as content
class MailTests(TradeTests):
 def setUp(self):
  super().setUp();self.mail=self.root/'assets/ingame_trade_mail.json';raw=self.mail.read_bytes();self.mail.unlink();self.mail.write_bytes(raw)
 def op(self,tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
 def create(self,id):return self.op('mail.create',str(id),words=['HELLO']+['']*8)
 def plan(self):return dict(operations=[self.create(1),self.op('record.patch','trades:8',path=['held_item'],value='FAB_MAIL'),self.op('record.patch','trades:8',path=['mail_num'],value=1)])
 def test_create_bind_migrate_remove(self):
  content.save_batch(content.preview(self.plan())['drafts'])
  self.assertEqual(studio.read_record('trades','8')['value']['mail_num'],1)
  with self.assertRaisesRegex(ValueError,'引用'):content.preview(dict(operations=[self.op('record.remove','trade-mail:1')]))
  with self.assertRaises(ValueError):content.preview(dict(operations=[self.op('record.remove','trade-mail:0')]))
  plan=dict(operations=[self.create(2),self.op('record.patch','trades:8',path=['mail_num'],value=2),self.op('record.remove','trade-mail:1')])
  proposal=content.preview(plan);content.save_batch(proposal['drafts'])
  self.assertEqual(set(json.loads(self.mail.read_text())),{'0','2'});self.assertEqual(studio.read_record('trades','8')['value']['mail_num'],2)
 def test_create_conflict_and_rollback(self):
  original=self.mail.read_bytes();trade=self.path.read_bytes();proposal=content.preview(self.plan());write=studio.write_checked;calls=0
  def fail(*args):
   nonlocal calls
   calls+=1
   if calls==2:raise OSError('trade save failed')
   return write(*args)
  with patch.object(studio,'write_checked',side_effect=fail),self.assertRaises(OSError):content.save_batch(proposal['drafts'])
  self.assertEqual(self.mail.read_bytes(),original);self.assertEqual(self.path.read_bytes(),trade)
  content.save_batch(proposal['drafts'])
  with self.assertRaises(FileExistsError):content.preview(dict(operations=[self.create(1)]))
  for key in ['01','255','-1']:
   with self.assertRaises(ValueError):content.preview(dict(operations=[self.op('mail.create',key,words=['']*9)]))
# Reuse fixture setup, not its trade-specific tests (op signature differs).
for name in dir(TradeTests):
 if name.startswith('test_') and name not in MailTests.__dict__:setattr(MailTests,name,None)
if __name__=='__main__':unittest.main()
