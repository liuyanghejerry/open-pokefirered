"""Native move keeps mechanics while its saved animation uses a different source."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def plan(op,battle_fixture):
    result=battle_fixture.plan(op)
    result['operations'].insert(0,op('record.patch','moves:TACKLE',path=['animation'],value='EMBER'))
    return result

def test(source):
    source=source.replace('&["SCRATCH"]','&["TACKLE"]')
    source=source.replace('  for _ in 0..4000 {','  let mut fire_seen=false;\n  for _ in 0..4000 {')
    needle='   if game.defeated_trainers.iter()'
    extra=r'''   if !fire_seen && game.battle.as_ref().and_then(|b|b.move_anim.as_ref()).is_some_and(|a|a.sprites().iter().any(|s|s.template=="gEmberSpriteTemplate")) {
    fire_seen=true;
    crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("native-move-animation.png").display())).unwrap();
   }
'''
    source=source.replace(needle,extra+needle,1)
    source=source.replace('  std::fs::write(output.join("settled.json")','''  assert!(fire_seen,"saved TACKLE animation must create EMBER sprites in real battle");
  assert_eq!(game.party[0].moves[0].0,"TACKLE");assert!(game.party[0].moves[0].1<35);
  std::fs::write(output.join("native-move.json"),serde_json::to_string_pretty(&serde_json::json!({"move":game.party[0].moves[0].0,"remaining_pp":game.party[0].moves[0].1,"ember_sprites_seen":fire_seen})).unwrap()).unwrap();
  std::fs::write(output.join("settled.json")''')
    return source
