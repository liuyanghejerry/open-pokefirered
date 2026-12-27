"""Native species art bindings retain identity and support pending pixels/restoration."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,unittest
import firered_studio as studio
import studio_content_tools as content
import studio_ow
import studio_native_species_art_fixture as fixture
import test_studio_new_game as setup
from check_studio_assistant_script_catalog import hashes
class NativeSpeciesArtTests(unittest.TestCase):
 setUp=setup.NewGameTests.setUp
 tearDown=setup.NewGameTests.tearDown
 def test_native_binding_preview_save_and_protection(self):
  old=content.read_target('species','RATTATA')['value'];before=hashes(self.root);proposal=content.preview(fixture.plan());self.assertEqual(before,hashes(self.root));content.save_batch(proposal['drafts']);new=content.read_target('species','RATTATA')['value'];expected=copy.deepcopy(old)
  for slot,field in [('front','front_sprite'),('back','back_sprite'),('icon','icon_sprite')]:expected[field]=studio_ow.name(fixture.BUNDLE,slot)
  self.assertEqual(new,expected);r=studio.read_record('species','RATTATA');self.assertTrue(all(c.get('edit_target') for c in r['resources']['cards'] if c['label'] in ('正面','背面','菜单图标')))
  broken=fixture.bundle();broken['sprites']=[]
  with self.assertRaisesRegex(ValueError,'宝可梦使用'):studio.studio_assets.save(self.root,broken,studio.studio_assets.read(self.root,fixture.BUNDLE)['revision'])
 def test_pending_asset_promoted_and_stat_edit_preserved(self):
  asset=content.read_target('assets',fixture.BUNDLE);asset['value']=fixture.bundle();mon=content.read_target('species','RATTATA');mon['value']['base_hp']+=2;proposal=content.preview(dict(operations=[fixture.op('species.bind-art','RATTATA',slot='front',asset=fixture.BUNDLE,sprite='front')]),dict(drafts=[asset,mon]));self.assertEqual({d['table'] for d in proposal['drafts']},{'assets','species'});self.assertEqual(next(d for d in proposal['drafts'] if d['table']=='assets')['before'],asset['value']);self.assertEqual(next(d for d in proposal['drafts'] if d['table']=='species')['value']['base_hp'],mon['value']['base_hp']);content.save_batch(proposal['drafts'])
 def test_invalid_slot_shape_missing_and_stale_assets_do_not_write(self):
  before=hashes(self.root)
  for args in [dict(slot='bad',asset=None),dict(slot='front'),dict(slot='front',asset=fixture.BUNDLE,sprite='icon'),dict(slot='front',asset=fixture.BUNDLE,sprite='missing')]:
   plan=dict(operations=[fixture.op('assets.replace',fixture.BUNDLE,value=fixture.bundle()),fixture.op('species.bind-art','RATTATA',**args)])
   with self.subTest(args=args),self.assertRaises(ValueError):content.preview(plan)
  self.assertEqual(before,hashes(self.root));asset=dict(table='assets',id=fixture.BUNDLE,value=fixture.bundle(),revision='stale')
  with self.assertRaises(FileExistsError):content.preview(dict(operations=[fixture.op('species.bind-art','RATTATA',slot='front',asset=fixture.BUNDLE,sprite='front')]),dict(drafts=[asset]))
 def test_restoration_matches_native_back_and_keeps_other_slots(self):
  original=next(c['image'] for c in studio.read_record('species','RATTATA')['resources']['cards'] if c['label']=='背面');content.save_batch(content.preview(fixture.plan())['drafts']);content.save_batch(content.preview(dict(operations=[fixture.op('species.bind-art','RATTATA',slot='back',asset=None)]))['drafts']);r=studio.read_record('species','RATTATA');self.assertEqual(r['value']['back_sprite'],'');self.assertEqual(next(c['image'] for c in r['resources']['cards'] if c['label']=='背面'),original);self.assertTrue(r['value']['front_sprite'])
 def test_later_sprite_removal_rejects_the_final_native_binding(self):
  plan=fixture.plan();plan['operations'].append(fixture.op('assets.remove-item',fixture.BUNDLE,kind='sprites',id='front'))
  before=hashes(self.root)
  with self.assertRaises(ValueError):content.preview(plan)
  self.assertEqual(before,hashes(self.root))
 def test_native_unown_previews_match_a_form_sources(self):
  from test_studio_resources import decode
  cards={c['label']:c for c in studio.read_record('species','UNOWN')['resources']['cards']}
  for label,file,size in [('正面','unown_fronts.bin',64),('背面','unown_backs.bin',64),('菜单图标','unown_icons.bin',32)]:self.assertEqual(decode(cards[label]).tobytes(),(self.root/'assets'/file).read_bytes()[:size*size*4])
 def test_new_species_with_pending_art_keeps_existing_creation_contract(self):
  proposal=content.preview(dict(operations=[fixture.op('assets.replace',fixture.BUNDLE,value=fixture.bundle()),fixture.op('species.create','CUSTOM_NATIVE_ART_TEST',template='RATTATA',changes=dict(front_sprite=studio_ow.name(fixture.BUNDLE,'front')))]));content.save_batch(proposal['drafts']);self.assertEqual(content.read_target('species','CUSTOM_NATIVE_ART_TEST')['value']['front_sprite'],studio_ow.name(fixture.BUNDLE,'front'))
if __name__=='__main__':unittest.main()
