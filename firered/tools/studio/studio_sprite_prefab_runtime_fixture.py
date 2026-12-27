"""An unchanged real AI conversion proposal exercised in the game renderer."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64,json
import studio_assets

def seed(studio,path):
    bundle=json.loads((path.parent/'source-bundle.json').read_text());studio_assets.save(studio.ROOT,bundle,'new')

def expected(studio,content,output):
    value=content.read_target('maps','PalletTown')['value'];value.pop('border_pattern',None)
    data=content.map_preview('PalletTown',value,events={})
    (output/'map-preview.png').write_bytes(base64.b64decode(data.split(',',1)[1]))

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn converted_prefab_draws_and_blocks_player(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("PalletTown").unwrap();
  assert!(game.map.is_blocked(4,8));assert!(game.map.is_blocked(4,9));
  assert!(!game.map.is_blocked(5,8));assert!(!game.map.is_blocked(5,9));assert!(!game.map.is_blocked(4,10));
  crate::debug_proto::run_script(&mut game,"teleport 5,8\nstep 30\nhold LEFT 16\nstep 20\n").unwrap();
  assert_eq!(game.actor.tile(),(5,8),"authored prefab collision blocks entry");
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("prefab.png").display())).unwrap();
  std::fs::write(output.join("camera.json"),serde_json::to_string(&[game.camera.position.x.round() as i32,game.camera.position.y.round() as i32]).unwrap()).unwrap();
  crate::debug_proto::run_script(&mut game,"hold DOWN 16\nstep 20\n").unwrap();assert_eq!(game.actor.tile(),(5,9),"transparent cell retains existing walkable tile");
 }
}
'''

def verify(output):
    from PIL import Image
    expected=Image.open(output/'map-preview.png').convert('RGB');frame=Image.open(output/'prefab.png').convert('RGB')
    cx,cy=json.loads((output/'camera.json').read_text());matched=0
    for y in range(128,160):
        for x in range(64,80):
            assert frame.getpixel((x-cx,y-cy))==expected.getpixel((x,y)),(x,y)
            matched+=1
    return dict(matched_pixels=matched,collision_and_transparent_cells=True)
