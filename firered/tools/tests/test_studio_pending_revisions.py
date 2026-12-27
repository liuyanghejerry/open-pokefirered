"""Source-proven sibling revision changes, with conflicting rows left untouched."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,unittest,json
import firered_studio as studio
import studio_pending_revisions as revisions
import studio_content_tools as content
import test_studio_new_game as fixture
class PendingRevisionTests(unittest.TestCase):
 setUp=fixture.NewGameTests.setUp
 tearDown=fixture.NewGameTests.tearDown
 def item(self,name):return content.read_target('items',name)
 def test_unchanged_sibling_and_numeric_alias_can_be_saved_after_rebase(self):
  a=self.item('POTION');b=self.item('ANTIDOTE');index=str(next(i for i,r in enumerate(studio.table_root('items')[3]) if r['name']=='ANTIDOTE'));a['value']['price']+=1;b['value']['price']+=2
  pending=[dict(table='items',id='ANTIDOTE',revision=b['revision']),dict(table='items',id=index,revision=b['revision'])]
  r=revisions.commit(studio,pending,lambda:dict(revision=studio.save_record('items','POTION',a['value'],a['revision'])));self.assertEqual({d['id'] for d in r['rebased']},{'ANTIDOTE',index});new=r['rebased'][0]['revision'];self.assertNotEqual(new,b['revision']);studio.save_record('items','ANTIDOTE',b['value'],new);self.assertEqual(self.item('ANTIDOTE')['value']['price'],b['value']['price'])
 def test_changed_and_preexisting_stale_records_do_not_rebase(self):
  a=self.item('POTION');b=self.item('ANTIDOTE');a['value']['price']+=1
  r=revisions.commit(studio,[dict(table='items',id='POTION',revision=a['revision']),dict(table='items',id='ANTIDOTE',revision='stale')],lambda:dict(revision=studio.save_record('items','POTION',a['value'],a['revision'])));self.assertEqual(r['rebased'],[])
 def test_cross_table_shared_source_rebases_only_unchanged_row(self):
  move=content.read_target('moves','TACKLE');mon=content.read_target('species','RATTATA');move['value']['power']+=1
  r=revisions.commit(studio,[dict(table='species',id='RATTATA',revision=mon['revision'])],lambda:dict(revision=studio.save_record('moves','TACKLE',move['value'],move['revision'])));self.assertEqual(len(r['rebased']),1);self.assertEqual(r['rebased'][0]['revision'],content.read_target('species','RATTATA')['revision'])
 def test_changed_derived_item_icon_blocks_sibling_rebase(self):
  a=self.item('POTION');b=self.item('ANTIDOTE');a['value']['price']+=1
  def write():
   revision=studio.save_record('items','POTION',a['value'],a['revision']);path=self.root/'assets/item_icons.json';icons=json.loads(path.read_text());icons['items']['ANTIDOTE']='question_mark';path.write_text(json.dumps(icons));return dict(revision=revision)
  result=revisions.commit(studio,[dict(table='items',id='ANTIDOTE',revision=b['revision'])],write);self.assertEqual(result['rebased'],[])
 def test_invalid_metadata_and_failed_writer_do_not_create_receipt(self):
  called=[]
  with self.assertRaises(ValueError):revisions.commit(studio,[dict(table='items',id='POTION')],lambda:called.append(True))
  self.assertEqual(called,[])
  with self.assertRaisesRegex(OSError,'failed'):revisions.commit(studio,[],lambda:(_ for _ in ()).throw(OSError('failed')))
if __name__=='__main__':unittest.main()
