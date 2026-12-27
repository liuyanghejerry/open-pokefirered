"""Compile the unchanged supplied stationery proposal in an owned game."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
from PIL import Image
import firered_studio as studio
import studio_content_tools as content
import studio_assets,studio_battle_art,studio_screen_art
from check_studio_assistant_script_catalog import hashes

TEST=r'''
#[cfg(test)]mod studio_mail_art_runtime {
 use super::*;
 #[test]fn saved_stationery_art_gender_backdrop_fades_and_message_overlays(){
  let out=std::path::PathBuf::from(std::env::var("STUDIO_MAIL_OUT").unwrap());
  for (index,item) in mail::MAIL_ITEMS.iter().enumerate(){
   let slot=mail::ART_SLOTS[index];let raw=std::fs::read(out.join(format!("{slot}.rgba"))).unwrap();assert_eq!(mail::art(item).unwrap(),raw);
   for female in [false,true]{
    let words=vec!["HELLO".into(),"WORLD".into()];let mut screen=MailScreen{item,message:false,words:&words,author:"STUDIO",holder:Some("CHARMANDER"),female};
    let mut plain=None;
    for fade in [0,8,16]{
     let mut frame=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);draw(&mut frame,&screen,fade);
     let expected=std::fs::read(out.join(format!("{slot}-{}-{fade}.rgba",female as u8))).unwrap();assert_eq!(frame.data,expected,"{item} gender={female} fade={fade}");
     if fade==0{frame.save_png(&out.join(format!("{slot}-{}.png",female as u8))).unwrap();plain=Some(frame.data);}
    }
    screen.message=true;let mut frame=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);draw(&mut frame,&screen,0);let plain=plain.unwrap();let mut text=0;let mut icon=0;
    for y in 0..160i32{for x in 0..240i32{let i=(y*240+x)as usize*4;if frame.data[i..i+4]==plain[i..i+4]{continue}
     let in_text=(24..216).contains(&x)&&(32..112).contains(&y)||(120..224).contains(&x)&&(120..144).contains(&y);
     let in_icon=mail::icon_pos(item).is_some_and(|(ix,iy)|(ix-16..ix+16).contains(&x)&&(iy-16..iy+16).contains(&y));
     assert!(in_text||in_icon,"unexpected overlay outside message/sender/icon for {item} ({x},{y})");if in_text{text+=1}else{icon+=1}
    }}assert!(text>100,"message and sender must remain visible");if mail::icon_pos(item).is_some(){assert!(icon>20,"holder icon missing");}
    frame.save_png(&out.join(format!("{slot}-{}-message.png",female as u8))).unwrap();
   }
  }
  assert!(mail::art("POTION").is_none());
 }
}
'''

def expected(root,out):
 pattern=(root/'assets/mail/pattern.bin').read_bytes();palettes=[[(13,22,26),(5,13,20)],[(28,15,17),(20,6,14)]]
 seen=set()
 for b in studio_assets.library(root)['tilesets']:
  for slot,ids in b.get('screen_layers',{}).items():
   if slot not in {'mail_'+n for n in studio_screen_art.MAIL_NAMES}:continue
   image=Image.new('RGBA',(240,160))
   for key in ids:image.alpha_composite(studio_battle_art.render(b,key))
   raw=image.tobytes();(out/(slot+'.rgba')).write_bytes(raw);seen.add(slot)
   for female,colors in enumerate(palettes):
    colors=[tuple((v<<3)|(v>>2) for v in color) for color in colors];back=Image.new('RGBA',(240,160));back.putdata([colors[int(pattern[(y%8)*8+x%8]==11)]+(255,) for y in range(160) for x in range(240)]);back.alpha_composite(image)
    for fade in (0,8,16):
     pixels=back.tobytes();pixels=bytes(v if i%4==3 else v*(16-fade)//16 for i,v in enumerate(pixels));(out/f'{slot}-{female}-{fade}.rgba').write_bytes(pixels)
 assert len(seen)==12,seen

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--plan',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original);supplied=json.loads(a.plan.read_text());plan=supplied.get('plan',supplied)
 with tempfile.TemporaryDirectory(prefix='studio-mail-runtime-') as tmp:
  root=Path(tmp)/'firered';(root/'crates').mkdir(parents=True);(root/'assets').mkdir()
  for name in ('firered-data','firered-app'):shutil.copytree(original/'crates'/name,root/'crates'/name)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
  for source in (original/'assets').iterdir():
   if source.name=='editor':shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  (root/'tools').symlink_to(original/'tools');studio.ROOT=root
  try:
   content.save_batch(content.preview(plan)['drafts']);expected(root,out);target=root/'crates/firered-app/src/mail_view.rs';target.write_text(target.read_text()+TEST)
   with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','studio_mail_art_runtime','--','--nocapture'],env={**os.environ,'STUDIO_MAIL_OUT':str(out),'CARGO_TARGET_DIR':str(original/'target/studio-dialogue-runtime')},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original
 assert before==hashes(original)
 report=dict(complete=result.returncode==0,unchanged_supplied_plan=True,source_assets_unchanged=True,templates=12,full_frame_comparisons=72,genders=2,fades=[0,8,16],message_sender_and_holder_overlays=True)
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));assert result.returncode==0
if __name__=='__main__':main()
