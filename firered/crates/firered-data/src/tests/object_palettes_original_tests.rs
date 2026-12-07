use super::*;
struct Ram {unfaded:[u16;512],faded:[u16;512],mode:u8,copies:u32}
impl Services for Ram {
    fn load_palette(&mut self,offset:usize,colors:&[u16])->Result<(),String> {
        self.unfaded[offset..offset+colors.len()].copy_from_slice(colors);
        self.faded[offset..offset+colors.len()].copy_from_slice(colors);self.copies+=2;Ok(())
    }
    fn apply_global_tint(&mut self,offset:usize,count:usize)->Result<(),String> {
        apply_global_tint(&mut self.unfaded,&mut self.faded,offset,count,self.mode)?;
        if matches!(self.mode,1|2) {self.copies+=1;}Ok(())
    }
}
fn word(row:&[u8],offset:usize)->u32 {u32::from_le_bytes(row[offset..offset+4].try_into().unwrap())}
fn compare_words(actual:&[u16],row:&[u8],offset:usize,case:u32,op:u32,field:&str) {
    for (i,value) in actual.iter().enumerate() {
        let at=offset+i*2;let expected=u16::from_le_bytes([row[at],row[at+1]]);
        assert_eq!(*value,expected,"case={case} op={op} {field}[{i}]");
    }
}
#[test]
fn allocation_reflection_and_all_rgb555_tints_match_2161_original_c_snapshots() {
    let expected=include_bytes!("../../../../../assets/recreation-navel-rock/drafts/field-object-palette-native-next-001/original/expected.bin");
    const ROW:usize=36+1040*2;
    assert_eq!(expected.len(),2161*ROW);
    let mut s=State::default();let mut ram=Ram{unfaded:[0;512],faded:[0;512],mode:0,copies:0};
    for row in expected.chunks_exact(ROW) {
        let case=word(row,0);let op=word(row,4);let a=word(row,8) as u16;let b=word(row,12) as u16;
        let mut ret=-1i32;
        let raw=std::array::from_fn(|i|((u32::from(a)*31+i as u32*103)&0xffff) as u16);
        match op {
            0=>{s=State::default();ram.mode=0;ram.copies=0;
                for i in 0..512 {ram.unfaded[i]=((i as u32*17+case*13)&0xffff) as u16;ram.faded[i]=ram.unfaded[i]^0xffff;}},
            1=>s.free_all(),2=>s.reserved=a as u8,3=>ret=i32::from(s.alloc(a)),4=>ret=i32::from(s.index(a)),
            5=>ret=i32::from(s.load_sprite_palette(a,&raw,&mut ram).unwrap()),6|16=>s.free(a),
            7=>ret=i32::from(s.tag(a as u8).unwrap()),8=>s.init_objects(a as u8,&mut ram).unwrap(),
            9=>s.patch(a,b as u8,&mut ram).unwrap(),10=>s.player_reflection(a,b as u8,&mut ram).unwrap(),
            11=>s.special_reflection(a,b as u8,&mut ram).unwrap(),12=>s.load_object(a,&mut ram).unwrap(),
            13=>ret=i32::from(s.object_tag(a as u8).unwrap()),14=>ram.mode=a as u8,
            15=>ram.apply_global_tint(256+usize::from(a)*16,16).unwrap(),
            17=>{s.load_sprite_palette(a,&raw,&mut ram).unwrap();s.load_sprite_palette(b,&raw,&mut ram).unwrap();},
            18=>{s.load_object(a,&mut ram).unwrap();s.load_object(b,&mut ram).unwrap();},
            19=>ret=i32::from(STATIC_OBJ_REFLECTION_MAP[usize::from(a)]),20=>s.free_and_reserve_objects(),
            21=>{for i in 0..512 {ram.unfaded[i]=(usize::from(a)*512+i) as u16;}
                apply_global_tint(&mut ram.unfaded,&mut ram.faded,0,512,b as u8).unwrap();ram.copies+=1;},
            _=>panic!("unrecognized original input {op}"),
        }
        assert_eq!(ret,word(row,16) as i32,"case={case} op={op} return");
        assert_eq!(u32::from(s.reserved),word(row,20),"case={case} op={op} reserved");
        assert_eq!(u32::from(s.reflection_type),word(row,24),"case={case} op={op} reflection");
        assert_eq!(u32::from(s.special_tag),word(row,28),"case={case} op={op} special tag");
        assert_eq!(ram.copies,word(row,32),"case={case} op={op} native RAM copy count");
        compare_words(&s.tags,row,36,case,op,"tags");
        compare_words(&ram.unfaded,row,68,case,op,"unfaded");
        compare_words(&ram.faded,row,1092,case,op,"faded");
    }
}
#[test]
fn unsafe_native_domains_and_missing_backup_are_explicit_errors() {
    let mut s=State::default();let mut ram=Ram{unfaded:[123;512],faded:[456;512],mode:0,copies:0};
    assert!(s.tag(16).is_err());assert!(s.init_objects(4,&mut ram).is_err());
    assert!(s.patch(0x1100,16,&mut ram).is_err());assert!(s.patch(0x1116,0,&mut ram).is_err());
    let before=(ram.unfaded,ram.faded);
    assert!(apply_global_tint(&mut ram.unfaded,&mut ram.faded,0,512,3).is_err());
    assert_eq!((ram.unfaded,ram.faded),before,"mode3 must not discard its missing backup side effect");
}
