//! Saved RAM bytecode in the field's existing primary ScriptRun. The bank is
//! decoded by byte offset; standard calls keep using the compiled script stack
//! and the same native text, movement and sound owners.
use super::*;
use firered_data::ram_script_native::{self as raw, Command, VirtualAddress};

#[derive(Clone,Debug)]
enum Address { Ram(usize), Compiled(String,usize) }

pub(super) enum ScriptCursor<'a> { Ram(usize), Compiled(&'a str, usize) }

#[derive(Clone,Debug,Default)]
pub(super) struct RamExecution {
    pub active: bool,
    pub pc: Option<usize>,
    stack: Vec<Address>,
    return_address: Option<Address>,
    virtual_address: VirtualAddress,
    comparison: u8,
}

impl ScriptRun {
    /// Borrow the actual next opcode or one saved caller, without unwinding.
    pub(super) fn script_cursor(&self, caller: bool) -> Option<ScriptCursor<'_>> {
        if caller && self.ram.active {
            return self.ram.stack.last().map(|address| match address {
                Address::Ram(pc) => ScriptCursor::Ram(*pc),
                Address::Compiled(label, pc) => ScriptCursor::Compiled(label, *pc),
            });
        }
        if !caller {
            if let Some(pc) = self.ram.pc { return Some(ScriptCursor::Ram(pc)); }
        }
        let index = self.frames.len().checked_sub(if caller { 2 } else { 1 })?;
        self.frames.get(index).map(|(label, pc)| ScriptCursor::Compiled(label, *pc))
    }
    pub(super) fn return_depth(&self)->usize {
        if self.ram.active {self.ram.stack.len()+1}else{self.frames.len()}
    }
    pub(super) fn ram_snapshot(&self)->Option<serde_json::Value> {
        if !self.ram.active {return None;}
        let address=|address:&Address| match address {
            Address::Ram(pc)=>serde_json::json!({"bank":"ram","pc":pc}),
            Address::Compiled(label,pc)=>serde_json::json!({"bank":"compiled","label":label,"pc":pc}),
        };
        Some(serde_json::json!({"pc":self.ram.pc,"comparison":self.ram.comparison,
            "stack":self.ram.stack.iter().map(address).collect::<Vec<_>>(),
            "returnram":self.ram.return_address.as_ref().map(address)}))
    }
    fn jump_address(&mut self,address:Address) {
        self.frames.clear();self.ram.pc=None;
        match address {
            Address::Ram(pc)=>self.ram.pc=Some(pc),
            Address::Compiled(label,pc)=>self.frames.push((label,pc)),
        }
    }
    pub(super) fn call_compiled(&mut self,label:String)->Result<(),String> {
        if !self.ram.active {self.frames.push((label,0));return Ok(());}
        if self.ram.stack.len()>=19 {return Err("native ScriptPush return stack overflow".into());}
        let caller=if let Some(pc)=self.ram.pc {Address::Ram(pc)} else {
            let (label,pc)=self.frames.last().cloned().ok_or("missing native compiled call cursor")?;
            Address::Compiled(label,pc)
        };
        self.ram.stack.push(caller);self.jump_address(Address::Compiled(label,0));Ok(())
    }
    pub(super) fn script_return(&mut self)->ScriptFlow {
        if self.ram.active {
            if let Some(address)=self.ram.stack.pop() {self.jump_address(address);ScriptFlow::Continue}
            else {self.frames.clear();self.ram.pc=None;ScriptFlow::Done}
        } else {
            self.frames.pop();
            if self.frames.is_empty() {ScriptFlow::Done}else{ScriptFlow::Continue}
        }
    }
}

const STD_ITEM_SERVICES: &[&str] = &[
    "additem","bufferitemnameplural","bufferstdstring","call","call_if_eq",
    "checkitemtype","copyvar","end","goto_if_eq","message","msgbox",
    "playfanfare","return","setvar","textcolor","waitfanfare","waitmessage",
];

fn standard_stack_depth(label:&str,visiting:&mut std::collections::HashSet<String>)->Result<usize,String> {
    if !visiting.insert(label.into()) {return Err(format!("recursive native standard closure {label}"));}
    let body=firered_data::object_scripts::statements("Std_ObtainItem",label)
        .ok_or_else(||format!("missing native standard block {label}"))?;
    let mut depth=0;
    for row in body {
        if row.cmd=="msgbox" {depth=depth.max(1);}
        if row.cmd=="call" || row.cmd.starts_with("call_if_") || row.cmd=="goto" || row.cmd.starts_with("goto_if_") {
            let target=row.args.last().ok_or("missing standard branch target")?;
            let child=standard_stack_depth(target,visiting)?;
            depth=depth.max(child+usize::from(row.cmd.starts_with("call")));
        }
    }
    visiting.remove(label);Ok(depth)
}

impl FireRedGame {
    pub(super) fn native_wonder_card_interaction_plan(&self,script:&firered_data::object_scripts::Script)->native_script_entry_game::FieldPlan {
        use native_script_entry_game::FieldPlan;
        let mut errors=Vec::new();
        if !script.runnable {errors.push("compiled Wonder Card caller is not runnable".into());}
        for row in script.stmts.values().flatten() {
            match row.cmd {
                "trywondercardscript"|"goto_if_questlog"|"release"|"releaseall"|"end"|"return"=>{},
                "special" if row.args.first()==Some(&"QuestLog_CutRecording")=>{},
                "msgbox"=>{
                    let text=row.args.first().ok_or("missing caller message")
                        .map_err(str::to_string).and_then(|label|firered_data::field_text_native::line(label,&self.native_field_text_context()?))
                        .and_then(|text|native_script_entry_game::supports_raw(&text));
                    if let Err(error)=text {errors.push(error);}
                },
                command=>errors.push(format!("unconnected native Wonder Card caller service {command}")),
            }
        }
        // A NULL GetSavedRamScriptIfValid follows the original static
        // thank-you branch. Invalid/absent RAM is never executed or repaired.
        if self.saved_wonder_card_valid() {
            if let Err(error)=self.admit_saved_wonder_card() {errors.push(error);}
        }
        if errors.is_empty() {FieldPlan::Native}else{FieldPlan::Legacy(errors)}
    }

    pub(super) fn saved_wonder_card_valid(&self) -> bool {
        self.mystery_gift.as_ref().zip(self.ram_script.as_ref())
            .is_some_and(|(gift,ram)|gift.validate_saved_wonder_card(ram))
    }

    /// Admit all reachable bytecode, pointer targets, native text resources and
    /// standard callees before the first variable, flag or bag mutation.
    fn admit_saved_wonder_card(&self) -> Result<(),String> {
        if !self.saved_wonder_card_valid() {return Err("invalid saved Wonder Card/RAM script".into());}
        Self::admit_mystery_gift_ram(self.ram_script.as_ref().unwrap(),&self.native_field_text_context()?)
    }

    pub(crate) fn admit_mystery_gift_ram(bank:&firered_data::ram_script_native::RamScript1004,
        text_context:&firered_data::field_text_native::Context)->Result<(),String>
    {
        Self::admit_mystery_gift_ram_at(bank,text_context,0)
    }

    fn admit_mystery_gift_ram_at(bank:&firered_data::ram_script_native::RamScript1004,
        text_context:&firered_data::field_text_native::Context,initial_depth:usize)->Result<(),String>
    {
        if !bank.validate() {return Err("invalid native RAM script checksum or no-object header".into());}
        let program=bank.program();
        let flow=program.admit().map_err(|e|format!("RAM admission: {e:?}"))?;
        if initial_depth+flow.max_return_depth>19 {return Err("native ScriptPush entry/RAM stack exceeds 19".into());}
        for &(id,depth) in &flow.standard_call_depths {
            if id!=0 {return Err(format!("unconnected RAM standard script {id}"));}
            let standard_depth=1+standard_stack_depth("Std_ObtainItem",&mut Default::default())?;
            if initial_depth+depth+standard_depth>19 {
                return Err("native ScriptPush standard call stack would exceed 19 before reward".into());
            }
        }
        for id in flow.standard_scripts {
            if id!=0 {return Err(format!("unconnected RAM standard script {id}"));}
            let mut pending=vec!["Std_ObtainItem".to_string()];
            let mut seen=std::collections::HashSet::new();
            while let Some(label)=pending.pop() {
                if !seen.insert(label.clone()) {continue;}
                let body=firered_data::object_scripts::statements("Std_ObtainItem",&label)
                    .ok_or_else(||format!("missing native standard block {label}"))?;
                for row in body {
                    if !STD_ITEM_SERVICES.contains(&row.cmd) {return Err(format!("unconnected standard service {}",row.cmd));}
                    if row.cmd=="call" || row.cmd.starts_with("call_if_") || row.cmd=="goto" || row.cmd.starts_with("goto_if_") {
                        pending.push(row.args.last().ok_or("missing standard branch target")?.to_string());
                    }
                    if matches!(row.cmd,"message"|"msgbox") {
                        let source=firered_data::field_text_native::source(row.args[0])?;
                        // Item/pocket buffers are produced by these same
                        // admitted standard commands before the messages.
                        let context=firered_data::field_text_native::Context {
                            player:text_context.player.clone(),rival:text_context.rival.clone(),
                            strings:[vec![255],vec![255],vec![255]],female:text_context.female,
                        };
                        let expanded=firered_data::field_text_native::expand(source,&context)?;
                        native_script_entry_game::supports_raw(&expanded)?;
                    }
                }
            }
        }
        // Decode the service set independently of CFG pointer analysis; text
        // offsets come from each reachable relocation state, not linear order.
        for pc in flow.instruction_offsets {
            let instruction=program.decode(pc).map_err(|e|format!("RAM decode: {e:?}"))?;
            if matches!(instruction.command,Command::VBufferMessage(_)|Command::VBufferString{..}) {
                return Err("unconnected native RAM buffer producer".into());
            }
        }
        for offset in flow.text_offsets {
            let source=program.text_at(offset).map_err(|e|format!("RAM text: {e:?}"))?;
            let expanded=firered_data::field_text_native::expand(source,text_context)?;
            native_script_entry_game::supports_raw(&expanded)?;
        }
        Ok(())
    }

    pub(super) fn enter_saved_wonder_card(&mut self,run:&mut ScriptRun)->ScriptFlow {
        // GetSavedRamScriptIfValid returning NULL continues its caller.
        if !self.saved_wonder_card_valid() {return ScriptFlow::Continue;}
        let initial_depth=if run.ram.active {run.ram.stack.len()}else{run.frames.len().saturating_sub(1)};
        let admitted=self.native_field_text_context().and_then(|context|
            Self::admit_mystery_gift_ram_at(self.ram_script.as_ref().unwrap(),&context,initial_depth));
        if let Err(error)=admitted {self.native_script_fault(error);return ScriptFlow::Done;}
        let return_address=run.frames.last().cloned().map(|(label,pc)|Address::Compiled(label,pc));
        if !run.ram.active {
            run.ram.stack=run.frames.iter().take(initial_depth)
                .cloned().map(|(label,pc)|Address::Compiled(label,pc)).collect();
            run.ram.active=true;
        }
        run.ram.pc=Some(0);run.ram.return_address=return_address;
        run.frames.clear();
        if run.engine!=ScriptEngine::Native {
            run.engine=ScriptEngine::Native;self.native_script_setup();
        }
        ScriptFlow::Continue
    }

    fn ram_flag_name(id:u16)->String {
        let mut singleton=firered_data::flags::FlagSet::new();
        singleton.set_num(id);
        singleton.saved_names().into_iter().next().unwrap_or_else(||format!("0x{id:X}"))
    }

    fn ram_var_get(&self,operand:u16)->u16 {
        if (0x4000..0x4100).contains(&operand) || (0x8000..=0x8014).contains(&operand) {
            self.vars.get(&format!("VAR_0x{operand:04X}"))
        } else {operand}
    }

    pub(super) fn step_ram_script(&mut self,run:&mut ScriptRun)->ScriptFlow {
        match self.execute_ram_script(run) {
            Ok(flow)=>flow,
            Err(error)=>{self.native_script_fault(error);ScriptFlow::Done},
        }
    }

    fn execute_ram_script(&mut self,run:&mut ScriptRun)->Result<ScriptFlow,String> {
        let pc=run.ram.pc.ok_or("RAM cursor absent")?;
        let instruction=self.ram_script.as_ref().ok_or("saved RAM bank absent")?
            .program().decode(pc).map_err(|e|format!("RAM pc {pc:#x}: {e:?}"))?;
        run.ram.pc=Some(instruction.next);
        let flow=match instruction.command {
            Command::End=>ScriptFlow::Done,
            Command::EndRam=>{if let Some(bank)=&mut self.ram_script {bank.clear();}ScriptFlow::Done},
            Command::ReturnRam=>{
                // returnram is a jump; it neither pops nor replaces the normal
                // mixed compiled/RAM return stack, nor consumes its own pointer.
                let address=run.ram.return_address.clone().ok_or("returnram without saved RAM return address")?;
                run.jump_address(address);ScriptFlow::Continue
            },
            Command::Return=>run.script_return(),
            Command::CallStd(id)=>{
                if id!=0 {return Err(format!("unconnected RAM callstd {id}"));}
                run.call_compiled("Std_ObtainItem".into())?;ScriptFlow::Continue
            },
            Command::SetOrCopyVar{destination,source}=>{
                self.vars.set(&format!("VAR_0x{destination:04X}"),self.ram_var_get(source));ScriptFlow::Continue
            },
            Command::CompareVarToValue{variable,value}=>{
                run.ram.comparison=match self.ram_var_get(variable).cmp(&value) {
                    std::cmp::Ordering::Less=>0,std::cmp::Ordering::Equal=>1,std::cmp::Ordering::Greater=>2,
                };ScriptFlow::Continue
            },
            Command::SetFlag(id)=>{
                self.set_flag(&Self::ram_flag_name(id));ScriptFlow::Continue
            },
            Command::CheckFlag(id)=>{
                run.ram.comparison=u8::from(self.has_flag(&Self::ram_flag_name(id)));ScriptFlow::Continue
            },
            Command::CheckItemSpace{item,quantity} | Command::CheckItem{item,quantity}=>{
                let name=self.item_token(&self.ram_var_get(item).to_string());
                let amount=u16::from(self.ram_var_get(quantity) as u8);
                let result=if matches!(instruction.command,Command::CheckItemSpace{..}) {
                    self.bag.can_add_with_items(&self.items,&name,amount)
                } else {self.bag.count(&name)>=amount};
                self.vars.set("VAR_RESULT",u16::from(result));ScriptFlow::Continue
            },
            Command::SetVAddress(address)=>{run.ram.virtual_address.set(address,pc);ScriptFlow::Continue},
            Command::VGoto(address)|Command::VCall(address)=>{
                let target=run.ram.virtual_address.resolve(address,995).map_err(|e|format!("RAM branch: {e:?}"))?;
                if matches!(instruction.command,Command::VCall(_)) {if run.ram.stack.len()>=19 {return Err("native ScriptPush return stack overflow".into());}
                    run.ram.stack.push(Address::Ram(instruction.next));}
                run.ram.pc=Some(target);ScriptFlow::Continue
            },
            Command::VGotoIf{condition,target}|Command::VCallIf{condition,target}=>{
                if raw::condition_matches(condition,run.ram.comparison).map_err(|e|format!("RAM condition: {e:?}"))? {
                    let target=run.ram.virtual_address.resolve(target,995).map_err(|e|format!("RAM branch: {e:?}"))?;
                    if matches!(instruction.command,Command::VCallIf{..}) {if run.ram.stack.len()>=19 {return Err("native ScriptPush return stack overflow".into());}
                    run.ram.stack.push(Address::Ram(instruction.next));}
                    run.ram.pc=Some(target);
                }ScriptFlow::Continue
            },
            Command::VMessage(address)=>{
                // ShowFieldMessage checks the existing box before expansion.
                if self.native_field_message.hidden() {
                    let offset=run.ram.virtual_address.resolve(address,995).map_err(|e|format!("RAM message: {e:?}"))?;
                    let program=self.ram_script.as_ref().unwrap().program();
                    let source=program.text_at(offset).map_err(|e|format!("RAM text: {e:?}"))?;
                    let expanded=firered_data::field_text_native::expand(source,&self.native_field_text_context()?)?;
                    self.native_show_field_message(expanded,false)?;
                }ScriptFlow::Continue
            },
            Command::FacePlayer=>self.execute_script_statement(run,"faceplayer",&[],None,&|_|false),
            Command::Lock=>self.execute_script_statement(run,"lock",&[],None,&|_|false),
            Command::Release=>self.execute_script_statement(run,"release",&[],None,&|_|false),
            Command::WaitMessage=>self.execute_script_statement(run,"waitmessage",&[],None,&|_|false),
            Command::WaitButtonPress=>self.execute_script_statement(run,"waitbuttonpress",&[],None,&|_|false),
            Command::VBufferMessage(_)|Command::VBufferString{..}=>return Err("unadmitted RAM buffer command".into()),
        };
        Ok(flow)
    }
}
#[cfg(test)] #[path = "../mystery_gift_game_tests.rs"]
mod primary_ram_stack_tests;
