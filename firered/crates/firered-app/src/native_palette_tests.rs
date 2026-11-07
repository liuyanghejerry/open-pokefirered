//! Independent literal-C command stream; expected banks are never calculated
//! by a second Rust fade algorithm. All512 words of each bank are hashed.
use super::*;
fn bytes(hex:&str)->Vec<u8> {hex.as_bytes().chunks_exact(2).map(|c|u8::from_str_radix(std::str::from_utf8(c).unwrap(),16).unwrap()).collect()}
fn hash(bank:&[u16])->String {
    let mut hash=0xcbf29ce484222325u64;
    for value in bank {for byte in value.to_le_bytes(){hash=(hash^u64::from(byte)).wrapping_mul(0x100000001b3);}}
    format!("{hash:016x}")
}
#[test]
fn all_original_c_palette_commands_match_three_banks_and_every_half_update() {
    let commands=include_str!("../../../assets/recreation-mystery-gift/native/ui/oracle/native-palette/palette-commands.original.jsonl");
    let mut palette=Palette::new();let mut observed=0;let mut command_count=0;
    for line in commands.lines() {
        command_count+=1;let command:serde_json::Value=serde_json::from_str(line).unwrap();let integer=|key:&str|command[key].as_u64().unwrap();
        match command["op"].as_str().unwrap() {
            "reset"=>{palette=Palette::new();palette.load(0,&bytes(command["bank"].as_str().unwrap()));palette.hardware.copy_from_slice(palette.faded.as_slice());}
            "disabled"=>palette.disabled=command["value"].as_bool().unwrap(),
            "load"=>palette.load(integer("offset") as usize,&bytes(command["bytes"].as_str().unwrap())),
            "begin"=>{assert_eq!(integer("selected"),u64::from(u32::MAX));assert_eq!(integer("delay"),0);assert_eq!(integer("color"),0);palette.begin(integer("start") as u8,integer("target") as u8);}
            "update"=>{palette.update();}
            "transfer"=>palette.transfer(),
            "observe"=>{
                observed+=1;let context=format!("{}:{}:{}",command["case"],command["frame"],command["stage"]);
                assert_eq!((u64::from(palette.active),u64::from(palette.y),u64::from(palette.obj),u64::from(palette.pending),u64::from(palette.finishing),u64::from(palette.finish_count),u64::from(palette.disabled)),
                    (integer("active"),integer("y"),integer("obj"),integer("pending"),integer("finishing"),integer("finish_count"),integer("disabled")),"palette controls {context}");
                assert_eq!(hash(palette.unfaded.as_slice()),command["unfaded_hash"].as_str().unwrap(),"unfaded {context}");
                assert_eq!(hash(palette.faded.as_slice()),command["faded_hash"].as_str().unwrap(),"faded {context}");
                assert_eq!(hash(palette.hardware.as_slice()),command["hardware_hash"].as_str().unwrap(),"PLTT {context}");
            }
            op=>panic!("unknown original C command {op}"),
        }
    }
    assert_eq!(command_count,626);assert_eq!(observed,315);
}
