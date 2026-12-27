"""Existing trainer renamed through Studio, challenged by authored NPC script."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json

def plan(op,battle_fixture):
    result=battle_fixture.plan(op)
    result['operations'][0]=op('record.patch','trainers:YOUNGSTER_BEN',path=['name'],value='ALEX')
    for operation in result['operations']:
        if operation['tool']=='script.trainer':
            args=json.loads(operation['args_json']);args['trainer']='YOUNGSTER_BEN';operation['args_json']=json.dumps(args)
    return result

def test(source):
    source=source.replace('Custom_Studio_Runtime_Trainer','YOUNGSTER_BEN')
    needle='  crate::debug_proto::run_script(&mut game,&format!("shot {}\\n",output.join("battle.png").display())).unwrap();'
    assert needle in source
    return source.replace(needle,'''  crate::debug_proto::run_script(&mut game,"step 240\\n").unwrap();
  let battle=game.battle.as_ref().unwrap();
  assert_eq!(battle.trainer_name_only,"ALEX");
  assert!(battle.trainer_name.contains("ALEX"));
  assert!(!battle.trainer_name.contains("BEN"));
  std::fs::write(output.join("name.json"),serde_json::to_string_pretty(&serde_json::json!({"id":battle.trainer_id,"display":battle.trainer_name,"name":battle.trainer_name_only})).unwrap()).unwrap();
'''+needle)
