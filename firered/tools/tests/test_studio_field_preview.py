import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,io,json,math,os,time,unittest,base64
from pathlib import Path
from PIL import Image
import firered_studio as studio
import studio_animation_preview as preview
import studio_assistant_visuals as visuals
import studio_field_animation as field
import studio_ui_tiles as tiles
import test_studio_new_game as setup
from check_studio_assistant_script_catalog import hashes

class FieldPreviewTests(unittest.TestCase):
 setUp=setup.NewGameTests.setUp
 tearDown=setup.NewGameTests.tearDown
 def request(self,**changes):return dict(dict(kind='field',id='overview',value=field.defaults()),**changes)
 def job(self,data):
  job=preview.start(studio,data);deadline=time.monotonic()+60
  while True:
   job=preview.get(job['id'])
   if not job['running']:break
   if time.monotonic()>deadline:raise AssertionError('specific preview job still live: '+job['id'])
   time.sleep(.05)
  self.assertIsNone(job['error']);return job
 def ticks(self,c,indoor):
  opening=math.ceil(32/c['banner_speed']) if indoor else max(math.ceil(240/c['open_x_speed']),math.ceil((c['outdoor_center']-c['outdoor_top'])/c['open_y_speed']),math.ceil((c['outdoor_bottom']-c['outdoor_center']-1)/c['open_y_speed']))
  closing=math.ceil(32/c['banner_speed']) if indoor else max(1,math.ceil(max(c['outdoor_center']-c['outdoor_top'],c['outdoor_bottom']-c['outdoor_center']-1)/c['close_y_speed']))
  return c['toss_frames']+2+opening+math.ceil((320-c['mon_stop_x'])/c['mon_speed'])+c['hold_frames']+1+(c['mon_stop_x']+64)//c['mon_speed']+1+closing+1
 def test_invalid_requests_do_not_start_jobs_or_write(self):
  count=len(preview.JOBS);before=hashes(self.root)
  for change in [dict(id='other'),dict(indoor=1),dict(species='MISSING'),dict(max_frames=0),dict(max_frames=True),dict(context=[]),dict(value=dict(field.defaults(),mon_speed=0)),dict(value=dict(field.defaults(),outdoor_center=120)),dict(unexpected=True)]:
   with self.subTest(change=change),self.assertRaises(ValueError):preview.start(studio,self.request(**change))
  self.assertEqual(len(preview.JOBS),count);self.assertEqual(before,hashes(self.root))
 def test_actual_indoor_outdoor_draft_timings_and_truncation(self):
  before=hashes(self.root)
  for indoor in [False,True]:
   value=field.defaults();value.update(toss_frames=37,hold_frames=9,mon_speed=13,banner_speed=5,outdoor_center=69,indoor_top=35)
   result=self.job(self.request(value=value,indoor=indoor,species='PIDGEY'))['result'];self.assertTrue(result['terminated']);self.assertEqual(result['total_frames'],self.ticks(value,indoor));self.assertEqual(len(result['frames']),result['total_frames']+1);self.assertGreater(len(result['images']),20);self.assertEqual(result['renderer'],'firered-app FireRedGame show-mon draw/tick');self.assertEqual(result['scene'],dict(indoor=indoor,species='PIDGEY'))
  short=self.job(self.request(max_frames=2));self.assertFalse(short['result']['terminated']);self.assertEqual(short['result']['total_frames'],2);self.assertTrue(preview.image(short['id'],0).startswith(b'\x89PNG'));self.assertEqual(before,hashes(self.root))
 def test_unsaved_banner_bank_changes_actual_pixels(self):
  before=hashes(self.root)
  # Real copy/binding snapshot, held only in the request.
  bank=tiles.create(studio,'preview_field_bank',dict(slot='field_streaks_indoors'));bank['ui_tile_banks']={'field_streaks_indoors':['tile_'+str(i) for i in range(4)]};bank['palette']=['#000000']+['#ef12ab']*15
  context=dict(drafts=[dict(table='assets',id=bank['id'],revision='new',value=bank)])
  job=self.job(self.request(indoor=True,context=context));marker=bytes.fromhex('ef12ab')+b'\xff';found=0
  for i in range(len(job['result']['images'])):
   im=Image.open(io.BytesIO(preview.image(job['id'],i))).convert('RGBA');found=max(found,im.tobytes().count(marker))
  self.assertGreater(found,300);self.assertEqual(before,hashes(self.root))
 def test_field_visual_contract_and_stale_draft_rejection(self):
  image=Image.new('RGB',(720,180),'#123456');buf=io.BytesIO();image.save(buf,format='PNG');value=field.defaults();visual=dict(kind='field-animation',id='overview',value=value,frames=[0,10],selected=10,total_frames=100,terminated=True,scene=dict(indoor=True,species='RATTATA'),image='data:image/png;base64,'+base64.b64encode(buf.getvalue()).decode());context=dict(table='field-animation',id='overview',value=value,visuals=[visual]);text,paths,receipts=visuals.prepare(context);self.assertEqual(paths,[]);self.assertNotIn('image',text['visuals'][0]);self.assertEqual(receipts[0]['kind'],'field-animation')
  bad=copy.deepcopy(context);bad['value']['hold_frames']=17
  # visual and context deliberately share value above: break that alias for stale case.
  bad['visuals'][0]['value']=field.defaults()
  with self.assertRaisesRegex(ValueError,'不一致'):visuals.prepare(bad)
  bad=copy.deepcopy(context);bad['visuals'][0]['scene']['indoor']=1
  with self.assertRaisesRegex(ValueError,'场景'):visuals.prepare(bad)
if __name__=='__main__':unittest.main()
