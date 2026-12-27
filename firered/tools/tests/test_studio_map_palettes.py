import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,unittest
import firered_studio as studio,studio_content_tools as content,studio_map_palettes as palettes,studio_assets,studio_map_composition as comp
import test_studio_cave_mounts as base
import studio_custom_tile_animation_fixture as fixture
from check_studio_assistant_script_catalog import hashes
MAP='Custom_Map_Palettes';CAVE=base.MAP
class MapPaletteTests(unittest.TestCase):
 op=base.CaveMountTests.op
 def setUp(self):
  base.CaveMountTests.setUp(self);p=self.root/'crates';original=p.resolve();p.unlink();shutil.copytree(original,p)
 tearDown=base.CaveMountTests.tearDown
 def test_normal_and_cave_preview_save_restore_and_material_signatures(self):
  content.save_batch(content.preview(dict(operations=[self.op('map.create',MAP,template='PalletTown',width=20,height=18,fill=0x3001)]))['drafts']);before=hashes(self.root);native=studio.map_info(MAP)['palettes'].read_bytes();signature=studio.studio_layouts.signature(studio.map_info(MAP));old={name:content.read_target('maps',name)['value']for name in [MAP,CAVE]};ops=[self.op('map.palette',name,bank=8 if name==CAVE else 0,colors={str(i):'#dd4488'for i in range(1,16)})for name in [MAP,CAVE]];p=content.preview(dict(operations=ops))
  for d in p['drafts']:
   self.assertNotEqual(d['image'],d['before_image'],'Expected visible palette change on '+d['id']);self.assertEqual(d['value']['blocks'],old[d['id']]['blocks'])
   if d['id']==CAVE:self.assertEqual(d['value']['source_document']['terrain'],old[CAVE]['source_document']['terrain'])
  self.assertEqual(before,hashes(self.root));content.save_batch(p['drafts']);self.assertEqual(studio.map_info(MAP)['palettes'].read_bytes(),native);self.assertEqual(studio.studio_layouts.signature(studio.map_info(MAP)),signature);self.assertIn(0,[p['bank']for p in studio.studio_layouts.entry(self.root,MAP)['graphics']['palettes']])
  for name in [MAP,CAVE]:
   v=content.read_target('maps',name)['value'];self.assertEqual(palettes.overrides(v),{str(8 if name==CAVE else 0):{str(i):'#dd4488'for i in range(1,16)}})
  restore=content.preview(dict(operations=[self.op('map.palette',name,restore=True)for name in [MAP,CAVE]]));content.save_batch(restore['drafts'])
  for name in [MAP,CAVE]:self.assertEqual(palettes.overrides(content.read_target('maps',name)['value']),{})
 def test_invalid_colors_and_reserved_bank_do_not_mutate_original(self):
  for args in [dict(bank=True,colors={'1':'#123456'}),dict(bank=13,colors={'1':'#123456'}),dict(bank=0,colors={'0':'#123456'}),dict(bank=0,colors={'01':'#123456'}),dict(bank=0,colors={'1':'#bad'}),dict(bank=0,colors={'1':'#123456'},extra=1)]:
   with self.assertRaises(ValueError):palettes.patch({},args)
  info=studio.map_info('PalletTown');mounted=studio_assets.compile_mounts(info,[],[fixture.bundle()]);banks={p['bank']for p in mounted['graphics']['palettes']}
  if not banks:self.skipTest('This material has no allocated palette bank')
  bank=min(banks);over={'palette_overrides':{str(bank):{'1':'#123456'}}};patched=palettes.info(info,over);compiled=studio_assets.compile_mounts(patched,[],[fixture.bundle()]);gfx=palettes.graphics(patched,compiled['graphics']);self.assertEqual(len({p['bank']for p in gfx['palettes']}),len(gfx['palettes']));self.assertEqual(next(p for p in gfx['palettes']if p['bank']==bank)['colors'][1][:3],[18,52,86]);self.assertNotEqual(info['palettes'].read_bytes(),palettes.raw(patched))
 def test_copy_selection_uses_effective_pending_map_colors(self):
  p=content.preview(dict(operations=[self.op('map.palette','PalletTown',bank=0,colors={'13':'#ab5267'}),self.op('assets.copy-pattern','palette_copy',map='PalletTown',width=1,height=1,blocks=[0x3001])]))
  asset=next(d['value']for d in p['drafts']if d['table']=='assets');self.assertEqual(asset['palette'][13],'#ab5267');self.assertEqual(asset['tiles'][0]['palette_index'],0)
 def test_new_map_palette_saves_in_same_group(self):
  name='Custom_New_Palette';p=content.preview(dict(operations=[self.op('map.create',name,template='PalletTown',width=20,height=18,fill=0x3001),self.op('map.palette',name,bank=0,colors={'13':'#aa5577'})]));v=next(d['value']for d in p['drafts']if d['table']=='maps');self.assertEqual(v['palette_overrides']['0']['13'],'#aa5577');content.save_batch(p['drafts']);self.assertEqual(content.read_target('maps',name)['value']['palette_overrides'],v['palette_overrides']);self.assertEqual(studio.studio_layouts.entry(self.root,name)['graphics']['palettes'][0]['colors'][13][:3],[170,85,119])
if __name__=='__main__':unittest.main()
