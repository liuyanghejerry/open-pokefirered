import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
import studio_field_animation as field

class FieldAnimationTests(unittest.TestCase):
 def setUp(self):
  self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name);(self.root/'assets/editor').mkdir(parents=True)
  (self.root/'assets/pokedex.json').symlink_to(studio.ROOT/'assets/pokedex.json');self.file=self.root/'assets/editor/field-animation.json';self.file.write_bytes((studio.ROOT/'assets/editor/field-animation.json').read_bytes());self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
 def tearDown(self):self.patch.stop();self.temp.cleanup()
 def test_native_defaults_and_metadata(self):
  r=studio.read_record('field-animation','overview');self.assertEqual(r['value'],field.defaults());self.assertEqual(set(r['choices']['fields']),set(r['value']));self.assertEqual(studio.records('field-animation'),[dict(id='overview',label='秘传技横幅与时序')])
 def test_manual_save_preserves_other_file_metadata_and_checks_revision(self):
  doc=json.loads(self.file.read_text());doc['source_note']='keep';self.file.write_text(json.dumps(doc));r=studio.read_record('field-animation','overview');v=copy.deepcopy(r['value']);v['hold_frames']=9;studio.save_record('field-animation','overview',v,r['revision']);self.assertEqual(json.loads(self.file.read_text())['source_note'],'keep');self.assertEqual(studio.read_record('field-animation','overview')['value'],v)
  with self.assertRaises(FileExistsError):studio.save_record('field-animation','overview',r['value'],r['revision'])
 def test_ai_patch_preview_save_and_native_restore(self):
  # The regular preview reads unrelated global registries, so use the actual root
  # with only this source file redirected into the owned fixture.
  original=Path(__file__).resolve().parents[2];(self.root/'crates').symlink_to(original/'crates')
  for p in (original/'assets').iterdir():
   if p.name!='editor' and not (self.root/'assets'/p.name).exists():(self.root/'assets'/p.name).symlink_to(p)
  for p in (original/'assets/editor').iterdir():
   if p.name!='field-animation.json':(self.root/'assets/editor'/p.name).symlink_to(p)
  def operation(key,value):return dict(tool='record.patch',target='field-animation:overview',args_json=json.dumps(dict(path=[key],value=value)))
  before=self.file.read_bytes();proposal=content.preview(dict(operations=[operation('hold_frames',11),operation('scroll_speed',0)]));self.assertEqual(self.file.read_bytes(),before);content.save_batch(proposal['drafts']);v=studio.read_record('field-animation','overview')['value'];self.assertEqual((v['hold_frames'],v['scroll_speed']),(11,0));r=studio.read_record('field-animation','overview');studio.save_record('field-animation','overview',field.defaults(),r['revision']);self.assertEqual(studio.read_record('field-animation','overview')['value'],field.defaults())
 def test_invalid_boundaries_do_not_write(self):
  r=studio.read_record('field-animation','overview');before=self.file.read_bytes()
  cases=[{k:n} for k,(_,_,lo,hi) in field.FIELDS.items() for n in [lo-1,hi+1,True,1.5,'2']]+[dict(outdoor_top=90),dict(outdoor_center=120),dict(indoor_bottom=40)]
  for changes in cases:
   with self.subTest(changes=changes),self.assertRaises(ValueError):studio.save_record('field-animation','overview',dict(r['value'],**changes),r['revision'])
  for v in [{},dict(r['value'],extra=1),dict(r['value'],after='Dig')]:
   with self.assertRaises(ValueError):field.validate(studio,v)
  self.assertEqual(self.file.read_bytes(),before)
if __name__=='__main__':unittest.main()
