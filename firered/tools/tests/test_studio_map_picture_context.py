import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64,copy,io,json,unittest,shutil
from PIL import Image
import test_studio_new_game as fixture
import studio_content_tools as content
import studio_linked_resource_fixture as linked
import studio_ow


def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
def image(data):return Image.open(io.BytesIO(base64.b64decode(data.split(',',1)[1]))).convert('RGBA')


class MapPictureContextTests(unittest.TestCase):
 setUp=fixture.NewGameTests.setUp
 tearDown=fixture.NewGameTests.tearDown
 def initial(self):return content.preview(linked.plan())['drafts']
 def test_new_map_before_and_after_preserve_pending_npc_and_pixels(self):
  initial=self.initial();proposal=content.preview(dict(operations=[op('map.paint',linked.MAP,brush='path',rect=[2,2,3,3])]),dict(drafts=initial));row=next(d for d in proposal['drafts'] if d['table']=='maps')
  for key in ['before_image','image']:
   rendered=image(row[key]);self.assertEqual(rendered.getpixel((80,48)),(255,255,0,255));self.assertEqual(rendered.getpixel((95,79)),(255,255,0,255))
  self.assertNotEqual(image(row['before_image']).tobytes(),image(row['image']).tobytes())
 def test_saved_map_current_event_and_palette_drafts_are_used_on_both_sides(self):
  initial=self.initial();content.save_batch(initial);events=content.read_target('events',linked.MAP);events['value']['objects'][0].update(x=6,y=5);art=content.read_target('assets',linked.BUNDLE);art['value']['palette'][4]='#00ffff'
  row=content.preview(dict(operations=[op('map.paint',linked.MAP,brush='path',rect=[2,2,3,3])]),dict(drafts=[events,art]))['drafts'][0]
  for key in ['before_image','image']:
   rendered=image(row[key]);self.assertEqual(rendered.getpixel((96,64)),(0,255,255,255));self.assertNotEqual(rendered.getpixel((80,48)),(255,255,0,255))
 def test_same_proposal_event_move_uses_distinct_before_and_after(self):
  initial=self.initial();row=content.preview(dict(operations=[op('map.paint',linked.MAP,brush='path',rect=[2,2,3,3]),op('record.patch','events:'+linked.MAP,path=['objects',0,'x'],value=6)]),dict(drafts=initial))['drafts'][0]
  self.assertEqual(image(row['before_image']).getpixel((80,48)),(255,255,0,255));self.assertEqual(image(row['image']).getpixel((96,48)),(255,255,0,255));self.assertNotEqual(image(row['image']).getpixel((80,48)),(255,255,0,255))


 def test_cave_before_and_after_preserve_pending_npc_art(self):
  import firered_studio as studio
  name='Custom_Picture_Cave';studio.create_map(name,'MtMoon_1F',20,18,0,'cave')
  content.save_batch(content.preview(dict(operations=[op('text.create','Studio_Cave_Npc_Text',value='Hi.$'),op('script.dialogue','Studio_Cave_Npc_Script',text='Studio_Cave_Npc_Text'),op('npc.create',name,local_id='LOCALID_CAVE_NPC',graphics_id='OBJ_EVENT_GFX_BOY',x=5,y=5,script='Studio_Cave_Npc_Script')]))['drafts'])
  events=content.read_target('events',name);npc=events['value']['objects'][0]
  pending=content.preview(dict(operations=[op('assets.replace',linked.BUNDLE,value=linked.bundle())]))['drafts']
  npc['graphics_id']='OBJ_EVENT_GFX_'+studio_ow.name(linked.BUNDLE,'ow').upper();pending.append(events)
  row=next(d for d in content.preview(dict(operations=[op('cave.paint',name,material=',',points=[[10,10]])]),dict(drafts=pending))['drafts'] if d['table']=='maps')
  for key in ['before_image','image']:
   rendered=image(row[key]);self.assertEqual(rendered.getpixel((npc['x']*16,npc['y']*16-16)),(255,255,0,255))

if __name__=='__main__':unittest.main()
