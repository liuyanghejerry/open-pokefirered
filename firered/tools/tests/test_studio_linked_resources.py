"""Pending linked portraits, new species, held items and pixels match final content."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,unittest,shutil
import firered_studio as studio
import studio_content_tools as content
import studio_links as links
import studio_linked_resource_fixture as fixture
import test_studio_new_game as setup
from test_studio_resources import decode
from check_studio_assistant_script_catalog import hashes
class LinkedResourcesTests(unittest.TestCase):
 def setUp(self):
  original=studio.ROOT;setup.NewGameTests.setUp(self)
  for name in ('crates','assets/maps'):
   path=self.root/name;path.unlink();shutil.copytree(original/name,path)
 tearDown=setup.NewGameTests.tearDown
 def staged(self):return content.preview(fixture.plan())['drafts']
 def trainer(self,drafts):return next(r for r in links.context(studio,fixture.MAP,'objects',0,dict(drafts=drafts))['records'] if r['table']=='trainers')
 def test_pending_new_records_and_art_match_pixels_without_writes(self):
  staged=self.staged();before=hashes(self.root);r=self.trainer(staged);cards=r['resources']['cards'];self.assertEqual([decode(c).getpixel((1,1)) for c in cards],[(255,0,0,255),(0,255,0,255),(0,0,255,255)]);self.assertEqual(cards[0]['edit_target']['sprite'],'portrait');self.assertEqual(cards[1]['record_target']['id'],fixture.SPECIES);self.assertEqual(cards[2]['edit_target']['sprite'],'item');self.assertEqual(before,hashes(self.root))
 def test_palette_edit_and_undo_change_preview_and_pending_npc(self):
  staged=self.staged();original=copy.deepcopy(staged);b=next(d for d in staged if d['table']=='assets');b['value']['palette'][1]='#ff00ff';self.assertEqual(decode(self.trainer(staged)['resources']['cards'][0]).getpixel((1,1)),(255,0,255,255));self.assertEqual(decode(self.trainer(original)['resources']['cards'][0]).getpixel((1,1)),(255,0,0,255));r=next(r for r in links.context(studio,fixture.MAP,'objects',0,dict(drafts=original))['records'] if r['table']=='events');self.assertEqual(decode(r['resources']['cards'][0]).getpixel((1,1)),(255,255,0,255));self.assertEqual(r['resources']['cards'][0]['edit_target']['sprite'],'ow')
 def test_stale_bound_art_rejects_and_removed_art_does_not_reuse_saved_image(self):
  staged=self.staged();b=next(d for d in staged if d['table']=='assets');b['revision']='stale'
  with self.assertRaises(FileExistsError):self.trainer(staged)
  b['revision']='new';b['value']={'_studio_delete':True};self.assertEqual(self.trainer(staged)['resources']['cards'],[])
 def test_related_trade_encounter_prize_and_hidden_item_use_effective_art(self):
  from studio_draft_links import DraftLinks
  view=DraftLinks(studio,dict(drafts=self.staged()))
  cases=[('trades',dict(requested_species=fixture.SPECIES,species=fixture.SPECIES),[(0,255,0,255)]*2),('encounters',dict(mons=[dict(species=fixture.SPECIES)]),[(0,255,0,255)]),('prizes',dict(mons={fixture.SPECIES:1},items={fixture.ITEM:1}),[(0,255,0,255),(0,0,255,255)]),('events',dict(bg_events=[dict(type='hidden_item',item=fixture.ITEM,x=1,y=2)]),[(0,0,255,255)])]
  for table,value,expected in cases:
   with self.subTest(table=table):self.assertEqual([decode(c).getpixel((1,1)) for c in view.resources(table,'fixture',value)['cards']],expected)
 def test_stale_species_and_item_references_reject(self):
  for table in ('species','items'):
   staged=self.staged();next(d for d in staged if d['table']==table)['revision']='stale'
   with self.subTest(table=table),self.assertRaises(FileExistsError):self.trainer(staged)
 def test_saved_and_pending_resource_images_are_identical(self):
  staged=self.staged();before=[c['image'] for c in self.trainer(staged)['resources']['cards']];content.save_batch(staged);r=next(r for r in links.context(studio,fixture.MAP,'objects',0)['records'] if r['table']=='trainers');self.assertEqual(before,[c['image'] for c in r['resources']['cards']])
if __name__=='__main__':unittest.main()
