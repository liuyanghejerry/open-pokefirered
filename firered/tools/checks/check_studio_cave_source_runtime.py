"""Compile an independent cave and decode its full packet in an owned data crate."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse
import hashlib
import json
import os
import shutil
import subprocess
import tempfile
from pathlib import Path

import studio_cave_source as cave
from studio_map_composition import decode
from test_studio_cave_source import scene

TEST = r'''
#[cfg(test)]mod studio_cave_source_runtime {
 use super::*;
 #[test]fn compiled_source_matches_preview_pixels_collision_border_and_animation() {
  let out:std::path::PathBuf=std::env::var("STUDIO_CAVE_OUTPUT").unwrap().into();
  let raw=std::fs::read(out.join("compiled.json")).unwrap();
  let config:serde_json::Value=serde_json::from_slice(&raw).unwrap();
  let mut layout:StudioLayout=serde_json::from_slice(&raw).unwrap();
  layout.source_project=Some("cave:Custom_Cave_Compiler".into());
  layout.events_json=Some("{\"objects\":[],\"warps\":[]}".into());
  let f=all_map_files().find(|f|f.name=="Johto_Azalea_SlowpokeWell_B1F").unwrap();
  let mut map=GameMap::from_files_with_layout(f,"Custom_Cave_Compiler",Some(Box::leak(Box::new(layout))));
  let(w,h)=(map.map_width(),map.map_height());assert_eq!((w,h),(24,20));
  assert_eq!(map.name,"Custom_Cave_Compiler");assert_eq!(map.behavior_at(5,16),0x61);
  assert!(!map.is_blocked(7,11));assert!(map.is_blocked(4,7));assert!(map.is_blocked(5,13));
  assert!(serde_json::from_str::<serde_json::Value>(map.events_json()).unwrap()["objects"].as_array().unwrap().is_empty());
  let mut pixels=vec![0u8;w*h*256*4];
  for y in 0..h {for x in 0..w {
   let expected=config["blocks"][y*w+x].as_u64().unwrap()as u16;assert_eq!(map.block_at(x as i32,y as i32),expected);
   let mt=map.metatile(expected&1023).unwrap();for(q,e)in mt.entries.iter().enumerate(){let tile=map.tile(e&1023).unwrap();
    for py in 0..8{for px in 0..8{let sx=if e&1024!=0{7-px}else{px};let sy=if e&2048!=0{7-py}else{py};let ink=tile[sy*8+sx];if ink==0{continue}let c=map.palette((e>>12)as u8)[ink as usize];let o=((y*16+q%4/2*8+py)*w*16+x*16+q%2*8+px)*4;pixels[o..o+4].copy_from_slice(&[c.r,c.g,c.b,c.a]);}}
   }
  }}
  let want=std::fs::read(out.join("preview.rgba")).unwrap();assert_eq!(pixels.len(),want.len());
  for(i,(a,b))in pixels.chunks_exact(4).zip(want.chunks_exact(4)).enumerate(){assert_eq!(a,b,"pixel {},{}",i%(w*16),i/(w*16));}
  let border=config["border_pattern"]["blocks"].as_array().unwrap();
  for y in -4i32..24 {for x in -4i32..28 {if x<0||y<0||x>=w as i32||y>=h as i32 {let index=y.rem_euclid(2)*2+x.rem_euclid(2);assert_eq!(map.block_at(x,y),border[index as usize].as_u64().unwrap()as u16);}}}
  let a=&config["graphics"]["animations"][0];let key=a["key"].as_str().unwrap();let tile=a["tile"].as_u64().unwrap()as u16;
  assert_eq!(map.custom_animation_cycle(key),Some(12));let initial=map.tiles.clone();let mut changes=0;
  for counter in 1..=80 {let counter=counter%12;let mut writes=Vec::new();map.apply_custom_animation(key,counter,&mut|i,p|writes.push((i,*p)));for(i,p)in writes{map.set_tile(i,&p);changes+=1;}}
  assert_eq!(changes,20);for(i,t)in initial.iter().enumerate(){if i!=tile as usize{assert_eq!(map.tiles[i],*t);}}
 }
}
'''


def main():
    parser = argparse.ArgumentParser();parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args();out = args.output.resolve();out.mkdir(parents=True, exist_ok=False)
    original = Path(__file__).resolve().parents[2]
    def hashes():
        return {str(p.relative_to(original)): hashlib.sha256(p.read_bytes()).hexdigest()
                for p in (original/'assets').rglob('*') if p.is_file()}
    before = hashes()
    doc = scene();packet = cave.compile(doc);image = decode(cave.preview(doc)['image'])
    (out/'compiled.json').write_text(json.dumps(packet))
    (out/'source.json').write_text(json.dumps(doc))
    (out/'preview.rgba').write_bytes(image.tobytes());image.save(out/'preview.png')
    with tempfile.TemporaryDirectory(prefix='studio-cave-source-runtime-') as temp:
        root = Path(temp)/'firered';(root/'crates').mkdir(parents=True)
        shutil.copytree(original/'crates/firered-data', root/'crates/firered-data')
        (root/'assets').symlink_to(original/'assets', target_is_directory=True)
        manifest = (original/'Cargo.toml').read_text()
        (root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]', 1)[1])
        shutil.copy2(original/'Cargo.lock', root/'Cargo.lock')
        target = root/'crates/firered-data/src/maps.rs';target.write_text(target.read_text()+TEST)
        with (out/'native.log').open('w') as log:
            result = subprocess.run(['cargo', 'test', '--offline', '--manifest-path', str(root/'Cargo.toml'),
                                     '-p', 'firered-data', '--lib', 'studio_', '--', '--nocapture'],
                                    env={**os.environ, 'CARGO_TARGET_DIR': str(original/'target/studio-dialogue-runtime'),
                                         'STUDIO_CAVE_OUTPUT': str(out)}, stdout=log, stderr=subprocess.STDOUT)
    unchanged = before == hashes()
    report = dict(passed=result.returncode == 0 and unchanged, source_assets_unchanged=unchanged,
                  scope='Independent cave full base/extension packet decoded in native GameMap; exact full-map RGBA, collision, ladder behavior, periodic border and 80 custom animation steps. Existing Studio map data tests also run.',
                  editor_creation_integrated=False, actual_codex_creation_verified=False, whole_game_complete=False)
    (out/'report.json').write_text(json.dumps(report, indent=2)+'\n');print(json.dumps(report));assert report['passed']


if __name__ == '__main__':
    main()
