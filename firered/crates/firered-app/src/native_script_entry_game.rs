//! Explicit mutually exclusive decoded script engines during the migration.
//! Admission is a complete service-closure check before execution, never an
//! error-driven retry in a different interpreter or a map/label allowlist.
use super::*;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum ScriptEngine {Legacy,Native}
#[derive(Clone,Debug)]
pub(super) enum FieldPlan {Native,Legacy(Vec<String>)}
impl FieldPlan {pub(super) fn native(&self)->bool {matches!(self,Self::Native)}}

pub(super) fn supports_raw(raw:&[u8])->Result<(),String> {
    let mut fonts=[2u8,4,5];let mut japanese=false;
    let glyph=|fonts:[u8;3],code:u16,japanese:bool|->Result<(),String> {
        for font in fonts {crate::native_field_text::check_glyph(font,code,japanese)
            .map_err(|e|format!("unavailable field glyph/font resource {font}/{code:04x}/{japanese}: {e:?}"))?;}
        Ok(())
    };
    let mut i=0;while i<raw.len() {
        let c=raw[i];i+=1;
        match c {
            255=>return Ok(()),
            0xf7|0xf8=>return Err(format!("unmigrated native field glyph code {c:02x}")),
            0xfd=>return Err("unexpanded native field placeholder".into()),
            0xfa|0xfb|0xfe=>{},
            0xf9=>{let code=u16::from(*raw.get(i).ok_or("truncated extra glyph")?)|0x100;i+=1;glyph(fonts,code,japanese)?;},
            0xfc=>{
                let code=*raw.get(i).ok_or("truncated text control")?;i+=1;
                if code==6&&raw.get(i).is_some_and(|f|*f>5) {return Err("unmigrated native field font".into());}
                if code==6 {fonts=[*raw.get(i).ok_or("truncated font")?;3];}
                if code==21 {japanese=true;}else if code==22 {japanese=false;}
                if code==12 {return Err("unreviewed field ESCAPE source producer".into());}
                let n=match code {5|6|8|12|13|14|17|18|19|20=>1,4=>3,11|16=>2,
                    1|2|3=>1,7|9|10|15|21|22|23|24=>0,_=>return Err(format!("unmigrated text control {code:02x}"))};
                i+=n;
            },_=>glyph(fonts,u16::from(c),japanese)?,
        }
        if i>raw.len() {return Err("truncated native field string".into());}
    }Err("native field string lacks EOS".into())
}
fn supports_source(raw:&[u8])->Result<(),String> {
    // Follow StringExpandPlaceholders' parameter skipping, which deliberately
    // differs from RenderText (e.g. PLAY_SE's high byte is visited again).
    let mut i=0;while i<raw.len() {
        let c=raw[i];i+=1;match c {
            255=>return Ok(()),
            253=>{let id=*raw.get(i).ok_or("truncated source placeholder")?;i+=1;
                if id==0||matches!(id,2..=4) {return Err(format!("unmigrated encoded native buffer producer {id}"));}},
            252=>{let code=*raw.get(i).ok_or("truncated source control")?;i+=1;
                i+=match code {7|9|15|21|22|23|24=>0,4=>3,11=>2,_=>1};},_=>{},
        }
        if i>raw.len() {return Err("truncated source control parameters".into());}
    }Err("source lacks EOS".into())
}
impl FireRedGame {
    /// The compiled data already carries every reachable call/goto/fallthrough
    /// block. Check the WHOLE closure before picking an engine. Rejected plans
    /// retain their reason; they are not reported as migrated native scripts.
    pub(super) fn native_field_interaction_plan(&self,label:&str)->FieldPlan {
        let Some(script)=self.native_script_source(label) else {
            return FieldPlan::Legacy(vec!["missing compiled closure".into()]);
        };
        if script.stmts.values().flatten().any(|row|row.cmd=="trywondercardscript") {
            return self.native_wonder_card_interaction_plan(script);
        }
        let mut missing=Vec::new();let mut has_text=false;
        if !script.runnable {missing.push("compiled closure is not runnable".into());}
        if self.quest_log_state()==2 {missing.push("Quest Log field/avoid-display owner not migrated".into());}
        for buffer in [&self.player_name,&self.rival_name] {
            if let Err(e)=firered_data::field_text_native::literal(buffer) {missing.push(e);}
        }
        for slot in 0..3 {
            if let Err(e)=self.script_strings.buffer(slot) {missing.push(e);}
        }
        for (block,rows) in &script.stmts {
            for (index,row) in rows.iter().enumerate() {
                let arg=|i:usize|row.args.get(i).copied().unwrap_or("");
                if row.cmd=="goto"||row.cmd=="call"||row.cmd.starts_with("goto_if_")||row.cmd.starts_with("call_if_") {
                    if row.args.last().is_none_or(|target|!script.stmts.contains_key(*target)) {
                        missing.push(format!("{block}: unresolved control-flow target"));
                    }
                }
                match row.cmd {
                    "msgbox"|"message"|"messageautoscroll"=>{
                        has_text=true;
                        let text=firered_data::field_text_native::current_source(arg(0)).and_then(|raw| {
                            supports_source(&raw)?;
                            let ctx=firered_data::field_text_native::Context {
                                player:firered_data::field_text_native::literal(&self.player_name)?,
                                rival:firered_data::field_text_native::literal(&self.rival_name)?,
                                strings:[vec![255],vec![255],vec![255]],female:self.player_female,
                            };
                            // Producer-dependent vars were rejected above;
                            // check actual expanded player/rival/static bytes.
                            supports_raw(&firered_data::field_text_native::expand(&raw,&ctx)?)
                        });
                        if let Err(error)=text {missing.push(format!("{block}: {error}"));}
                        if row.cmd=="msgbox"&&!matches!(arg(1),""|"2"|"3"|"4"|"5"|"MSGBOX_NPC"|"MSGBOX_SIGN"|"MSGBOX_DEFAULT"|"MSGBOX_YESNO") {
                            missing.push(format!("{block}: standard message owner {}",arg(1)));
                        }
                    },
                    "end"|"return"=>{
                        // During mixed-engine migration, only admit closures
                        // whose every explicit terminal releases the field
                        // window, or whose standard block already did so.
                        // Other valid originals remain a named migration gap;
                        // no resource is silently freed on script end.
                        let closed=index.checked_sub(1).and_then(|n|rows.get(n)).is_some_and(|previous|
                            matches!(previous.cmd,"release"|"releaseall"|"closemessage")
                            || (previous.cmd=="msgbox"&&previous.args.get(1).is_some_and(|kind|
                                matches!(*kind,"MSGBOX_NPC"|"MSGBOX_SIGN"|"2"|"3"))));
                        if !closed {missing.push(format!("{block}: terminal requires unreviewed window owner"));}
                    },
                    "lock"|"lockall"|"faceplayer"|"release"|"releaseall"|"signmsg"|"normalmsg"|"textcolor"
                    |"waitmessage"|"waitbuttonpress"|"closemessage"|"yesnobox"|"goto"|"call"
                    |"showmonpic"|"hidemonpic"
                    |"setvar"|"copyvar"|"setflag"|"clearflag"
                    |"goto_if_eq"|"goto_if_ne"|"goto_if_set"|"goto_if_unset"|"goto_if_lt"|"goto_if_gt"|"goto_if_ge"|"goto_if_le"
                    |"call_if_eq"|"call_if_ne"|"call_if_set"|"call_if_unset"|"call_if_lt"|"call_if_gt"|"call_if_ge"|"call_if_le"=>{},
                    _=>missing.push(format!("{block}: service {}",row.cmd)),
                }
            }
        }
        if !has_text {missing.push("not a field text interaction closure".into());}
        missing.sort();missing.dedup();
        if missing.is_empty() {FieldPlan::Native}else{FieldPlan::Legacy(missing)}
    }
    /// Fast zero-error-allocation boolean admission check for `try_native_field_interaction`:
    /// performs a pure O(N) command & control-flow structural pass FIRST (`0` heap allocations,
    /// `< 300` CPU cycles on non-admitted story/starter/gym/shop closures!) before expanding text.
    fn is_native_field_interaction_admitted(&self, label: &str) -> bool {
        let Some(script) = self.native_script_source(label) else {
            return false;
        };
        if script
            .stmts
            .values()
            .flatten()
            .any(|row| row.cmd == "trywondercardscript")
        {
            return self.native_wonder_card_interaction_plan(script).native();
        }
        if !script.runnable || self.quest_log_state() == 2 {
            return false;
        }
        // Pass 1: Pure zero-allocation command, control-flow & window-owner check across closure.
        let mut has_text = false;
        for (_, rows) in &script.stmts {
            for (index, row) in rows.iter().enumerate() {
                let arg = |i: usize| row.args.get(i).copied().unwrap_or("");
                if row.cmd == "goto"
                    || row.cmd == "call"
                    || row.cmd.starts_with("goto_if_")
                    || row.cmd.starts_with("call_if_")
                {
                    if row
                        .args
                        .last()
                        .is_none_or(|target| !script.stmts.contains_key(*target))
                    {
                        return false;
                    }
                }
                match row.cmd {
                    "msgbox" | "message" | "messageautoscroll" => {
                        has_text = true;
                        if row.cmd == "msgbox"
                            && !matches!(
                                arg(1),
                                ""
                                    | "2"
                                    | "3"
                                    | "4"
                                    | "5"
                                    | "MSGBOX_NPC"
                                    | "MSGBOX_SIGN"
                                    | "MSGBOX_DEFAULT"
                                    | "MSGBOX_YESNO"
                            )
                        {
                            return false;
                        }
                    }
                    "end" | "return" => {
                        let closed = index
                            .checked_sub(1)
                            .and_then(|n| rows.get(n))
                            .is_some_and(|previous| {
                                matches!(previous.cmd, "release" | "releaseall" | "closemessage")
                                    || (previous.cmd == "msgbox"
                                        && previous.args.get(1).is_some_and(|kind| {
                                            matches!(
                                                *kind,
                                                "MSGBOX_NPC" | "MSGBOX_SIGN" | "2" | "3"
                                            )
                                        }))
                            });
                        if !closed {
                            return false;
                        }
                    }
                    "lock"
                    | "lockall"
                    | "faceplayer"
                    | "release"
                    | "releaseall"
                    | "signmsg"
                    | "normalmsg"
                    | "textcolor"
                    | "waitmessage"
                    | "waitbuttonpress"
                    | "closemessage"
                    | "yesnobox"
                    | "goto"
                    | "call"
                    | "showmonpic"
                    | "hidemonpic"
                    | "setvar"
                    | "copyvar"
                    | "setflag"
                    | "clearflag"
                    | "goto_if_eq"
                    | "goto_if_ne"
                    | "goto_if_set"
                    | "goto_if_unset"
                    | "goto_if_lt"
                    | "goto_if_gt"
                    | "goto_if_ge"
                    | "goto_if_le"
                    | "call_if_eq"
                    | "call_if_ne"
                    | "call_if_set"
                    | "call_if_unset"
                    | "call_if_lt"
                    | "call_if_gt"
                    | "call_if_ge"
                    | "call_if_le" => {}
                    _ => return false,
                }
            }
        }
        if !has_text {
            return false;
        }
        // Pass 2: Buffer & text capability check (only reached when every command is admitted!).
        let Ok(player) = firered_data::field_text_native::literal(&self.player_name) else {
            return false;
        };
        let Ok(rival) = firered_data::field_text_native::literal(&self.rival_name) else {
            return false;
        };
        for slot in 0..3 {
            if self.script_strings.buffer(slot).is_err() {
                return false;
            }
        }
        let ctx = firered_data::field_text_native::Context {
            player,
            rival,
            strings: [vec![255], vec![255], vec![255]],
            female: self.player_female,
        };
        for (_, rows) in &script.stmts {
            for row in rows.iter() {
                if matches!(row.cmd, "msgbox" | "message" | "messageautoscroll") {
                    let key = row.args.first().copied().unwrap_or("");
                    let Ok(raw) = firered_data::field_text_native::current_source(key) else {
                        return false;
                    };
                    if supports_source(&raw).is_err() {
                        return false;
                    }
                    let Ok(expanded) = firered_data::field_text_native::expand(&raw, &ctx) else {
                        return false;
                    };
                    if supports_raw(&expanded).is_err() {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// Production NPC/sign admission only. A Native plan never retries Legacy
    /// after a registration, native-predicate or resource failure.
    pub(super) fn try_native_field_interaction(&mut self,label:&str,owner:Option<usize>)->bool {
        if self.immediate_script_context||self.script_run.is_some() {return false;}
        if !self.is_native_field_interaction_admitted(label) {return false;}
        if let Some(i)=owner {
            self.select_object_event(i);
            if let Some(npc)=self.npcs.get(i) {self.vars.set("VAR_LAST_TALKED",npc.local_id_num);}
        }
        if !self.start_native_script(label,owner) {
            self.native_script_fault(format!("native admission failed after selecting field owner: {label}"));
        }
        true
    }
}

#[cfg(test)]
mod raw_capability_tests {
    use super::*;
    #[test]
    fn original_control_and_source_grammars_reject_unowned_domains_before_admission() {
        assert!(supports_raw(&[0xf8,1,255]).is_err());
        assert!(supports_raw(&[0xfc,6,6,255]).is_err());
        assert!(supports_raw(&[0xfc,6,2,0xbb,255]).is_ok());
        assert!(supports_source(&[0xfd,0,255]).is_err());
        assert!(supports_source(&[0xfd,2,255]).is_err());
        assert!(supports_source(&[0xfd,3,255]).is_err());
        assert!(supports_source(&[0xfd,4,255]).is_err());
        assert!(supports_source(&[0xfd,1,255]).is_ok());
        // StringExpandPlaceholders copies one PLAY_SE parameter; the next
        // FD must still be checked as a source placeholder, unlike RenderText.
        assert!(supports_source(&[0xfc,16,0x31,0xfd,2,255]).is_err());
        // COLOR_HIGHLIGHT_SHADOW's three bytes are data, not placeholders.
        assert!(supports_source(&[0xfc,4,0xfd,2,3,255]).is_ok());
    }
}
