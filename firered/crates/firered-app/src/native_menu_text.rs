//! Shared immediate native menu text: raw controls and original glyph pixels.
/// Original RenderText glyph/control interpretation for immediate native menu
/// printers. A fixed-width card field receives an appended EOS in BufferCardText.
pub(crate) fn walk_text(raw:&[u8],mut font:u8,mut colors:[u8;3],mut emit:impl FnMut(i32,i32,u8))->Result<i32,String> {
    let (mut at,mut x,mut y,mut widest,mut japanese,mut minimum)=(0,0i32,0i32,0i32,false,0u8);
    let byte=|at:&mut usize|->Result<u8,String>{let q=*raw.get(*at).ok_or("truncated menu text")?;*at+=1;Ok(q)};
    loop {
        let q=byte(&mut at)?;
        let code=match q {
            255=>return Ok(widest.max(x)),
            254=>{widest=widest.max(x);x=0;y+=if font==0{13}else{16};continue;},
            0xf9=>u16::from(byte(&mut at)?)|0x100,
            0xf8=>{
                let id=usize::from(byte(&mut at)?);
                let (_,w,h)=*firered_data::font::KEYPAD_ICON_SIZES.get(id).ok_or("invalid native keypad icon")?;
                for yy in 0..usize::from(h){for xx in 0..usize::from(w){
                    if let Some(value)=firered_data::font::keypad_icon_pixel(id,xx,yy){if value!=0{emit(x+xx as i32,y+yy as i32,value);}}
                }}x+=i32::from(w);continue;
            }
            0xfc=>{
                let control=byte(&mut at)?;
                let size=firered_data::text_codes::arg_count(control);
                let args=raw.get(at..at+size).ok_or("truncated native menu control")?;at+=size;
                match control {
                    1=>colors[1]=args[0]&15,2=>colors[0]=args[0]&15,3=>colors[2]=args[0]&15,
                    4=>colors=[args[1]&15,args[0]&15,args[2]&15],
                    5|7=>(),6=>font=args[0],
                    0x11=>x+=i32::from(args[0]),0x12=>x=i32::from(args[0]),
                    0x13=>x=x.max(i32::from(args[0])),0x14=>minimum=args[0],
                    0x15=>japanese=true,0x16=>japanese=false,
                    _=>return Err(format!("unconnected native card text control {control:#x}")),
                }continue;
            }
            0xf7|0xfd|0xfa|0xfb=>return Err(format!("unconnected native card text byte {q:#x}")),
            q=>u16::from(q),
        };
        let glyph=crate::native_field_text::glyph(font,code,japanese,colors).map_err(|e|format!("native menu glyph: {e:?}"))?;
        for yy in 0..usize::from(glyph.height){for xx in 0..usize::from(glyph.width){
            let index=(yy/8)*64+(xx/8)*32+(yy%8)*4+xx%8/2;
            let value=(glyph.pixels[index]>>((xx&1)*4))&15;
            if value!=0 {emit(x+xx as i32,y+yy as i32,value);}
        }}
        x+=i32::from(if minimum!=0{glyph.width.max(minimum)}else{glyph.width+u8::from(japanese&&font!=0)});
    }
}
