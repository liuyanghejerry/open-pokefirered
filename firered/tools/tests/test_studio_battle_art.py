import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,unittest
from PIL import Image
import firered_studio as studio
import studio_battle_art as art
import studio_content_tools as content

class BattleArtTests(unittest.TestCase):
 def test_all_native_backgrounds_roundtrip_without_color_loss(self):
  index=json.loads((studio.ROOT/'assets/battle_terrain/index.json').read_text())['terrains']
  for name,row in index.items():
   with self.subTest(name=name):
    bundle=art.create(studio,'background_test',dict(terrain=name))
    palettes=[bundle['palette'],*bundle['extra_palettes']]
    tiles={t['id']:t for t in bundle['tiles']};metas={m['id']:m for m in bundle['metatiles']}
    restored=Image.new('RGBA',(240,160));prefab=bundle['prefabs'][0]
    for i,mid in enumerate(prefab['cells']):
     for n,part in enumerate(metas[mid]['tiles'][:4]):
      tile=tiles[part['tile']];colors=palettes[tile['palette_index']]
      raw=b''.join(bytes.fromhex(colors[p][1:])+bytes([255 if p else 0]) for p in tile['pixels'])
      restored.paste(Image.frombytes('RGBA',(8,8),raw),(i%15*16+n%2*8,i//15*16+n//2*8))
    source=Image.frombytes('RGBA',(row['width'],row['height']),(studio.ROOT/'assets/battle_terrain'/row['file']).read_bytes())
    x=(source.width-240)//2;y=(source.height-160)//2
    self.assertEqual(restored.tobytes(),source.crop((x,y,x+240,y+160)).tobytes())
 def test_ai_copy_is_a_reviewable_independent_draft(self):
  path=studio.ROOT/'assets/editor/tilesets.json';before=path.read_bytes()
  result=content.preview(dict(operations=[dict(tool='assets.copy-battle-background',target='test_battle_art_copy',args_json=json.dumps(dict(terrain='cave')))]))
  self.assertEqual(len(result['drafts']),1)
  self.assertEqual(result['drafts'][0]['table'],'assets')
  self.assertEqual(result['drafts'][0]['value']['prefabs'][0]['width'],15)
  self.assertEqual(path.read_bytes(),before)
  with self.assertRaises(ValueError):art.create(studio,'bad',dict(terrain='../cave'))

class BindingTests(unittest.TestCase):
 def test_ai_copy_bind_and_unbind(self):
  operations=[dict(tool='assets.copy-battle-background',target='test_battle_binding',args_json=json.dumps(dict(terrain='cave'))),dict(tool='assets.bind-battle-background',target='test_battle_binding',args_json=json.dumps(dict(terrain='cave',prefab='background')))]
  result=content.preview(dict(operations=operations));bundle=result['drafts'][0]['value']
  self.assertEqual(bundle['battle_backgrounds'],{'cave':'background'})
  self.assertEqual(art.render(bundle,'background').getchannel('A').getextrema(),(255,255))
  operations.append(dict(tool='assets.bind-battle-background',target='test_battle_binding',args_json=json.dumps(dict(terrain='cave',prefab=None))))
  self.assertEqual(content.preview(dict(operations=operations))['drafts'][0]['value']['battle_backgrounds'],{})
 def test_saved_binding_migration_and_rollback(self):
  import copy,tempfile
  from pathlib import Path
  from unittest.mock import patch
  import studio_assets
  first=art.create(studio,'a',dict(terrain='cave'));first['battle_backgrounds']={'cave':'background'}
  with tempfile.TemporaryDirectory() as tmp,patch.object(studio,'ROOT',Path(tmp)):
   studio_assets.save(studio.ROOT,first,'new')
   second=copy.deepcopy(first);second['id']='b'
   cleared=copy.deepcopy(first);cleared['battle_backgrounds']={}
   ds=[dict(table='assets',id='b',value=second,revision='new'),dict(table='assets',id='a',value=cleared,revision=studio_assets.revision(first))]
   content.save_batch(ds)
   self.assertEqual(studio_assets.read(studio.ROOT,'b')['value']['battle_backgrounds'],{'cave':'background'})
   self.assertEqual(studio_assets.read(studio.ROOT,'a')['value']['battle_backgrounds'],{})
   before=studio_assets.path(studio.ROOT).read_bytes()
   with self.assertRaises(ValueError):studio_assets.save(studio.ROOT,first,studio_assets.revision(cleared))
   self.assertEqual(studio_assets.path(studio.ROOT).read_bytes(),before)
 def test_bound_prefab_removal_requires_unbinding(self):
  value=art.create(studio,'test_bound_prefab_removal',dict(terrain='cave'));value['battle_backgrounds']={'cave':'background'}
  context=dict(drafts=[dict(table='assets',id=value['id'],value=value,revision='new')])
  remove=dict(tool='assets.remove-item',target=value['id'],args_json=json.dumps(dict(kind='prefabs',id='background')))
  with self.assertRaisesRegex(ValueError,'战斗背景 cave'):content.preview(dict(operations=[remove]),context)
  unbind=dict(tool='assets.bind-battle-background',target=value['id'],args_json=json.dumps(dict(terrain='cave',prefab=None)))
  result=content.preview(dict(operations=[unbind,remove]),context)
  self.assertEqual(result['drafts'][0]['value']['prefabs'],[])
 def test_invalid_binding_and_duplicate_are_rejected(self):
  import copy,studio_assets
  bundle=art.create(studio,'a',dict(terrain='cave'));bundle['battle_backgrounds']={'cave':'background'}
  for change in ('missing','size','transparent'):
   broken=copy.deepcopy(bundle)
   if change=='missing':broken['prefabs']=[]
   elif change=='size':broken['prefabs'][0]['width']=14
   else:
    for tile in broken['tiles']:tile['pixels']=[0]*64
   with self.subTest(change=change),self.assertRaises(ValueError):studio_assets.validate(broken)
  second=copy.deepcopy(bundle);second['id']='b'
  with self.assertRaisesRegex(ValueError,'重复绑定'):art.validate_library(studio.ROOT,{'a':bundle,'b':second})

if __name__=='__main__':unittest.main()
