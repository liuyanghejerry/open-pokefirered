//! Game-owned original field window0 and Task_DrawFieldMessageBox80.
//! One task pool, one raw printer and one live DMA source for both script engines.
use super::*;
use crate::{field_tasks::Function,mail_message::{MailMessage,Sound}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(u8)]
pub(super) enum BoxType {Hidden=0,Normal=2,AutoScroll=3}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Frame {Dialogue,Signpost,QuestLog}
/// Resource callback handoff, not an emulated raw register or printer state.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum CallbackScope {Overworld,DoubleBattle}
pub(super) struct YesNoWindow {cpu:firered_data::TextWindow,visible:Option<firered_data::TextWindow>,
    shown:bool,visible_shown:bool,pending:bool,cursor:usize}
pub(super) struct FieldMessageBox {
    pub box_type:BoxType,
    callback_scope:CallbackScope,
    pub(super) script_owner:Option<ScriptEngine>,
    pub(super) source:Option<String>,
    yes_no_resume:Option<ScriptEngine>,
    yes_no:Option<YesNoWindow>,
    #[cfg(test)] pub(super) trace:bool,
    #[cfg(test)] pub(super) observations:Vec<serde_json::Value>,
    #[cfg(test)] printer_runs:u32,
    #[cfg(test)] registrations:u32,
    #[cfg(test)] expands:u32,
    printer:Option<MailMessage>,
    input:InputState,
    repeated_input:u16,
    // These retained text flags survive freeing windows and closing messages.
    // InitFieldMessageBox, not FreeAllWindowBuffers, resets them on field load.
    text_flags:crate::mail_message::TextFlags,
    cpu_frame:Option<Frame>,
    map_pending:bool,
    visible_frame:Option<Frame>,
    cpu_gfx:Option<Frame>,
    gfx_pending:bool,
    visible_gfx:Option<Frame>,
    visible_epoch:u64,
}
impl Default for FieldMessageBox {
    fn default()->Self {Self{box_type:BoxType::Hidden,callback_scope:CallbackScope::Overworld,script_owner:None,source:None,yes_no_resume:None,yes_no:None,printer:None,input:InputState::new(),
        repeated_input:0,
        #[cfg(test)] trace:false, #[cfg(test)] observations:Vec::new(),
        #[cfg(test)] printer_runs:0, #[cfg(test)] registrations:0, #[cfg(test)] expands:0,
        text_flags:Default::default(),cpu_frame:None,map_pending:false,visible_frame:None,
        cpu_gfx:None,gfx_pending:false,visible_gfx:None,visible_epoch:1}}
}
impl FieldMessageBox {
    pub(super) fn hidden(&self)->bool {self.box_type==BoxType::Hidden}
    #[cfg(target_os = "none")]
    pub(super) fn idle_and_unmapped(&self) -> bool {
        self.hidden() && !self.map_pending && self.visible_frame.is_none()
    }
    #[cfg(target_os = "none")]
    pub(super) fn has_allocated_buffers(&self) -> bool {
        self.printer.is_some() || self.yes_no.is_some()
    }
    pub(super) fn gba_static_render_key(&self) -> Option<u64> {
        Some(0xF1E1_0000_0000_0000 ^ self.visible_epoch.wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }
    pub(crate) fn gba_overlay_shape(&self) -> Option<u64> {
        let vf = self.visible_frame? as u64 + 1;
        let vg = self.visible_gfx? as u64 + 1;
        let yn_shown = self.yes_no.as_ref().is_some_and(|w| w.visible_shown);
        Some(0x100 | (vf << 4) | (vg << 1) | u64::from(yn_shown))
    }
    pub(super) fn debug(&self)->serde_json::Value {
        let mut value=serde_json::json!({"box_type":self.box_type as u8,"auto_scroll":self.text_flags.auto_scroll,
            "can_ab_speed_up":self.text_flags.can_ab_speed_up,
            "callback_scope":format!("{:?}",self.callback_scope),
            "script_owner":self.script_owner.map(|e|format!("{e:?}")),"source":self.source,
            "yes_no_resume":self.yes_no_resume.map(|e|format!("{e:?}")),
            "frame_cpu":self.cpu_frame.map(|f|format!("{f:?}")),"map_pending":self.map_pending,
            "frame_visible":self.visible_frame.map(|f|format!("{f:?}")),
            "gfx_cpu":self.cpu_gfx.map(|f|format!("{f:?}")),"gfx_pending":self.gfx_pending,
            "gfx_visible":self.visible_gfx.map(|f|format!("{f:?}")),
            "yes_no":self.yes_no.as_ref().map(|w|serde_json::json!({"cursor":w.cursor,"shown":w.shown,
                "visible_shown":w.visible_shown,"pending":w.pending})),
            "printer":self.printer.as_ref().map(MailMessage::debug_snapshot)});
        #[cfg(test)] {value["registrations"]=self.registrations.into();value["printer_runs"]=self.printer_runs.into();value["expands"]=self.expands.into();}
        value
    }
}
impl FireRedGame {
    /// Read-only automation observation. In particular this must never call
    /// native_script_poll: reading a Button/Pause predicate can spend input
    /// or advance script globals outside the real field callback.
    pub(super) fn debug_field_interaction(&self)->serde_json::Value {
        let context=self.native_script.primary;
        let native_button=self.script_run.as_ref().is_some_and(|r|r.engine==ScriptEngine::Native)
            && self.native_script.status==native_script_game::Status::Running
            && context.mode==native_script_game::Mode::Native
            && context.native==Some(native_script_game::Predicate::Button);
        let legacy_button=self.script_run.as_ref().is_some_and(|r|
            r.engine==ScriptEngine::Legacy && r.wait==ScriptWait::Button);
        let choice=self.native_field_tasks.pool.slots.iter().find(|t|
            t.active && t.function==Function::FieldYesNo);
        serde_json::json!({
            "engine":self.script_run.as_ref().map(|r|format!("{:?}",r.engine)),
            "context_enabled":self.script_input_context_enabled(),
            "controls_locked":self.field_controls_locked(),
            "wait":self.script_run.as_ref().map(|r|format!("{:?}",r.wait)),
            "native_status":format!("{:?}",self.native_script.status),
            "native_mode":format!("{:?}",context.mode),
            "native_predicate":context.native.map(|p|format!("{p:?}")),
            "error":self.native_script.error.as_ref().or(self.legacy_field_text.fault.as_ref()),
            "terminal_button":native_button||legacy_button,
            "overlay":self.script_overlay_kind(),
            "script_list_arrows":self.script_list_menu.arrows().map(|arrows|arrows.debug()),
            "list_menu":self.script_list_menu.input_active(&self.native_field_tasks)
                .then(||self.script_list_menu.debug(&self.native_field_tasks)).flatten(),
            "list_menu_task":self.script_list_menu.debug(&self.native_field_tasks),
            "camera_tasks":self.field_shake.debug(&self.native_field_tasks),
            "yes_no":choice.map(|t|serde_json::json!({"timer":t.data[2],
                "input_ready":t.data[2]>=5})),
            "dialogue":self.dialogue.as_ref().map(|d|serde_json::json!({
                "printer_done":d.printer_done(),"waiting_press":d.waiting_press(),
                "ack_ready":d.box_landed() && !d.turn_pending && !d.scroll_running
                    && !d.scroll_start && d.scroll_settle==0 && d.pause==0 && d.se_wait==0
                    && (d.wait_press || d.scroll_wait().is_some()
                        || (d.finished_page() && d.page+1<d.pages.len())
                        || (!d.script_question && d.printer_done())),
                "awaiting_choice":d.awaiting_choice(),
                "yes_no":d.script_yes_no.as_ref().map(|t|t.debug_state())})),
        })
    }
    /// InitOverworldBgs calls window/printer initialization before this reset.
    /// This is a resource init boundary; it never means ScriptContext_Enable.
    pub(super) fn native_init_field_message_box(&mut self) {
        self.reset_field_picture_windows();
        self.daycare_level_menu=Default::default();
        self.script_list_menu=Default::default();
        self.field_shake=Default::default();
        self.ss_anne=Default::default();
        self.native_field_message=Default::default();
        self.legacy_field_text.fault=None;
    }
    pub(super) fn native_text_flags(&self) -> crate::mail_message::TextFlags {
        self.native_field_message.text_flags
    }
    pub(super) fn native_enable_text_speedup(&mut self) {
        self.native_field_message.text_flags.can_ab_speed_up = true;
    }
    pub(super) fn native_disable_text_speedup(&mut self) {
        self.native_field_message.text_flags.can_ab_speed_up = false;
    }
    pub(super) fn native_set_text_auto_scroll(&mut self, enabled: bool) {
        let quest_log = self.quest_log_state() == 2;
        self.native_field_message.text_flags.auto_scroll = enabled;
        if let Some(printer) = &mut self.native_field_message.printer {
            printer.field_auto_scroll(enabled, quest_log);
        }
    }
    /// First actual Double Battle callback, AFTER the field transition.
    /// The old field pool/window are retired once at this callback handoff,
    /// never during the constructor while the transition still owns the field.
    pub(super) fn native_enter_double_field_message_callback(&mut self) {
        if self.native_field_message.callback_scope==CallbackScope::DoubleBattle {return;}
        self.native_field_message.callback_scope=CallbackScope::DoubleBattle;
        // CB2_InitBattle/InitBattleBgsAndWindows ResetTasks + InitWindows /
        // DeactivateAllTextPrinters. Field message status memory is not reset
        // until the actual ReturnToField InitOverworldBgs boundary below.
        self.native_field_tasks.reset();
        self.reset_field_picture_windows();
        self.native_free_field_message_windows();
    }
    /// CleanupOverworldWindowsAndTilemaps frees window resources without
    /// resetting the field message status/flags or enabling a stopped script.
    pub(super) fn native_free_field_message_windows(&mut self) {
        let owner=&mut self.native_field_message;
        owner.printer=None;owner.yes_no=None;owner.cpu_frame=None;
        owner.script_owner=None;owner.source=None;owner.yes_no_resume=None;
        owner.visible_frame=None;owner.map_pending=false;
        owner.cpu_gfx=None;owner.visible_gfx=None;owner.gfx_pending=false;
        owner.visible_epoch=owner.visible_epoch.wrapping_add(1);
    }
    /// Capture the already processed native key channels before CB1 can mask
    /// movement input. Printers and menu tasks read global new/held/repeat keys.
    pub(super) fn native_capture_field_message_input(&mut self,input:&InputState) {
        self.native_field_message.input=input.clone();
        self.native_field_message.repeated_input=repeated_keys();
    }
    pub(super) fn native_show_field_message(&mut self,raw:Vec<u8>,auto:bool)->Result<bool,String> {
        self.show_script_field_message(raw,auto,ScriptEngine::Native,None)
    }
    /// Actual style is sampled once before admission/registration. Both script
    /// engines share this exact printer/window/task resource owner.
    pub(super) fn script_field_message_style(&self)->(u8,u8) {
        // Color is sampled at AddTextPrinterDiffStyle, not lazily at drawing.
        let raw_color=self.vars.get("VAR_TEXT_COLOR");
        let color=if raw_color!=255 {match raw_color as u8 {
            0=>firered_data::SpeakerColor::Male,1=>firered_data::SpeakerColor::Female,
            _=>firered_data::SpeakerColor::Neutral,
        }}else {match self.selected_object_event() {
            Some(ObjectSlotOwner::Npc(i))=>firered_data::npc_text_color(&self.npcs[i].sprite_name),
            _=>firered_data::SpeakerColor::Neutral,
        }};
        match color {
            firered_data::SpeakerColor::Male=>(4,8),
            firered_data::SpeakerColor::Female=>(5,4),
            firered_data::SpeakerColor::Neutral=>(2,2),
        }
    }
    pub(super) fn show_script_field_message(&mut self,raw:Vec<u8>,auto:bool,
        engine:ScriptEngine,source:Option<String>)->Result<bool,String> {
        // Native ShowFieldMessage ignores a request while its printer is busy.
        if !self.native_field_message.hidden() {return Ok(false);}
        let (font,fg)=self.script_field_message_style();
        MailMessage::admit_field_raw(&raw,font,fg)
            .map_err(|e|format!("field source admission before registration: {e:?}"))?;
        let prev = self.native_field_message.printer.take();
        let mut printer=MailMessage::field_register_reuse(raw,font,self.text_speed,fg,prev)
            .map_err(|e|format!("native field printer registration: {e:?}"))?;
        self.native_enable_text_speedup(); // AddTextPrinterDiffStyle(TRUE)
        printer.inherited_flags(self.native_text_flags(),self.quest_log_state()==2);
        self.native_field_message.printer=Some(printer);
        self.native_field_message.script_owner=Some(engine);
        self.native_field_message.source=source;
        #[cfg(test)] {self.native_field_message.printer_runs=0;self.native_field_message.registrations+=1;}
        // ShowFieldAutoScrollMessage changes message type only. Its name does
        // not authorize inventing a gTextFlags.autoScroll write here.
        if auto {self.native_field_message.box_type=BoxType::AutoScroll;}
        self.native_field_tasks.pool.create(Function::DrawFieldMessage,80);
        if !auto {self.native_field_message.box_type=BoxType::Normal;}
        Ok(true)
    }
    /// LoadStdWindowFrameGfx for item-use messages. Item messages always draw
    /// the fixed dialogue geometry, even when the loaded tiles are Quest Log's.
    pub(super) fn native_item_message_load_std_frame(&mut self) {
        let ql=self.quest_log_state()==2;
        let owner=&mut self.native_field_message;
        owner.cpu_gfx=Some(if ql {Frame::QuestLog}else {Frame::Dialogue});
        owner.gfx_pending=true;
        if ql {owner.text_flags.auto_scroll=true;}
    }
    /// Contiguous DrawDialogFrameWithCustomTileAndPalette(TRUE), canAB=1 and
    /// AddTextPrinterParameterized2 on the SAME window0. Constructing the
    /// replacement locally validates it before replacing the live printer;
    /// its CPU buffer/queued copy and old visible pixels are retained until
    /// Draw fills CPU white. There is no Task80/type change or placeholder expansion.
    pub(super) fn native_item_message_draw_and_print(&mut self,raw:Vec<u8>,font:u8)->Result<(),String> {
        // GetTextSpeedSetting corrects the saved option itself, not just its lookup.
        if self.text_speed>2 {self.text_speed=1;}
        let prev = self.native_field_message.printer.take();
        let mut printer=MailMessage::field_register_reuse(raw,font,self.text_speed,2,prev)
            .map_err(|e|format!("native item field printer registration: {e:?}"))?;
        printer.field_draw_window();
        self.native_enable_text_speedup(); // DisplayMessageAndContinueTask
        printer.inherited_flags(self.native_text_flags(),self.quest_log_state()==2);
        let owner=&mut self.native_field_message;
        owner.printer=Some(printer);
        owner.script_owner=None;owner.source=None;
        owner.cpu_frame=Some(Frame::Dialogue);owner.map_pending=true;
        #[cfg(test)] {owner.printer_runs=0;owner.registrations+=1;}
        Ok(())
    }
    /// The final COPYWIN_FULL after the continuation globals/task function are set.
    pub(super) fn native_item_message_copy_window(&mut self)->Result<(),String> {
        self.native_field_message.printer.as_mut()
            .ok_or("item message COPYWIN_FULL without window0")?.field_copy_window();
        Ok(())
    }
    /// RunTextPrinters_CheckActive: run the real printer first, then inspect it.
    /// Unlike Task_DrawFieldMessageBox this never changes type or destroys a task.
    pub(super) fn native_item_message_run_printer(&mut self,window:u8)->Result<bool,String> {
        if window!=0 {return Err(format!("unconnected item field message window {window}"));}
        let se=self.sfx.native_se_playing();
        let input=self.native_field_message.input.clone();
        let printer=self.native_field_message.printer.as_mut()
            .ok_or("item message continuation without window0 printer")?;
        #[cfg(test)] {self.native_field_message.printer_runs+=1;}
        printer.run(&input,se).map_err(|e|format!("item field RenderText: {e:?}"))?;
        let active=printer.active();
        self.native_field_message_sounds();
        Ok(active)
    }
    /// ClearDialogWindowAndFrame(0,TRUE) is only a window resource operation.
    /// The item's actual continuation owns DestroyTask/unfreeze/unlock.
    pub(super) fn native_item_message_clear_window(&mut self) {
        self.native_clear_field_dialog_window();
    }
    fn native_clear_field_dialog_window(&mut self) {
        if let Some(printer)=&mut self.native_field_message.printer {printer.field_clear_window();}
        self.native_field_message.cpu_frame=None;
        self.native_field_message.map_pending=true;
        if self.quest_log_state()==2 {self.native_commit_quest_log_window1();}
    }
    pub(super) fn native_hide_field_message(&mut self) {
        if let Some(id)=self.native_field_tasks.pool.slots.iter().position(|t|
            t.active&&t.function==Function::DrawFieldMessage) {
            self.native_field_tasks.pool.destroy(id as u8);
        }
        self.native_clear_field_dialog_window();
        self.native_field_message.box_type=BoxType::Hidden;
        self.native_field_message.script_owner=None;self.native_field_message.source=None;
    }
    /// field_specials.c DoPicboxCancel registers an EOS printer at speed0,
    /// which AddTextPrinter renders synchronously, then calls PicboxCancel.
    /// It does not enable the script or cancel the museum's separate task.
    pub(super) fn native_cancel_field_picture_printer(&mut self)->Result<(),String> {
        let prev = self.native_field_message.printer.take();
        let mut printer=MailMessage::field_register_reuse(vec![255],2,2,2,prev)
            .map_err(|e|format!("DoPicboxCancel registration: {e:?}"))?;
        printer.run(&InputState::new(),false).map_err(|e|format!("DoPicboxCancel synchronous EOS: {e:?}"))?;
        self.native_field_message.printer=Some(printer);
        #[cfg(test)] {self.native_field_message.registrations+=1;self.native_field_message.printer_runs=1;}
        self.cancel_field_mon_picture();
        Ok(())
    }
    /// Serialized menu handoff only: freeing active resources would leave a
    /// live Task80 callback reading an absent printer. Active reset belongs to
    /// the real scene ResetTasks/DeactivateAllTextPrinters lifecycle instead.
    pub(super) fn native_retire_inactive_field_message_window(&mut self)->Result<(),String> {
        if self.native_field_message.callback_scope!=CallbackScope::Overworld
            || !self.native_field_message.hidden()
            || self.native_field_message.printer.as_ref().is_some_and(MailMessage::active)
            || self.native_field_tasks.pool.slots.iter().any(|t|t.active&&matches!(t.function,Function::DrawFieldMessage|Function::FieldYesNo)) {
            return Err("field window still owned by an active printer/task".into());
        }
        self.native_free_field_message_windows();Ok(())
    }
    pub(super) fn native_run_field_message_task(&mut self,id:u8) {
        let state=self.native_field_tasks.pool.slots[usize::from(id)].data[0];
        match state {
            0=>{
                let ql=self.quest_log_state()==2;
                let frame=if ql {Frame::QuestLog}else if self.msg_signpost {Frame::Signpost}else {Frame::Dialogue};
                self.native_field_message.cpu_gfx=Some(frame);
                self.native_field_message.gfx_pending=true;
                if ql {self.native_field_message.text_flags.auto_scroll=true;}
                if let Some(printer)=&mut self.native_field_message.printer {
                    printer.field_auto_scroll(self.native_field_message.text_flags.auto_scroll,ql);
                }
                self.native_field_tasks.pool.slots[usize::from(id)].data[0]=1;
            },
            1=>{
                if let Some(printer)=&mut self.native_field_message.printer {printer.field_draw_window();}
                self.native_field_message.cpu_frame=Some(if self.quest_log_state()==2 {Frame::QuestLog}
                    else if self.msg_signpost {Frame::Signpost}else {Frame::Dialogue});
                self.native_field_message.map_pending=true;
                self.native_field_tasks.pool.slots[usize::from(id)].data[0]=2;
            },
            2=>{
                // Original wrapper runs the printer here and immediately
                // reads its active bit. There is no second generic text tail.
                #[cfg(test)] {self.native_field_message.printer_runs+=1;}
                let se=self.sfx.native_se_playing();
                let input=self.native_field_message.input.clone();
                let result=self.native_field_message.printer.as_mut().ok_or_else(||"Task_DrawFieldMessageBox without window0 printer".to_string())
                    .and_then(|p|p.run(&input,se).map_err(|e|format!("field RenderText: {e:?}")));
                match result {
                    Ok(done)=>{
                        self.native_field_message_sounds();
                        if done {self.native_field_message.box_type=BoxType::Hidden;self.native_field_tasks.pool.destroy(id);}
                    },
                    Err(error)=>self.script_field_runtime_fault(error),
                }
            },
            _=>{}, // native switch has no default work
        }
    }
    fn native_field_message_sounds(&mut self) {
        let sounds=self.native_field_message.printer.as_mut().map(MailMessage::take_sounds).unwrap_or_default();
        for sound in sounds {match sound {
            Sound::Bgm(id)=>{self.sfx.bgm(id);},Sound::Se(id)=>{self.sfx.play(id);},
            Sound::PauseMusic=>{self.sfx.pause_bgm();},Sound::ResumeMusic=>{self.sfx.resume_bgm();},
        }}
    }
    pub(super) fn native_field_message_vblank(&mut self) {
        let owner=&mut self.native_field_message;
        if let Some(printer)=&mut owner.printer {
            if printer.vblank_changed() {
                owner.visible_epoch=owner.visible_epoch.wrapping_add(1);
            }
        }
        if std::mem::take(&mut owner.gfx_pending) {
            owner.visible_gfx=owner.cpu_gfx;
            owner.visible_epoch=owner.visible_epoch.wrapping_add(1);
        }
        if std::mem::take(&mut owner.map_pending) {
            owner.visible_frame=owner.cpu_frame;
            owner.visible_epoch=owner.visible_epoch.wrapping_add(1);
        }
        if let Some(w)=&mut owner.yes_no {if std::mem::take(&mut w.pending) {
            w.visible=Some(w.cpu.clone());w.visible_shown=w.shown;
            owner.visible_epoch=owner.visible_epoch.wrapping_add(1);
        }}
        #[cfg(target_os = "none")]
        if owner.box_type == BoxType::Hidden
            && owner.visible_frame.is_none()
            && !owner.map_pending
            && owner.script_owner.is_none()
            && owner.printer.as_ref().is_none_or(|p| !p.active())
        {
            owner.printer = None;
            if owner.yes_no.as_ref().is_some_and(|w| !w.shown && !w.visible_shown) {
                owner.yes_no = None;
            }
        }
    }
    pub(super) fn native_script_yes_no(&mut self)->Result<bool,String> {
        self.script_field_yes_no(ScriptEngine::Native)
    }
    pub(super) fn script_field_yes_no(&mut self,engine:ScriptEngine)->Result<bool,String> {
        if self.native_field_tasks.pool.slots.iter().any(|t|t.active&&t.function==Function::FieldYesNo) {return Ok(false);}
        self.vars.set("VAR_RESULT",255); // SCR_MENU_UNSET
        let mut window=YesNoWindow{cpu:firered_data::TextWindow::new(48,32,1),visible:None,
            shown:true,visible_shown:false,pending:true,cursor:0};
        paint_yes_no(&mut window)?;
        if let Some(previous)=self.native_field_message.yes_no.take() {
            window.visible=previous.visible;window.visible_shown=previous.visible_shown;
        }
        self.native_field_message.yes_no=Some(window);
        self.native_field_message.yes_no_resume=Some(engine);
        self.native_field_tasks.pool.create(Function::FieldYesNo,80);
        Ok(true)
    }
    pub(super) fn native_run_field_yes_no_task(&mut self,id:u8) {
        let timer=&mut self.native_field_tasks.pool.slots[usize::from(id)].data[2];
        if *timer<5 {*timer=timer.wrapping_add(1);return;}
        let engine=self.native_field_message.yes_no_resume;
        let input=&self.native_field_message.input;
        let Some(window)=&mut self.native_field_message.yes_no else {
            self.script_field_engine_fault(engine,"native YESNO task without menu window".into());return;
        };
        let mut sounds=0;let chosen=if input.is_just_pressed(GbButton::A) {
            sounds+=1;Some(window.cursor==0)
        } else if input.is_just_pressed(GbButton::B) {Some(false)} else {
            let previous=window.cursor;
            if input.is_just_pressed(GbButton::Up) {window.cursor=0;}
            else if input.is_just_pressed(GbButton::Down) {window.cursor=1;}
            if window.cursor!=previous {
                sounds+=1;
                if let Err(error)=paint_yes_no(window) {self.script_field_engine_fault(engine,error);return;}
            }
            None
        };
        if let Some(yes)=chosen {
            if !yes {sounds+=1;}
            window.cpu.fill(0);window.shown=false;window.pending=true;
            self.vars.set("VAR_RESULT",u16::from(yes));
            self.native_field_tasks.pool.destroy(id);
            match self.native_field_message.yes_no_resume.take() {
                Some(ScriptEngine::Legacy)=>{
                    // Original ScriptContext_Enable locks controls. Only the
                    // actual waiting Legacy caller resumes next CB1; a stale
                    // NativeScript bank must remain untouched.
                    self.script_lock=true;
                    if let Some(run)=self.script_run.as_mut() {
                        if run.engine==ScriptEngine::Legacy && run.wait==ScriptWait::FieldYesNo {
                            run.wait=ScriptWait::None;
                        }
                    }
                },
                Some(ScriptEngine::Native)=>self.native_script_enable(),
                None=>self.native_script_fault("YESNO completed without a caller owner".into()),
            }
        }
        for _ in 0..sounds {self.sfx.play(firered_data::sfx::SE_SELECT);}
    }
    pub(super) fn native_field_message_engine(&self)->Option<ScriptEngine> {
        self.native_field_message.script_owner
    }
    /// A script-owned CPU/logical display, not PPU visibility or modal lock.
    /// closemessage releases this ownership immediately; frame_visible still
    /// reports the old pixels until the actual pending VBlank copy commits.
    pub(super) fn script_field_display_present(&self)->bool {
        self.native_field_message.script_owner.is_some()
            && (self.native_field_message.cpu_frame.is_some()||self.native_field_message.visible_frame.is_some()
                ||!self.native_field_message.hidden())
    }
    pub(super) fn script_field_printer_active(&self)->bool {
        self.native_field_message.script_owner.is_some()
            && self.native_field_message.printer.as_ref().is_some_and(MailMessage::active)
    }
    pub(super) fn legacy_field_yes_no_pending(&self)->bool {
        self.native_field_message.yes_no_resume==Some(ScriptEngine::Legacy)
    }
    pub(super) fn legacy_field_window_owned(&self)->bool {
        self.native_field_message.script_owner==Some(ScriptEngine::Legacy)
    }
    pub(super) fn draw_native_field_message(&self,fb:&mut FrameBuffer) {
        let owner=&self.native_field_message;
        if let Some(frame)=owner.visible_frame {
            if let Some(gfx)=owner.visible_gfx {draw_frame(fb,frame,gfx);}
            if let Some(pixels)=owner.printer.as_ref().and_then(MailMessage::visible) {
                draw_pixels(fb,pixels,16,120,owner.visible_gfx==Some(Frame::QuestLog));
            }
        }
        if let Some(w)=&owner.yes_no {if w.visible_shown {
            crate::battle::set_user_frame_type(self.frame_type);
            crate::battle::draw_user_window(fb,168,72,48,32);
            if let Some(pixels)=&w.visible {draw_pixels(fb,pixels,168,72,false);}
        }}
    }
}
fn draw_pixels(fb:&mut FrameBuffer,pixels:&firered_data::TextWindow,left:usize,top:usize,quest_log:bool) {
    let ql=crate::quest_log_playback_render::palette();
    for y in 0..pixels.height() {for x in 0..pixels.width() {
        let index=usize::from(pixels.at(x,y));
        let color=if quest_log {let c=ql[index];[(c&31) as u8*8,((c>>5)&31) as u8*8,((c>>10)&31) as u8*8]}
            else {firered_data::text_codes::WINDOW_PALETTE[index]};
        fb.set_pixel((left+x) as u32,(top+y) as u32,Rgba::rgb(color[0],color[1],color[2]));
    }}
}
fn paint_yes_no(window:&mut YesNoWindow)->Result<(),String> {
    window.cpu.fill(1);
    for (raw,x,y) in [(firered_data::field_text_native::source("gText_YesNo")?,8,2),
        (firered_data::field_text_native::source("gText_SelectorArrow2")?,0,2+window.cursor as i32*14)] {
        let mut pen=(x,y);
        for &code in raw {
            if code==255 {break;}
            if code==254 {pen=(x,pen.1+14);continue;}
            let glyph=crate::mailbox_render::normal_glyph(u16::from(code),false,[1,2,3]).map_err(|e|format!("YESNO glyph {e:?}"))?;
            for gy in 0..usize::from(glyph.height) {for gx in 0..usize::from(glyph.width) {
                let off=gy/8*64+gx/8*32+gy%8*4+gx%8/2;
                let c=(glyph.pixels[off]>>((gx&1)*4))&15;
                if c!=0 {window.cpu.set(pen.0+gx as i32,pen.1+gy as i32,c);}
            }}
            pen.0+=i32::from(glyph.width);
        }
    }
    window.pending=true;Ok(())
}
fn draw_frame(fb:&mut FrameBuffer,frame:Frame,gfx:Frame) {
    let raw=include_bytes!("../../../assets/field_message_native/quest_log.4bpp");
    let ql=crate::quest_log_playback_render::palette();
    let mut put=|tile:usize,vflip:bool,col:i32,row:i32| {
        for y in 0..8 {for x in 0..8 {
            let gy=if vflip {7-y}else {y};
            let index=match gfx {
                Frame::QuestLog=>(raw[tile*32+gy*4+x/2]>>((x&1)*4))&15,
                Frame::Signpost=>sheet_pixel(firered_data::text_window_gen::SIGNPOST_TILES,40,(tile%5)*8+x,(tile/5)*8+gy),
                Frame::Dialogue=>sheet_pixel(firered_data::text_window_gen::MENU_MESSAGE_TILES,48,(tile%6)*8+x,(tile/6)*8+gy),
            };
            if index==0 {continue;}
            let color=match gfx {
                Frame::QuestLog=>{let c=ql[usize::from(index)];[(c&31) as u8*8,((c>>5)&31) as u8*8,((c>>10)&31) as u8*8]},
                Frame::Signpost=>firered_data::text_codes::SIGNPOST_PALETTE[usize::from(index)],
                Frame::Dialogue=>firered_data::text_codes::WINDOW_PALETTE[usize::from(index)],
            };
            fb.set_pixel((col*8+x as i32) as u32,(row*8+y as i32) as u32,Rgba::rgb(color[0],color[1],color[2]));
        }}
    };
    for x in 2..28 {put(2,false,x,14);put(2,true,x,19);}
    for (tile,col) in [(0,0),(1,1),(3,28),(4,29)] {put(tile,false,col,14);put(tile,true,col,19);}
    let taper=if frame==Frame::Signpost {17}else {18};
    for row in [15,16,17,18] {
        let tiles=if row==15||row==taper {[5,6,8,9]}else {[10,11,12,13]};
        for (tile,col) in tiles.into_iter().zip([0,1,28,29]) {put(tile,row>=17,col,row);}
    }
}

/// Original asm/macros/event.inc MSGBOX_* callstd ids. Both decoded Legacy
/// and native messages call the same already-compiled standard body.
pub(super) fn msgbox_standard_label(kind:&str)->Option<&'static str> {
    match kind {
        "2"|"MSGBOX_NPC"=>Some("Std_MsgboxNPC"),
        "3"|"MSGBOX_SIGN"=>Some("Std_MsgboxSign"),
        ""|"4"|"MSGBOX_DEFAULT"=>Some("Std_MsgboxDefault"),
        "5"|"MSGBOX_YESNO"=>Some("Std_MsgboxYesNo"),
        "6"|"MSGBOX_AUTOCLOSE"=>Some("Std_MsgboxAutoclose"),
        _=>None,
    }
}

pub(super) fn standard_statements(label:&str)->Option<&'static [firered_data::object_scripts::Stmt]> {
    #[cfg(target_os = "none")]
    {
        use firered_data::object_scripts::Stmt;
        const MSG_0: &[&str] = &["0x0"];
        const YN_20_8: &[&str] = &["20", "8"];
        const STD_NPC: &[Stmt] = &[
            Stmt { cmd: "lock", args: &[] },
            Stmt { cmd: "faceplayer", args: &[] },
            Stmt { cmd: "message", args: MSG_0 },
            Stmt { cmd: "waitmessage", args: &[] },
            Stmt { cmd: "waitbuttonpress", args: &[] },
            Stmt { cmd: "release", args: &[] },
            Stmt { cmd: "return", args: &[] },
        ];
        const STD_SIGN: &[Stmt] = &[
            Stmt { cmd: "lockall", args: &[] },
            Stmt { cmd: "message", args: MSG_0 },
            Stmt { cmd: "waitmessage", args: &[] },
            Stmt { cmd: "waitbuttonpress", args: &[] },
            Stmt { cmd: "releaseall", args: &[] },
            Stmt { cmd: "return", args: &[] },
        ];
        const STD_DEFAULT: &[Stmt] = &[
            Stmt { cmd: "message", args: MSG_0 },
            Stmt { cmd: "waitmessage", args: &[] },
            Stmt { cmd: "waitbuttonpress", args: &[] },
            Stmt { cmd: "return", args: &[] },
        ];
        const STD_YESNO: &[Stmt] = &[
            Stmt { cmd: "message", args: MSG_0 },
            Stmt { cmd: "waitmessage", args: &[] },
            Stmt { cmd: "yesnobox", args: YN_20_8 },
            Stmt { cmd: "return", args: &[] },
        ];
        const STD_AUTOCLOSE: &[Stmt] = &[
            Stmt { cmd: "message", args: MSG_0 },
            Stmt { cmd: "waitmessage", args: &[] },
            Stmt { cmd: "waitbuttonpress", args: &[] },
            Stmt { cmd: "release", args: &[] },
            Stmt { cmd: "return", args: &[] },
        ];
        return match label {
            "Std_MsgboxNPC" => Some(STD_NPC),
            "Std_MsgboxSign" => Some(STD_SIGN),
            "Std_MsgboxDefault" => Some(STD_DEFAULT),
            "Std_MsgboxYesNo" => Some(STD_YESNO),
            "Std_MsgboxAutoclose" => Some(STD_AUTOCLOSE),
            _ => None,
        };
    }
    #[cfg(not(target_os = "none"))]
    {
    use std::{collections::HashMap,sync::OnceLock};
    static SCRIPTS:OnceLock<HashMap<&'static str,Vec<firered_data::object_scripts::Stmt>>>=OnceLock::new();
    SCRIPTS.get_or_init(|| {
        let mut m=HashMap::new();
        for (name,prefix,suffix) in [
            ("Std_MsgboxNPC",vec![("lock",vec![]),("faceplayer",vec![])],vec![("waitbuttonpress",vec![]),("release",vec![])]),
            ("Std_MsgboxSign",vec![("lockall",vec![])],vec![("waitbuttonpress",vec![]),("releaseall",vec![])]),
            ("Std_MsgboxDefault",vec![],vec![("waitbuttonpress",vec![])]),
            ("Std_MsgboxYesNo",vec![],vec![("yesnobox",vec!["20","8"])]),
            // data/scripts/trainer_battle.inc:133-138, same shared bytecode path.
            ("Std_MsgboxAutoclose",vec![],vec![("waitbuttonpress",vec![]),("release",vec![])]),
        ] {
            let mut rows=prefix;rows.extend([("message",vec!["0x0"]),("waitmessage",vec![])]);
            rows.extend(suffix);rows.push(("return",vec![]));
            m.insert(name,rows.into_iter().map(|(cmd,args)|firered_data::object_scripts::Stmt::from_vec(cmd,args)).collect());
        }m
    }).get(label).map(Vec::as_slice)
    }
}
impl FireRedGame {
    pub(super) fn native_field_message_keys(&self)->&InputState {&self.native_field_message.input}
    pub(super) fn native_field_message_repeated_keys(&self)->u16 {self.native_field_message.repeated_input}
    pub(super) fn native_field_text_context(&self)->Result<firered_data::field_text_native::Context,String> {
        self.script_field_text_context()
    }
    pub(super) fn native_field_message_command(&mut self,run:&mut ScriptRun,
        command:&str, arguments:&[&str])->Option<ScriptFlow>
    {
        let arg=|i:usize|arguments.get(i).copied().unwrap_or("");
        match command {
            "msgbox"|"callstd"=>{
                if command=="msgbox" {run.text_pointer=Some(arg(0).into());}
                let kind=if command=="callstd" {arg(0)}else {arg(1)};
                let Some(block)=msgbox_standard_label(kind) else {
                    self.native_script_fault(format!("unconnected native callstd {kind}"));
                    return Some(ScriptFlow::Done);
                };
                match run.call_compiled(block.into()) {
                    Ok(())=>Some(ScriptFlow::Continue),
                    Err(error)=>{self.native_script_fault(error);Some(ScriptFlow::Done)},
                }
            },
            "loadword" if arg(0)=="0"=>{run.text_pointer=Some(arg(1).into());Some(ScriptFlow::Continue)},
            "message"|"messageautoscroll"=>{
                // ShowFieldMessage's hidden check comes before expanding or
                // touching an existing active printer's source buffer.
                if !self.native_field_message.hidden() {return Some(ScriptFlow::Continue);}
                #[cfg(test)] {self.native_field_message.expands+=1;}
                let text=self.prepare_script_field_message(run,arg(0));
                match text.and_then(|(label,raw)|self.show_script_field_message(raw,
                    command=="messageautoscroll",ScriptEngine::Native,Some(label))) {
                    Ok(_)=>Some(ScriptFlow::Continue),
                    Err(error)=>{self.native_script_fault(error);Some(ScriptFlow::Done)},
                }
            },
            "closemessage"=>{self.native_hide_field_message();Some(ScriptFlow::Continue)},
            "special" if arg(0)=="DoPicboxCancel"=>{
                match self.native_cancel_field_picture_printer() {
                    Ok(())=>Some(ScriptFlow::Continue),
                    Err(error)=>{self.native_script_fault(error);Some(ScriptFlow::Done)},
                }
            },
            "release"|"releaseall"=>{self.native_hide_field_message();None},
            "yesnobox"=>{
                match self.native_script_yes_no() {
                    Ok(true)=>{self.native_script_stop();run.wait=ScriptWait::None;Some(ScriptFlow::Wait)},
                    Ok(false)=>Some(ScriptFlow::Continue),
                    Err(error)=>{self.native_script_fault(error);Some(ScriptFlow::Done)},
                }
            },
            _=>None,
        }
    }
}

impl FireRedGame {
    pub(super) fn native_trace_field_message_phase(&mut self,phase:&'static str) {
        #[cfg(test)] if self.native_field_message.trace {
            let owner=&self.native_field_message;
            let task=&self.native_field_tasks.pool.slots[0];
            let function=match task.function {Function::DrawFieldMessage=>1,Function::FieldYesNo=>2,_=>0};
            let mode=match self.native_script.primary.mode {super::native_script_game::Mode::Stopped=>0,
                super::native_script_game::Mode::Bytecode=>1,super::native_script_game::Mode::Native=>2};
            let status=match self.native_script.status {super::native_script_game::Status::Running=>0,
                super::native_script_game::Status::Waiting=>1,super::native_script_game::Status::Shutdown=>2};
            let state=serde_json::json!({"phase":phase,"mode":mode,"status":status,
                "box_type":owner.box_type as u8,"printer_active":u8::from(owner.printer.as_ref().is_some_and(MailMessage::active)),
                "printer_runs":owner.printer_runs,"registrations":owner.registrations,"expands":owner.expands,
                "task_count":self.native_field_tasks.pool.slots.iter().filter(|t|t.active).count(),
                "task0_active":u8::from(task.active),"task0_function":function,"task0_state":task.data[0],"task0_timer":task.data[2],
                "marker":self.vars.get("VAR_TEMP_4"),"result":self.vars.get("VAR_RESULT"),
                "map_cpu":u8::from(owner.cpu_frame.is_some()),"map_pending":u8::from(owner.map_pending),
                "map_visible":u8::from(owner.visible_frame.is_some()),
                "yes_no_cpu":u8::from(owner.yes_no.as_ref().is_some_and(|w|w.shown)),
                "yes_no_visible":u8::from(owner.yes_no.as_ref().is_some_and(|w|w.visible_shown)),
                "cursor":owner.yes_no.as_ref().map_or(0,|w|w.cursor),"auto_scroll":u8::from(owner.text_flags.auto_scroll),
                "select_sounds":self.sfx.recent().iter().filter(|s|s.id==5&&s.source==crate::sfx::SfxSource::PlaySe).count()});
            self.native_field_message.observations.push(state);
        }
        #[cfg(not(test))] let _=phase;
    }
}

#[cfg(test)]
impl FireRedGame {
    pub(super) fn native_field_window_hashes(&self)->(u32,u32) {
        self.native_field_message.printer.as_ref().expect("actual field printer").battle_window_hashes()
    }
}

#[cfg(test)]
#[path = "tests/field_message_game_item_field_message_game.rs"]
mod item_field_message_game_001;
