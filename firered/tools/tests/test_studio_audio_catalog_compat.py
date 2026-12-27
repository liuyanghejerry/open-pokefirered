"""Both audio authoring protocols preserve the other catalog during edits."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64,hashlib,io,json,tempfile,unittest,wave
from pathlib import Path
import studio_audio as pcm
import studio_audio_import as disk

class AudioCatalogCompatibility(unittest.TestCase):
 def setUp(self):
  self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name)
  self.path=pcm.path(self.root);self.path.parent.mkdir(parents=True)
 def tearDown(self):self.temp.cleanup()
 def attach(self):
  state={'docs':{},'tables':{}}
  pcm.attach(self.root,state,hashlib.sha256());return state
 def wav(self):
  out=io.BytesIO()
  with wave.open(out,'wb')as w:w.setnchannels(1);w.setsampwidth(2);w.setframerate(8000);w.writeframes(b'\x00\x00\x01\x00')
  return dict(kind='sfx',wav_base64=base64.b64encode(out.getvalue()).decode())
 def test_legacy_pcm_catalog_is_read_without_writes_or_lost_samples(self):
  value=dict(name='Native PCM',kind='sfx',rate=8000,samples=[0,1,-1])
  self.path.write_text(json.dumps(dict(version=1,audio={'AUDIO_PCM':value})));before=self.path.read_bytes()
  self.assertEqual(disk.library(self.root)['audio']['AUDIO_PCM'],value)
  self.assertEqual(disk.library(self.root)['sounds'],[]);self.assertEqual(self.path.read_bytes(),before)
 def test_disk_catalog_is_read_without_writes_or_lost_rows(self):
  row=dict(name='SE_STUDIO_KEEP',id=32768,kind='sfx')
  self.path.write_text(json.dumps(dict(version=1,sounds=[row])));before=self.path.read_bytes();state=self.attach()
  self.assertEqual(state['tables']['audio'],{});self.assertEqual(state['docs'][self.path]['sounds'],[row]);self.assertEqual(self.path.read_bytes(),before)
 def test_each_saver_preserves_the_other_protocols_records(self):
  disk.save(self.root,'SE_STUDIO_ONE',self.wav(),'new');state=self.attach()
  value=dict(name='PCM',kind='sfx',rate=8000,samples=[3,2,1]);state['tables']['audio']['AUDIO_PCM']=value
  self.path.write_text(json.dumps(state['docs'][self.path]));first=disk.read(self.root,'SE_STUDIO_ONE')
  self.assertEqual(first['value']['id'],32768)
  disk.save(self.root,'SE_STUDIO_TWO',self.wav(),'new');state=self.attach()
  self.assertEqual(state['tables']['audio']['AUDIO_PCM'],value)
  self.assertEqual([r['name']for r in state['docs'][self.path]['sounds']],['SE_STUDIO_ONE','SE_STUDIO_TWO'])
  self.assertEqual(disk.read(self.root,'SE_STUDIO_ONE'),first)

if __name__=='__main__':unittest.main()
