//! Original source encoded field strings, checked against complete ROM payloads.
include!(concat!(env!("OUT_DIR"), "/static_field_text_native.rs"));

#[inline]
fn lookup_bytes(table: &'static [(u64, u32, u32)], key: &str) -> Option<&'static [u8]> {
    let idx = table
        .binary_search_by_key(&crate::text_lines::fnv1a_64(key.as_bytes()), |&(kh, _, _)| kh)
        .ok()?;
    let &(_, bo, bl) = &table[idx];
    Some(&FIELD_TEXT_BYTE_BLOB[bo as usize..(bo + bl) as usize])
}

#[cfg(not(target_os = "none"))]
#[inline]
fn lookup_original_source(label: &str) -> Option<&'static str> {
    let idx = STATIC_ORIGINAL_SOURCES
        .binary_search_by_key(&crate::text_lines::fnv1a_64(label.as_bytes()), |&(kh, _, _)| kh)
        .ok()?;
    let &(_, vo, vl) = &STATIC_ORIGINAL_SOURCES[idx];
    Some(&FIELD_TEXT_STR_BLOB[vo as usize..(vo + vl) as usize])
}

pub struct Context {pub player:Vec<u8>,pub rival:Vec<u8>,pub strings:[Vec<u8>;3],pub female:bool}
/// Names/buffer values are encoded as literal characters, never reparsed as
/// source macros. Unknown characters fail; no invented question-mark glyph.
pub fn literal(value:&str)->Result<Vec<u8>,String> {
    let mut out=Vec::with_capacity(value.len()+1);
    let mut buf=[0u8;4];
    for ch in value.chars() {
        let s=ch.encode_utf8(&mut buf);
        out.extend_from_slice(lookup_bytes(STATIC_CHARMAP, s)
            .ok_or_else(||format!("unencoded native field literal {ch:?}"))?);
    }out.push(255);Ok(out)
}
pub fn source(label:&str)->Result<&'static [u8],String> {
    lookup_bytes(STATIC_TEMPLATES, label).ok_or_else(||format!("unqualified original field text {label}"))
}
/// Current built Studio source has precedence over original raw bytes when it
/// was actually edited. Comparing an encoding to raw would be wrong: old
/// extraction concatenated conditional branches for 1122 untouched labels.
#[cfg(not(target_os = "none"))]
fn select_current_source(label:&str,current:Option<&str>)->Result<Vec<u8>,String> {
    match (current,lookup_original_source(label)) {
        (Some(current),Some(original)) if current==original=>source(label).map(<[u8]>::to_vec),
        (Some(authored),_)=>authored_source(authored)
            .map_err(|error|format!("{label}: saved authored source: {error}")),
        (None,Some(_))=>Err(format!("removed built field text {label}")),
        (None,None)=>source(label).map(<[u8]>::to_vec), // raw-only original resource
    }
}
pub fn current_source(label:&str)->Result<Vec<u8>,String> {
    #[cfg(target_os = "none")]
    {
        if STATIC_GBA_CHANGED_LABELS
            .binary_search(&crate::text_lines::fnv1a_64(label.as_bytes()))
            .is_ok()
        {
            return match crate::text_lines::get(label) {
                Some(authored) => authored_source(authored)
                    .map_err(|error| format!("{label}: saved authored source: {error}")),
                None => Err(format!("removed built field text {label}")),
            };
        }
        return source(label).map(<[u8]>::to_vec);
    }
    #[cfg(not(target_os = "none"))]
    {
        select_current_source(label,crate::text_lines::get(label))
    }
}
fn placeholder(id:u8,ctx:&Context)->Result<&[u8],String> {
    Ok(match id {
        0=>return Err("unconnected gUnknownStringVar native buffer".into()),
        1=>&ctx.player,2..=4=>&ctx.strings[usize::from(id-2)],
        6 if ctx.rival.first()!=Some(&255)=>&ctx.rival,
        5=>source(if ctx.female {"gExpandedPlaceholder_Chan"}else {"gExpandedPlaceholder_Kun"})?,
        6=>source(if ctx.female {"gExpandedPlaceholder_Red"}else {"gExpandedPlaceholder_Green"})?,
        7=>source("gExpandedPlaceholder_Ruby")?,8=>source("gExpandedPlaceholder_Magma")?,
        9=>source("gExpandedPlaceholder_Aqua")?,10=>source("gExpandedPlaceholder_Maxie")?,
        11=>source("gExpandedPlaceholder_Archie")?,12=>source("gExpandedPlaceholder_Groudon")?,
        13=>source("gExpandedPlaceholder_Kyogre")?,_=>source("gExpandedPlaceholder_Empty")?,
    })
}
/// StringExpandPlaceholders' own FC parameter skipping is intentionally used;
/// it differs from RenderText's argument sizes. Recursive vars stay encoded.
pub fn expand(raw:&[u8],ctx:&Context)->Result<Vec<u8>,String> {
    fn append(raw:&[u8],ctx:&Context,out:&mut Vec<u8>,depth:usize)->Result<(),String> {
        if depth>1024 {return Err("recursive native field placeholder domain".into());}
        let mut i=0;loop {
            let byte=*raw.get(i).ok_or("unterminated native field source")?;i+=1;
            match byte {
                255=>return Ok(()),
                253=>{let id=*raw.get(i).ok_or("truncated native placeholder")?;i+=1;append(placeholder(id,ctx)?,ctx,out,depth+1)?;},
                252=>{
                    let code=*raw.get(i).ok_or("truncated native control")?;i+=1;out.extend([252,code]);
                    let n=match code {7|9|15|21|22|23|24=>0,4=>3,11=>2,_=>1};
                    out.extend_from_slice(raw.get(i..i+n).ok_or("truncated native control parameters")?);i+=n;
                },
                _=>out.push(byte),
            }
        }
    }
    let mut out=Vec::new();append(raw,ctx,&mut out,0)?;out.push(255);Ok(out)
}
pub fn line(label:&str,ctx:&Context)->Result<Vec<u8>,String> {expand(source(label)?,ctx)}


/// Encode an explicitly authored source string. Original labels use `source`
/// directly; literal names/buffers use `literal_buffer`, never this grammar.
/// Every token is exact charmap data. Unknown syntax is rejected, not skipped.
pub fn authored_source(value:&str)->Result<Vec<u8>,String> {
    let value=value.strip_suffix('$').unwrap_or(value);
    let mut out=Vec::new();let chars:Vec<char>=value.chars().collect();let mut i=0;
    while i<chars.len() {
        match chars[i] {
            '{'=>{
                let begin=i+1;let end=(begin..chars.len()).find(|&at|chars[at]=='}')
                    .ok_or("unterminated authored text token")?;
                let token:String=chars[begin..end].iter().collect();
                if token.trim().is_empty(){return Err("empty authored text token".into());}
                for part in token.split_whitespace() {
                    if let Some(bytes)=lookup_bytes(STATIC_CHARMAP, part){out.extend_from_slice(bytes);}
                    else {
                        let number=if part.starts_with("0x")||part.starts_with("0X") {
                            u8::from_str_radix(&part[2..],16).ok()
                        }else if part.bytes().all(|b|b.is_ascii_digit()) {part.parse::<u8>().ok()}
                        else {None};
                        out.push(number.ok_or_else(||format!("unknown/invalid authored token {part:?}"))?);
                    }
                }
                i=end+1;
            },
            '}'=>return Err("unmatched authored text closing brace".into()),
            '\\'=>{
                let next=*chars.get(i+1).ok_or("truncated authored escape")?;
                let key=format!("\\{next}");
                let mut lit_buf=[0u8;4];
                let literal=next.encode_utf8(&mut lit_buf);
                let bytes=lookup_bytes(STATIC_CHARMAP, &key).or_else(||
                    matches!(next,'\\'|'\''|'"').then(||lookup_bytes(STATIC_CHARMAP, literal)).flatten())
                    .ok_or_else(||format!("unknown authored escape {key:?}"))?;
                out.extend_from_slice(bytes);i+=2;
            },
            ch=>{
                let mut ch_buf=[0u8;4];
                let ch_s=ch.encode_utf8(&mut ch_buf);
                out.extend_from_slice(lookup_bytes(STATIC_CHARMAP, ch_s)
                    .ok_or_else(||format!("unencoded authored character {ch:?}"))?);i+=1;
            },
        }
    }
    out.push(255);validate_encoded_source(&out)?;Ok(out)
}

/// Literal buffers do not interpret `{PLAYER}`, source escapes or commands.
/// Their content is copied as glyph bytes; an embedded EOS/control cannot be
/// smuggled in through a Unicode-to-charmap conversion.
pub fn literal_buffer(value:&str)->Result<Vec<u8>,String> {
    let out=literal(value)?;
    if out[..out.len()-1].iter().any(|b|*b>=0xf7){
        return Err("literal field buffer contains a text control/terminator".into());
    }
    Ok(out)
}

/// Validate a complete encoded source before StringExpandPlaceholders or any
/// field task/window mutation. This is syntax only; the selected printer's
/// complete expanded glyph/resource closure is admitted separately.
pub fn validate_encoded_source(raw:&[u8])->Result<(),String> {validate_source(raw,false)}
/// RenderText input must already be completely expanded. Parameters that happen
/// to equal FD are data; only an actual placeholder opcode is rejected.
pub fn validate_expanded_source(raw:&[u8])->Result<(),String> {validate_source(raw,true)}
fn validate_source(raw:&[u8],expanded:bool)->Result<(),String> {
    let mut i=0;
    while let Some(&op)=raw.get(i) {
        i+=1;
        let arguments=match op {
            255=>return if i==raw.len(){Ok(())}else{Err("source data follows EOS".into())},
            0xfd if expanded=>return Err("unexpanded placeholder in field RenderText input".into()),
            0xfd|0xf8|0xf9=>1,
            0xfc=>{
                let code=*raw.get(i).ok_or("truncated source control")?;i+=1;
                match code {
                    1|2|3|5|6|8|12|13|14|17|18|19|20=>1,
                    4=>3,11|16=>2,7|9|10|15|21|22|23|24=>0,
                    _=>return Err(format!("unsupported source control {code:02x}")),
                }
            },
            _=>0,
        };
        i=i.checked_add(arguments).ok_or("source control size overflow")?;
        if i>raw.len(){return Err("truncated source control parameters".into());}
    }
    Err("encoded source lacks EOS".into())
}

#[cfg(test)]
mod strict_authored_source_tests {
    use super::*;
    #[test]
    fn authored_control_source_and_literal_buffers_have_distinct_semantics() {
        assert_eq!(authored_source("A{PAUSE_UNTIL_PRESS}B$").unwrap(),
            [literal("A").unwrap()[0],0xfc,9,literal("B").unwrap()[0],255]);
        assert_eq!(authored_source("{COLOR RED}A\\nB").unwrap(),
            [0xfc,1,4,literal("A").unwrap()[0],254,literal("B").unwrap()[0],255]);
        assert!(literal_buffer("{PLAYER}").is_err());
        assert!(literal_buffer("$").is_err());
    }
    #[test]
    fn authored_errors_are_complete_before_admission() {
        for source in ["{NO_SUCH_TOKEN}","{PAUSE 256}","{PAUSE}","{COLOR}",
            "{PLAY_SE 1}","A$B","{PLAYER","}","\\q","🙂"] {
            assert!(authored_source(source).is_err(),"{source:?}");
        }
        for raw in [&[255,187][..],&[252,8][..],&[253][..],&[187][..]] {
            assert!(validate_encoded_source(raw).is_err(),"{raw:?}");
        }
    }
    #[test]
    fn saved_authored_override_is_not_hidden_by_a_matching_original_label() {
        const LABEL:&str="PalletTown_RivalsHouse_Text_ThereYouGoAllDone";
        assert_eq!(current_source(LABEL).unwrap(),source(LABEL).unwrap());
        assert_eq!(select_current_source(LABEL,Some("SAVED OVERRIDE!$")).unwrap(),
            authored_source("SAVED OVERRIDE!$").unwrap());
        assert!(select_current_source(LABEL,Some("{UNKNOWN_OVERRIDE}")).is_err());
        assert!(select_current_source(LABEL,None).is_err());
        assert_eq!(select_current_source("Studio_New_Label",Some("NEW!$")).unwrap(),
            authored_source("NEW!$").unwrap());
    }
    #[test]
    fn raw_original_labels_are_not_reencoded_from_legacy_decoded_text() {
        let raw=source("PalletTown_RivalsHouse_Text_ThereYouGoAllDone").unwrap();
        assert_eq!(&raw[..3],&[252,6,2]); // actual qualified template FONT_NORMAL
        let old=crate::text_lines::line("PalletTown_RivalsHouse_Text_ThereYouGoAllDone").unwrap();
        assert_ne!(authored_source(old).unwrap(),raw); // old conditional extraction differs
    }
}

/// ConvertIntToDecimalStringN with STR_CONV_MODE_LEFT_ALIGN and native EOS.
pub fn left_aligned_decimal(value: u32, n: u8) -> Vec<u8> {
    // Original s32 argument/u16 digit cast, rather than a Unicode formatter.
    let mut value = value as i32;
    let mut power = 10i32.pow(u32::from(n - 1));
    let mut writing = false;
    let mut out = Vec::new();
    while power > 0 {
        let digit = (value / power) as u16;
        value = value.wrapping_sub(power.wrapping_mul(i32::from(digit)));
        if writing || digit != 0 || power == 1 {
            writing = true;
            out.push(if digit <= 9 { 0xa1 + digit as u8 } else { 0xac });
        }
        power /= 10;
    }
    out.push(0xff);
    out
}
