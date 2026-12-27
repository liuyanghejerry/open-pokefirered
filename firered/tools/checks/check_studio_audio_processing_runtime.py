"""Compile the actual saved processing proposal and compare native mixer samples."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,sys
from pathlib import Path
import check_studio_audio_runtime as runtime

runtime.MIXER_EDIT_TEST=r'''
#[cfg(test)] mod studio_imported_audio_runtime {
 use super::*;
 #[test]fn processed_music_samples_and_loop_reach_the_mixer(){
  let id=sfx::id_of("MUS_STUDIO_RUNTIME").unwrap();assert_eq!(id,32768);
  let out=AudioOut{mixer:Arc::new(Mutex::new(Mixer::default())),device_rate:8000,status:String::new(),_stream:None};
  assert!(out.play_music_id(id));let mut m=out.mixer.lock().unwrap();
  assert_eq!(m.voices[0].channels,2);assert_eq!(m.voices[0].samples.len(),720);assert_eq!(m.voices[0].step,1.0);assert_eq!(m.voices[0].loop_start,80);
  for frame in 0..360usize {
   let envelope=frame.min(80)*(359-frame).min(80);
   assert_eq!(m.voices[0].samples[frame*2],(2400*envelope/6400) as i16,"left frame {frame}");
   assert_eq!(m.voices[0].samples[frame*2+1],-((1600*envelope/6400) as i16),"right frame {frame}");
  }
  let (left,right)=m.next_frame();assert_eq!((left,right),(0.0,0.0));
  for _ in 0..364 {m.next_frame();}assert!(m.music_playing());assert_eq!(m.voices[0].pos,85.0);
 }
 #[test]fn processed_effect_and_bound_cry_preserve_identity_and_playback(){
  let id=sfx::id_of("SE_STUDIO_RUNTIME").unwrap();assert_eq!(id,32769);
  let cry=firered_data::cries::cry("PIKACHU").unwrap();assert_eq!(cry.cry_id,id);assert_eq!(cry.frames,800);assert_eq!(cry.rate,8000);
  let out=AudioOut{mixer:Arc::new(Mutex::new(Mixer::default())),device_rate:8000,status:String::new(),_stream:None};
  assert!(out.play_id(id,127,0));{
   let mut m=out.mixer.lock().unwrap();assert_eq!(m.voices[0].channels,2);
   for frame in 0..800usize {
    let numerator=(799-frame).min(200);
    assert_eq!(m.voices[0].samples[frame*2],(600*numerator/200) as i16,"left frame {frame}");
    assert_eq!(m.voices[0].samples[frame*2+1],-((400*numerator/200) as i16),"right frame {frame}");
   }
   let (left,right)=m.next_frame();assert!(left>0.0&&right<0.0);for _ in 0..801{m.next_frame();}assert_eq!(m.active(),0);
  }
  assert!(out.play_cry_id(id,firered_data::cries::CryMode::Normal,0));let mut m=out.mixer.lock().unwrap();assert_eq!(&m.voices[0].samples[..2],&[600,-400]);
 }
}
'''
if __name__=='__main__':
 parser=argparse.ArgumentParser();parser.add_argument('--output',type=Path,required=True);parser.add_argument('--edit-plan',type=Path,required=True);args=parser.parse_args()
 try:runtime.main()
 except SystemExit as e:
  if e.code:raise
  p=args.output/'report.json';d=json.loads(p.read_text());d['scope']='Actual unchanged Codex gain/fade plan compiled into isolated game: all 360 stereo music frames and all 800 stereo SFX frames compared against independent integer envelope oracles; stable map music, SFX and species cry IDs, loop80, one-shot completion and actual cry mixer playback verified. No hardware output claim.';p.write_text(json.dumps(d,indent=2)+'\n');print(json.dumps(d))
