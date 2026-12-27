"""Map lifecycle hooks must execute through a complete authored trainer battle."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_battle_runtime_fixture as battle

def plan(op,double=False):
    result=battle.plan(op,double=double)
    for tag,var in [('on_resume','VAR_STUDIO_BATTLE_RESUME'),('on_return_to_field','VAR_STUDIO_BATTLE_RETURN')]:
        name='Studio_Battle_'+tag
        result['operations'].extend([op('script.program','map-scripts:'+name,stmts={name:[['addvar',[var,'1']],['end',[]]]}),op('map.bind-script','PalletTown',tag=tag,script=name)])
    return result

def test(double=False):
    result=battle.double_test() if double else battle.TEST
    needle='  let mut game=FireRedGame::new("PalletTown").unwrap();'
    result=result.replace(needle,needle+'\n  assert_eq!(game.vars.get("VAR_STUDIO_BATTLE_RESUME"),1);\n  assert_eq!(game.vars.get("VAR_STUDIO_BATTLE_RETURN"),0);')
    needle='  std::fs::write(output.join("settled.json")'
    assert needle in result
    result=result.replace(needle,'  assert_eq!(game.vars.get("VAR_STUDIO_BATTLE_RESUME"),2,"battle resumes the map exactly once");\n  assert_eq!(game.vars.get("VAR_STUDIO_BATTLE_RETURN"),1,"battle returns to field exactly once");\n'+needle,1)
    needle='  let before=game.actor.tile();'
    result=result.replace(needle,'  assert_eq!(game.vars.get("VAR_STUDIO_BATTLE_RETURN"),1,"postbattle dialogue does not replay return hooks");\n'+needle,1)
    return result
