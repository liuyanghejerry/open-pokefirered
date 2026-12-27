"""Footprint authoring uses native one-bit semantics through saved pixel sprites."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,unittest
import firered_studio as studio
import studio_content_tools as content
import studio_ow
import studio_native_species_art_fixture as fixture
import test_studio_new_game as setup
from test_studio_resources import decode
from check_studio_assistant_script_catalog import hashes

def bundle():
 value=fixture.bundle();value['id']='footprint_art';value['sprites']=[dict(id='footprint',name='Footprint',width=16,height=16,frames=[[0 if i%3==0 else 1 if i%3==1 else 2 for i in range(256)]],fps=6)]
 return value
def plan():
 return dict(operations=[fixture.op('assets.replace','footprint_art',value=bundle()),fixture.op('species.bind-art','CHARMANDER',slot='footprint',asset='footprint_art',sprite='footprint')])

class FootprintArtTests(unittest.TestCase):
 setUp=setup.NewGameTests.setUp
 tearDown=setup.NewGameTests.tearDown
 def test_preview_save_uses_opacity_not_color_and_restores_native(self):
  original=studio.read_record('species','CHARMANDER');before=hashes(self.root)
  proposal=content.preview(plan());self.assertEqual(before,hashes(self.root));content.save_batch(proposal['drafts'])
  saved=studio.read_record('species','CHARMANDER');expected=copy.deepcopy(original['value']);expected['footprint_sprite']=saved['value']['footprint_sprite'];self.assertEqual(saved['value'],expected)
  card=next(c for c in saved['resources']['cards'] if c['label']=='图鉴足迹');image=decode(card)
  self.assertEqual(image.size,(16,16));self.assertTrue(card['edit_target'])
  for i,pixel in enumerate(image.getdata()):self.assertEqual(pixel,(52,65,70,255 if i%3 else 0))
  content.save_batch(content.preview(dict(operations=[fixture.op('species.bind-art','CHARMANDER',slot='footprint',asset=None)]))['drafts'])
  restored=studio.read_record('species','CHARMANDER');self.assertEqual(restored['value'],original['value'])
  self.assertEqual(next(c['image'] for c in restored['resources']['cards'] if c['label']=='图鉴足迹'),next(c['image'] for c in original['resources']['cards'] if c['label']=='图鉴足迹'))
 def test_rejects_wrong_shape_multiple_frames_and_bound_deletion(self):
  before=hashes(self.root)
  for change in ('size','frames'):
   value=bundle();sprite=value['sprites'][0]
   if change=='size':sprite.update(width=32,height=32,frames=[[1]*1024])
   else:sprite['frames']*=2
   bad=plan();bad['operations'][0]=fixture.op('assets.replace','footprint_art',value=value)
   with self.subTest(change=change),self.assertRaises(ValueError):content.preview(bad)
  self.assertEqual(before,hashes(self.root));content.save_batch(content.preview(plan())['drafts'])
  value=bundle();value['sprites']=[]
  with self.assertRaisesRegex(ValueError,'宝可梦使用'):studio.studio_assets.save(self.root,value,studio.studio_assets.read(self.root,'footprint_art')['revision'])
 def test_pending_footprint_promoted_for_species_patch(self):
  asset=content.read_target('assets','footprint_art');asset['value']=bundle()
  species=content.read_target('species','CHARMANDER');species['value']['footprint_sprite']=studio_ow.name('footprint_art','footprint')
  proposal=content.preview(dict(operations=[fixture.op('record.patch','species:CHARMANDER',path=['base_hp'],value=40)]),dict(drafts=[asset,species]))
  self.assertEqual({d['table'] for d in proposal['drafts']},{'species','assets'});content.save_batch(proposal['drafts'])
 def test_new_species_can_bind_footprint_in_same_batch(self):
  p=plan();p['operations'][1]=fixture.op('species.create','CUSTOM_FOOTPRINT',template='CHARMANDER',changes=dict(footprint_sprite=studio_ow.name('footprint_art','footprint')))
  content.save_batch(content.preview(p)['drafts']);self.assertTrue(content.read_target('species','CUSTOM_FOOTPRINT')['value']['footprint_sprite'])
 def test_legacy_empty_optional_fields_may_be_omitted_but_bound_fields_may_not(self):
  original=content.read_target('species','CHARMANDER')['value'];legacy=copy.deepcopy(original)
  legacy.pop('footprint_sprite')
  studio.validate_record_value('species',original,legacy)
  content.save_batch(content.preview(plan())['drafts']);bound=content.read_target('species','CHARMANDER')['value']
  lost=copy.deepcopy(bound);lost.pop('footprint_sprite')
  with self.assertRaises(ValueError):studio.validate_record_value('species',bound,lost)

if __name__=='__main__':unittest.main()
