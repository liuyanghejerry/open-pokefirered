import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,tempfile,unittest,json
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio,studio_content_tools as content,studio_ui_tiles as art,studio_assets as assets
class UiTileTests(unittest.TestCase):
 def test_native_indices_and_palettes_are_lossless(self):
  for slot,(directory,count,banks) in art.SLOTS.items():
   b=art.create(studio,'test_ui',{'slot':slot})
   self.assertEqual(bytes(p for t in b['tiles'] for p in t['pixels']),art.native_bank(studio,slot)[0])
   palettes=[b['palette'],*b['extra_palettes']]
   self.assertEqual(b''.join(bytes.fromhex(c[1:])+b'\xff' for p in palettes for c in p),art.native_bank(studio,slot)[1])
 def test_trade_layout_screen_blocks_and_full_width_edit(self):
  b=art.create(studio,'trade_test',{'slot':'hatch_trade'});entries=b['source_resource']['ui_layouts']['shadow'];raw=(studio.ROOT/'assets/hatch/trade_map.bin').read_bytes()
  for y in range(32):
   for x in range(64):
    k=((x//32)*1024+y*32+x%32)*2;self.assertEqual(entries[y*64+x],int.from_bytes(raw[k:k+2],'little'))
  args=dict(slot='hatch_trade',layout='shadow',x=63,y=31,width=1,height=1,entries=[159|0xC00|(3<<12)])
  self.assertEqual(art.paint(studio,b,args)['ui_tilemaps']['hatch_trade']['shadow'][-1],args['entries'][0])
  with self.assertRaises(ValueError):art.paint(studio,b,{**args,'x':64})
 def test_ferry_palette_bank_translation_and_far_corner(self):
  b=art.create(studio,'sea_test',{'slot':'ferry_water'})
  for name in ['wb_tilemap','eb_tilemap']:
   raw=(studio.ROOT/'assets/seagallop'/(name+'.bin')).read_bytes();entries=b['source_resource']['ui_layouts'][name]
   self.assertEqual(entries,[int.from_bytes(raw[i:i+2],'little')&4095 for i in range(0,len(raw),2)])
   args=dict(slot='ferry_water',layout=name,x=31,y=31,width=1,height=1,entries=[47|3072])
   self.assertEqual(art.paint(studio,b,args)['ui_tilemaps']['ferry_water'][name][-1],3119)
 def test_field_banner_copy_layout_bounds_and_transparency(self):
  for slot,(name,count) in art.FIELD_STREAKS.items():
   bank=art.create(studio,'banner_test',dict(slot=slot));self.assertEqual(len(bank['tiles']),count)
   raw=(studio.ROOT/'assets/field_effects'/(name+'_map.bin')).read_bytes()
   entries=bank['source_resource']['ui_layouts']['banner'];self.assertEqual(len(entries),320)
   self.assertEqual(entries,[int.from_bytes(raw[i:i+2],'little') for i in range(0,len(raw),2)])
   paint=dict(slot=slot,layout='banner',x=31,y=9,width=1,height=1,entries=[3|3072])
   changed=art.paint(studio,bank,paint);self.assertEqual(changed['ui_tilemaps'][slot]['banner'][319],3075)
   for patch_value in [dict(x=32),dict(y=10),dict(entries=[count]),dict(entries=[4096]),dict(entries=[True])]:
    with self.subTest(slot=slot,bad=patch_value),self.assertRaises(ValueError):art.paint(studio,bank,{**paint,**patch_value})
   restored=art.paint(studio,changed,dict(slot=slot,layout='banner',restore=True));self.assertNotIn('banner',restored['ui_tilemaps'][slot])
   with self.assertRaises(ValueError):content.preview(dict(operations=[dict(tool='assets.copy-ui-tiles',target='banner_zero',args_json=json.dumps(dict(slot=slot))),dict(tool='assets.recolor',target='banner_zero',args_json=json.dumps(dict(colors={'0':'#2468ac'})))]))
 def test_card_packed_source_and_thirty_column_layout(self):
  for slot in art.CARD_SLOTS:
   b=art.create(studio,'card_test',{'slot':slot})
   pixels=bytes(p for t in b['tiles'] for p in t['pixels'])
   packed=bytes((pixels[i]<<4)|pixels[i+1] for i in range(0,len(pixels),2))
   root=studio.ROOT/'assets/trainer_card'
   self.assertEqual(packed,(root/'tiles.bin').read_bytes()+(root/'badges.bin').read_bytes())
   args=dict(slot=slot,layout='front',x=29,y=19,width=1,height=1,entries=[223|(5<<12)])
   painted=art.paint(studio,b,args)
   self.assertEqual(painted['ui_tilemaps'][slot]['front'][-1],223|(5<<12))
   with self.assertRaises(ValueError):art.paint(studio,b,{**args,'x':30})
 def test_tool_binding_delete_guards_and_restore(self):
  def op(tool,**args):return dict(tool=tool,target='test_ui',args_json=json.dumps(args))
  for slot,(_,count,_) in art.SLOTS.items():
   ops=[op('assets.copy-ui-tiles',slot=slot),op('assets.bind-ui-tiles',slot=slot,tiles=[f'tile_{i}' for i in range(count)])]
   b=content.preview({'operations':ops})['drafts'][0]['value'];self.assertIn(slot,b['ui_tile_banks'])
   with self.assertRaises(ValueError):content.preview({'operations':ops+[op('assets.remove-item',kind='tiles',id='tile_0')]})
   bad=copy.deepcopy(b)
   if bad['extra_palettes']:bad['extra_palettes'].pop()
   else:bad['extra_palettes'].append(list(bad['palette']))
   with self.assertRaises(ValueError):assets.validate(bad)
   result=content.preview({'operations':ops+[op('assets.bind-ui-tiles',slot=slot,tiles=None),op('assets.remove-item',kind='tiles',id='tile_0')]})
   self.assertEqual(len(result['drafts'][0]['value']['tiles']),count-1)
 def test_party_zero_color_is_editable_but_summary_stays_transparent(self):
  def plan(slot):
   return {'operations':[dict(tool='assets.copy-ui-tiles',target='test_zero',args_json=json.dumps({'slot':slot})),dict(tool='assets.recolor',target='test_zero',args_json=json.dumps({'colors':{'0':'#2468ac'}}))]}
  b=content.preview(plan('party'))['drafts'][0]['value']
  self.assertEqual(b['palette'][0],'#2468ac')
  with self.assertRaises(ValueError):content.preview(plan('summary'))
  self.assertEqual(content.preview(plan('learn_move'))['drafts'][0]['value']['palette'][0],'#2468ac')
  for slot in ('battle_healthbox_colors','battle_message_colors'):
   self.assertEqual(content.preview(plan(slot))['drafts'][0]['value']['palette'][0],'#2468ac')
  for slot in ('learn_move_sprites','menu_info'):
   with self.assertRaises(ValueError):content.preview(plan(slot))
 def test_layout_paint_bounds_and_restore(self):
  b=art.create(studio,'layout_test',{'slot':'summary'})
  args=dict(slot='summary',layout='page_info_map',x=2,y=3,width=2,height=1,entries=[1|1024|(6<<12),2|2048])
  before=copy.deepcopy(b);painted=art.paint(studio,b,args)
  self.assertEqual(b,before)
  native=b['source_resource']['ui_layouts']['page_info_map']
  expected=list(native);expected[98:100]=args['entries']
  self.assertEqual(painted['ui_tilemaps']['summary']['page_info_map'],expected)
  assets.validate(painted)
  for change in [{'x':31},{'y':20},{'entries':[512,1]},{'entries':[7<<12,1]},{'entries':[True,1]},{'entries':[1]},{'layout':[]},{'width':0}]:
   with self.subTest(change=change),self.assertRaises(ValueError):art.paint(studio,b,{**args,**change})
  restored=art.paint(studio,painted,dict(slot='summary',layout='page_info_map',restore=True))
  self.assertEqual(restored['ui_tilemaps']['summary'],{})
 def test_ai_layout_operation(self):
  plan={'operations':[dict(tool='assets.copy-ui-tiles',target='layout_test',args_json=json.dumps({'slot':'party'})),dict(tool='assets.paint-ui-layout',target='layout_test',args_json=json.dumps(dict(slot='party',layout='bg_map',x=0,y=0,width=1,height=1,entries=[3|1024])))]}
  b=content.preview(plan)['drafts'][0]['value']
  self.assertEqual(b['ui_tilemaps']['party']['bg_map'][0],1027)
 def test_unique_owner_migration_and_rollback(self):
  a=art.create(studio,'a',{'slot':'party'});a['ui_tile_banks']={'party':a['source_resource']['tile_order']}
  original=studio.ROOT
  with tempfile.TemporaryDirectory() as tmp,patch.object(studio,'ROOT',Path(tmp)):
   (studio.ROOT/'assets').mkdir()
   for name in ('crates','tools','docs','scripts'):
    if (original/name).exists():(studio.ROOT/name).symlink_to(original/name)
   for source in (original/'assets').iterdir():
    if source.name!='editor':(studio.ROOT/'assets'/source.name).symlink_to(source)
   assets.save(studio.ROOT,a,'new');b=copy.deepcopy(a);b['id']='b'
   with self.assertRaises(ValueError):assets.save(studio.ROOT,b,'new')
   cleared=copy.deepcopy(a);cleared['ui_tile_banks']={}
   drafts=[dict(table='assets',id='b',value=b,revision='new'),dict(table='assets',id='a',value=cleared,revision=assets.revision(a))]
   before=assets.path(studio.ROOT).read_bytes();save=assets.save
   def fail(root,b,*args,**kwargs):
    if b['id']=='a':raise OSError('late failure')
    return save(root,b,*args,**kwargs)
   with patch.object(assets,'save',side_effect=fail):
    with self.assertRaisesRegex(OSError,'late failure'):content.save_batch(drafts)
   self.assertEqual(assets.path(studio.ROOT).read_bytes(),before)
   content.save_batch(drafts);self.assertEqual(assets.read(studio.ROOT,'b')['value']['ui_tile_banks'],a['ui_tile_banks'])
if __name__=='__main__':unittest.main()
