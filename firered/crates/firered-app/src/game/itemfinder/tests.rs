use super::*;
use serde_json::{Value,json};

#[test]
fn itemfinder_search_and_every_callback_match_original_c() {
    let cases:Vec<Value>=serde_json::from_str(include_str!("../../../../../assets/itemfinder_native/cases.json")).unwrap();
    let mut frames=0;
    for (index,c) in cases.iter().enumerate() {
        let world:World=serde_json::from_value(c["world"].clone()).unwrap();
        let hit=world.search(c["x"].as_i64().unwrap() as i16,c["y"].as_i64().unwrap() as i16);
        let (x,y,dings,under,flag,item,quantity)=hit.map_or((0,0,0,0,0,0,0),|h| {
            let (flag,item)=h.underfoot.unwrap_or_default();
            (h.x,h.y,h.dings,u8::from(h.underfoot.is_some()),flag,item,u8::from(h.underfoot.is_some()))
        });
        assert_eq!(json!([u8::from(hit.is_some()),x,y,dings,under,flag,item,quantity,search::direction(x,y)]),c["expected"]["search"],"search case {index}");
        let expected=c["expected"]["frames"].as_array().unwrap();
        if expected.is_empty() {continue;}
        let mut task=Task::new(hit);let mut loaded=u8::from(hit.is_some());let (mut cleared,mut unlocked,mut script)=(0,0,0);
        for (frame,e) in expected.iter().enumerate() {
            if frame>0 {
                match task.step(c["facing"].as_u64().unwrap() as u8,frame-1<135) {
                    Action::Finish(dig)=>{loaded=0;if dig {script+=1;}else{cleared+=1;unlocked+=1;}},
                    _=>{},
                }
                task.animate();
            }
            let sprites:Vec<_>=task.sprites.iter().map(|s|s.as_ref().map_or(Value::Null,|s|json!([s.x,s.y,s.dx,s.dy,s.cx,s.cy,s.picture,s.angle,u8::from(s.destroy)]))).collect();
            assert_eq!(json!([task.phase as u8,task.timer,task.remaining,task.ding,loaded,task.message,task.sounds,cleared,unlocked,script,sprites]),*e,"case {index}, callback frame {frame}");
            frames+=1;
        }
    }
    assert_eq!(cases.len(),1951);assert_eq!(frames,4521);
}
