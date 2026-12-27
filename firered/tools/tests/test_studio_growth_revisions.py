"""Composite growth records can follow unchanged underlying source data safely."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,unittest
import firered_studio as studio
import studio_content_tools as content
import studio_pending_revisions as revisions
import test_studio_new_game as fixture
class GrowthRevisionTests(unittest.TestCase):
 setUp=fixture.NewGameTests.setUp
 tearDown=fixture.NewGameTests.tearDown
 def descriptor(self,table,id):return dict(table=table,id=id,revision=content.read_target(table,id)['revision'])
 def test_species_stat_save_rebases_growth_without_changing_its_values(self):
  mon=content.read_target('species','RATTATA');growth=content.read_target('growth','RATTATA');mon['value']['base_hp']+=1
  result=revisions.commit(studio,[self.descriptor('growth','RATTATA')],lambda:dict(revision=studio.save_record('species','RATTATA',mon['value'],mon['revision'])));self.assertEqual(len(result['rebased']),1);g=content.read_target('growth','RATTATA');self.assertEqual(g['value'],growth['value']);self.assertEqual(g['revision'],result['rebased'][0]['revision']);self.assertNotEqual(g['revision'],growth['revision'])
 def test_saved_growth_rebases_other_mon_and_rejects_its_changed_record(self):
  row=content.read_target('growth','RATTATA');pending=[self.descriptor('growth','RATTATA'),self.descriptor('growth','PIDGEY'),self.descriptor('species','PIDGEY')];row['value']['rate']='GROWTH_SLOW';row['value']['machines']=sorted(set(row['value']['machines'])^{1})
  result=revisions.commit(studio,pending,lambda:dict(revision=studio.save_record('growth','RATTATA',row['value'],row['revision'])));self.assertEqual({(r['table'],r['id']) for r in result['rebased']},{('growth','PIDGEY'),('species','PIDGEY')});self.assertEqual(content.read_target('growth','RATTATA')['value'],row['value'])
 def test_changed_machine_bits_do_not_rebase_pending_stats_without_domain_merge(self):
  row=content.read_target('growth','RATTATA');pending=[self.descriptor('species','RATTATA')];row['value']['machines']=sorted(set(row['value']['machines'])^{1})
  result=revisions.commit(studio,pending,lambda:dict(revision=studio.save_record('growth','RATTATA',row['value'],row['revision'])));self.assertEqual(result['rebased'],[])
 def test_stale_or_unknown_growth_is_not_rebased(self):
  mon=content.read_target('species','RATTATA');mon['value']['base_hp']+=1
  result=revisions.commit(studio,[dict(table='growth',id='RATTATA',revision='stale'),dict(table='growth',id='MISSING_MON',revision='new')],lambda:dict(revision=studio.save_record('species','RATTATA',mon['value'],mon['revision'])));self.assertEqual(result['rebased'],[])
if __name__=='__main__':unittest.main()
