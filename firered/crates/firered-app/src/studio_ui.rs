//! Data-authored interface layers. Native screens own input and transitions.
use dotzuki_engine::render::{FrameBuffer,Rgba};
use firered_data::font::LatinFont;
use std::{collections::BTreeMap,sync::OnceLock};
#[derive(Clone,serde::Deserialize)]
struct TitleScene { enabled:bool, background:String, layers:Vec<Layer> }
#[derive(Clone,serde::Deserialize)]
#[serde(tag="kind",rename_all="snake_case")]
enum Layer {
    Image{x:u32,y:u32,asset:String,sprite:String,frame:usize,scale:u32,#[serde(default)] animation:Option<ImageAnimation>},
    Rect{x:u32,y:u32,width:u32,height:u32,color:String},
    Text{x:u32,y:u32,text:String,color:String,scale:u32,blink:u32,#[serde(default)] binding:Option<TextBinding>},
}
#[derive(Clone,serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TextBinding {var:String,suffix:String}
#[derive(Clone,serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ImageAnimation {frames:Vec<usize>,ticks:u32,delay:u32,mode:ImageAnimationMode}
#[derive(Clone,serde::Deserialize)]
#[serde(rename_all="snake_case")]
enum ImageAnimationMode {Loop,Once,PingPong}
impl ImageAnimation {
    fn frame_at(&self,time:u32,fallback:usize)->usize {
        if time<self.delay||self.frames.is_empty()||self.ticks==0{return fallback;}
        let step=((time-self.delay)/self.ticks) as usize;let n=self.frames.len();
        let index=match self.mode {ImageAnimationMode::Once=>step.min(n-1),ImageAnimationMode::Loop=>step%n,ImageAnimationMode::PingPong=>{if n==1{0}else{let phase=step%(2*n-2);if phase<n{phase}else{2*n-2-phase}}}};
        self.frames[index]
    }
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum Scene { Card(CardLayout), Interface(InterfaceScene), Actions(ActionStyle), Shop(ShopStyle), Pc(PcStyle), Summary(SummaryStyle), Party(PartyStyle), Title(TitleScene), Window(DialogueStyle), Bag(BagStyle), Hud(BattleHud), StartMenu(StartMenuStyle) }
/// An authored screen returns a typed choice to its owning script.
#[derive(Clone,serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct InterfaceScene {
    kind:InterfaceKind,layout:TitleScene,buttons:Vec<InterfaceButton>,initial:usize,
    cancel_result:Option<u16>,colors:BTreeMap<String,String>,
    #[serde(default)] navigation:InterfaceNavigation,
    #[serde(default)] list_layout:Option<InterfaceList>,
    #[serde(default)] details:Option<InterfaceDetails>,
}
#[derive(Clone,serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct InterfaceDetails {x:i32,y:i32,width:i32,height:i32,color:String}
#[derive(Clone,serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct InterfaceList {x:i32,y:i32,width:i32,row_height:i32,rows:usize}
#[derive(Clone,serde::Deserialize)]
#[serde(rename_all="snake_case")]
enum InterfaceKind {Interface}
#[derive(Clone,Default,serde::Deserialize)]
#[serde(rename_all="snake_case")]
enum InterfaceNavigation {#[default] List,Spatial}
#[derive(Clone,serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct InterfaceButton {id:String,label:String,x:i32,y:i32,width:i32,height:i32,result:u16,
    #[serde(default)] description:String,
    #[serde(default)] condition:Option<InterfaceCondition>,#[serde(skip)] disabled:bool}
#[derive(Clone,serde::Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum InterfaceCondition {Flag{id:String,value:bool},Var{id:String,op:InterfaceComparison,value:u16}}
#[derive(Clone,serde::Deserialize)]
#[serde(rename_all="snake_case")]
enum InterfaceComparison {Eq,Ne,Ge,Le}
#[derive(Clone)]
pub(crate) struct InterfaceState {values:BTreeMap<String,u16>,scene:InterfaceScene,cursor:usize,top:usize,frame:u32,images:Option<std::sync::Arc<firered_data::studio_graphics::PreviewSprites>>}
impl InterfaceState {
    pub(crate) fn from_value(value:&serde_json::Value)->Result<Self,String> {
        Self::from_value_with_images(value,None)
    }
    pub(crate) fn from_value_with_images(value:&serde_json::Value,images:Option<std::sync::Arc<firered_data::studio_graphics::PreviewSprites>>)->Result<Self,String>{
        let lookup=|asset:&str,sprite:&str,frame:usize|match images.as_deref(){Some(p)=>p.sprite_frame(asset,sprite,frame),None=>firered_data::studio_graphics::sprite_frame(asset,sprite,frame)};
        if ["list_layout","details"].iter().any(|k|value.get(k).is_some_and(serde_json::Value::is_null)){return Err("滚动列表不能为空".into());}
        let scene:InterfaceScene=serde_json::from_value(value.clone()).map_err(|e|e.to_string())?;
        if !scene.layout.enabled||scene.buttons.is_empty()||scene.buttons.len()>(if scene.list_layout.is_some(){64}else{16})||scene.initial>=scene.buttons.len(){return Err("界面按钮或初始焦点无效".into());}
        if let Some(l)=&scene.list_layout {
            if !matches!(scene.navigation,InterfaceNavigation::List)||l.x<0||l.y<0||!(20..=240).contains(&l.width)||!(20..=160).contains(&l.row_height)||!(1..=8).contains(&l.rows)||l.x.checked_add(l.width).is_none_or(|x|x>240)||l.y.checked_add(l.row_height*l.rows as i32).is_none_or(|y|y>160){return Err("滚动列表范围或导航无效".into());}
        }
        if scene.buttons.iter().any(|b|b.x<0||b.y<0||b.width<12||b.height<20||b.x.checked_add(b.width).is_none_or(|x|x>240)||b.y.checked_add(b.height).is_none_or(|y|y>160)){return Err("界面按钮超出画布".into());}
        let valid_id=|id:&str,prefix:&str|id.strip_prefix(prefix).is_some_and(|tail|!tail.is_empty()&&tail.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_'));
        if scene.buttons.iter().any(|b|b.condition.as_ref().is_some_and(|c|match c{InterfaceCondition::Flag{id,..}=>!valid_id(id,"FLAG_"),InterfaceCondition::Var{id,..}=>!valid_id(id,"VAR_")})) {return Err("按钮条件状态标识无效".into());}
        if scene.cancel_result.is_none()&&scene.buttons.iter().all(|b|b.condition.is_some()){return Err("禁止取消的界面需要无条件按钮".into());}
        let valid_color=|s:&str|s.len()==7&&s.starts_with('#')&&s[1..].bytes().all(|c|c.is_ascii_hexdigit());
        if !valid_color(&scene.layout.background)||scene.layout.layers.len()>64||scene.colors.len()!=4||["button","selected","text","border"].iter().any(|k|scene.colors.get(*k).is_none_or(|v|!valid_color(v))){return Err("界面颜色或图层无效".into());}
        let text_width=|text:&str|->Option<u32>{if text.is_empty()||text.chars().count()>80{return None;}text.chars().try_fold(0u32,|w,c|if c.is_ascii()&&c>=' '&&c!='$'{LatinFont::code_char(c).map(|code|w+LatinFont::width(code) as u32)}else{None})};
        if let Some(d)=&scene.details {
            if d.x<0||d.y<0||d.width<1||d.height<16||d.x.checked_add(d.width).is_none_or(|x|x>240)||d.y.checked_add(d.height).is_none_or(|y|y>160)||!valid_color(&d.color){return Err("详情区域或颜色无效".into());}
        }
        for b in &scene.buttons {
            let lines=b.description.split('\n').collect::<Vec<_>>();
            if b.description.chars().count()>640||lines.len()>10||lines.iter().any(|line|!line.is_empty()&&text_width(line).is_none())||scene.details.as_ref().is_some_and(|d|lines.len()*16>d.height as usize||lines.iter().any(|line|text_width(line).unwrap_or(0)>d.width as u32)){return Err("按钮说明无效或超出详情区域".into());}
        }
        let mut ids=std::collections::BTreeSet::new();
        if scene.buttons.iter().any(|b|b.id.is_empty()||b.id.len()>64||!b.id.bytes().all(|c|c.is_ascii_uppercase()||c.is_ascii_digit()||c==b'_')||!ids.insert(&b.id)||text_width(&b.label).is_none_or(|w|w>scene.list_layout.as_ref().map(|l|l.width as u32-16).unwrap_or(b.width as u32-8))){return Err("界面按钮标识或文字无效".into());}
        for layer in &scene.layout.layers {
            let valid=match layer {
                Layer::Rect{x,y,width,height,color}=>*width>0&&*height>0&&x.checked_add(*width).is_some_and(|v|v<=240)&&y.checked_add(*height).is_some_and(|v|v<=160)&&valid_color(color),
                Layer::Text{x,y,text,color,scale,blink,binding}=>{
                    let digit=('0'..='9').max_by_key(|c|LatinFont::code_char(*c).map(LatinFont::width)).unwrap();
                    let widest=binding.as_ref().map(|b|format!("{}{}{}",text,digit.to_string().repeat(5),b.suffix));
                    binding.as_ref().is_none_or(|b|valid_id(&b.var,"VAR_"))&&(1..=3).contains(scale)&&*blink<=240&&valid_color(color)&&text_width(widest.as_deref().unwrap_or(text)).is_some_and(|w|x.checked_add(w*scale).is_some_and(|v|v<=240))&&y.checked_add(16*scale).is_some_and(|v|v<=160)
                },
                Layer::Image{x,y,asset,sprite,frame,scale,animation}=>{
                    let size=lookup(asset,sprite,*frame);
                    (1..=3).contains(scale)&&size.is_some_and(|(w,h,_)|x.checked_add(w as u32*scale).is_some_and(|v|v<=240)&&y.checked_add(h as u32*scale).is_some_and(|v|v<=160))&&animation.as_ref().is_none_or(|a|!a.frames.is_empty()&&a.frames.len()<=64&&(1..=600).contains(&a.ticks)&&a.delay<=3600&&a.frames.iter().all(|f|lookup(asset,sprite,*f).is_some()))
                }
            };if !valid{return Err("界面图层、图片或范围无效".into());}
        }
        Ok(Self{values:BTreeMap::new(),top:scene.list_layout.as_ref().map(|l|scene.initial.saturating_sub(l.rows-1)).unwrap_or(0),cursor:scene.initial,scene,frame:0,images})
    }
    pub(crate) fn new(name:&str)->Option<Self> {
        match scenes().get(name){Some(Scene::Interface(scene)) if scene.layout.enabled&&!scene.buttons.is_empty()=>Some(Self{values:BTreeMap::new(),scene:scene.clone(),cursor:scene.initial.min(scene.buttons.len()-1),top:scene.list_layout.as_ref().map(|l|scene.initial.saturating_sub(l.rows.saturating_sub(1))).unwrap_or(0),frame:0,images:None}),_=>None}
    }
    pub(crate) fn value_names(&self)->impl Iterator<Item=&str> {
        self.scene.layout.layers.iter().filter_map(|l|match l{Layer::Text{binding:Some(b),..}=>Some(b.var.as_str()),_=>None})
    }
    pub(crate) fn condition_names(&self)->impl Iterator<Item=&str> {
        self.scene.buttons.iter().filter_map(|b|b.condition.as_ref().map(|c|match c{InterfaceCondition::Flag{id,..}|InterfaceCondition::Var{id,..}=>id.as_str()}))
    }
    pub(crate) fn debug_snapshot(&self)->serde_json::Value {
        serde_json::json!({"cursor":self.cursor,"top":self.top,"visible_rows":self.scene.list_layout.as_ref().map(|l|l.rows),"buttons":self.scene.buttons.iter().enumerate().map(|(i,b)|serde_json::json!({"id":b.id,"label":b.label,"enabled":!b.disabled,"selected":i==self.cursor&&!b.disabled})).collect::<Vec<_>>(),"cancel_result":self.scene.cancel_result})
    }
    pub(crate) fn resolve_conditions(&mut self,flag:impl Fn(&str)->bool,var:impl Fn(&str)->u16) {
        self.values=self.value_names().map(|id|(id.to_owned(),var(id))).collect();
        for b in &mut self.scene.buttons {
            b.disabled=b.condition.as_ref().is_some_and(|c|!match c {
                InterfaceCondition::Flag{id,value}=>flag(id)==*value,
                InterfaceCondition::Var{id,op,value}=>{let current=var(id);match op{InterfaceComparison::Eq=>current==*value,InterfaceComparison::Ne=>current!=*value,InterfaceComparison::Ge=>current>=*value,InterfaceComparison::Le=>current<=*value}}
            });
        }
        if self.scene.buttons[self.cursor].disabled {self.cursor=self.scene.buttons.iter().position(|b|!b.disabled).unwrap_or(self.cursor);}
        self.keep_visible();
    }
    fn keep_visible(&mut self) {
        if let Some(l)=&self.scene.list_layout {
            if self.cursor<self.top {self.top=self.cursor;}
            if self.cursor>=self.top+l.rows {self.top=self.cursor+1-l.rows;}
            self.top=self.top.min(self.scene.buttons.len().saturating_sub(l.rows));
        }
    }
    pub(crate) fn update(&mut self,pressed:&[dotzuki_renderer::input::GbButton])->Option<u16> {
        use dotzuki_renderer::input::GbButton;
        self.frame=self.frame.wrapping_add(1);
        if pressed.contains(&GbButton::B){return self.scene.cancel_result;}
        if pressed.contains(&GbButton::A){return self.scene.buttons.get(self.cursor).filter(|b|!b.disabled).map(|b|b.result);}
        let count=self.scene.buttons.len();if count==0{return None;}
        let direction=[GbButton::Down,GbButton::Right,GbButton::Up,GbButton::Left].into_iter().find(|b|pressed.contains(b));
        if let Some(direction)=direction {
            if matches!(self.scene.navigation,InterfaceNavigation::List) {
                let delta=if matches!(direction,GbButton::Down|GbButton::Right){1}else{count-1};
                for step in 1..=count {let next=(self.cursor+step*delta)%count;if !self.scene.buttons[next].disabled{self.cursor=next;break;}}
            } else {
                self.cursor=spatial_focus(&self.scene.buttons,self.cursor,direction);
            }
        }
        self.keep_visible();
        None
    }
    pub(crate) fn draw(&self,fb:&mut FrameBuffer) {
        draw_scene(&self.scene.layout,fb,self.frame,([0,0,0],0),self.images.as_deref(),Some(&self.values));
        if let (Some(d),Some(b))=(&self.scene.details,self.scene.buttons.get(self.cursor)) {
            for (row,line) in b.description.split('\n').enumerate(){
                let mut x=d.x;
                for ch in line.chars(){if let Some(code)=LatinFont::code_char(ch){
                    for gy in 0..16 {for gx in 0..16 {if LatinFont::shade(code,gx,gy)==1 {fb.set_pixel((x+gx as i32) as u32,(d.y+row as i32*16+gy as i32) as u32,color(&d.color,([0,0,0],0)));}}}
                    x+=LatinFont::width(code) as i32;
                }}
            }
        }
        let ink=|key:&str|color(self.scene.colors.get(key).map(String::as_str).unwrap_or("#FFFFFF"),([0,0,0],0));
        for (i,source) in self.scene.buttons.iter().enumerate(){
            let mut b=source.clone();
            if let Some(l)=&self.scene.list_layout {
                if i<self.top||i>=self.top+l.rows {continue;}
                b.x=l.x;b.y=l.y+(i-self.top) as i32*l.row_height;b.width=l.width;b.height=l.row_height;
            }
            crate::battle::draw_panel(fb,b.x,b.y,b.width,b.height,ink(if i==self.cursor&&!b.disabled{"selected"}else{"button"}),ink("border"));
            crate::battle::draw_glyph_run(fb,b.x+4,b.y+(b.height-16)/2,&b.label.chars().filter_map(LatinFont::code_char).collect::<Vec<_>>(),ink(if b.disabled{"border"}else{"text"}),Rgba::rgb(88,88,88),0,None);
            if let Some(l)=&self.scene.list_layout {
                // Tiny triangles occupy separate halves even in a one-row viewport.
                let x=b.x+b.width-7;
                if i==self.top&&self.top>0 {for dy in 0..3 {for dx in -dy..=dy {fb.set_pixel((x+dx) as u32,(b.y+3+dy) as u32,ink("text"));}}}
                if i==self.top+l.rows-1&&self.top+l.rows<self.scene.buttons.len() {for dy in 0..3 {for dx in -dy..=dy {fb.set_pixel((x+dx) as u32,(b.y+b.height-4-dy) as u32,ink("text"));}}}
            }
        }
    }
}

// Match interfaceFocus in the editor: prefer overlapping rows/columns, then
// nearest centers in the requested half-plane; at an outer edge keep focus.
fn spatial_focus(buttons:&[InterfaceButton],current:usize,direction:dotzuki_renderer::input::GbButton)->usize {
    use dotzuki_renderer::input::GbButton;
    let a=&buttons[current];
    let horizontal=matches!(direction,GbButton::Left|GbButton::Right);
    let sign=if matches!(direction,GbButton::Right|GbButton::Down){1}else{-1};
    let axes=|b:&InterfaceButton|if horizontal{(2*b.x+b.width,2*b.y+b.height,b.y,b.y+b.height)}else{(2*b.y+b.height,2*b.x+b.width,b.x,b.x+b.width)};
    let (along,cross,lo,hi)=axes(a);
    buttons.iter().enumerate().filter_map(|(i,b)|{
        if i==current||b.disabled{return None;}
        let (next,other,blo,bhi)=axes(b);let forward=(next-along)*sign;
        if forward<=0{return None;}
        let sideways=(other-cross).abs();let off_axis=lo>=bhi||blo>=hi;
        Some(((off_axis,forward*forward+sideways*sideways,sideways,i),i))
    }).min_by_key(|(score,_)|*score).map(|(_,i)|i).unwrap_or(current)
}

#[derive(serde::Deserialize)]
pub(crate) struct StartMenuEntry { pub action:String,pub label:String,pub description:String,pub visible:bool }
impl StartMenuEntry {
    pub fn action_index(&self)->usize { match self.action.as_str(){"pokedex"=>0,"party"=>1,"bag"=>2,"player"=>3,"save"=>4,"options"=>5,_=>6} }
}
#[derive(serde::Deserialize)]
pub(crate) struct StartMenuStyle {
    enabled:bool,pub x:i32,pub y:i32,pub width:i32,pub rows:usize,pub row_height:i32,
    pub colors:BTreeMap<String,String>,pub entries:Vec<StartMenuEntry>,
}
impl StartMenuStyle {
    pub fn entries(&self)->impl Iterator<Item=&StartMenuEntry> {self.entries.iter().filter(|e|e.visible)}
    pub fn color(&self,key:&str)->Rgba {color(self.colors.get(key).map(String::as_str).unwrap_or("#000000"),([0,0,0],0))}
}
pub(crate) fn start_menu()->Option<&'static StartMenuStyle>{
    static S:OnceLock<Option<&'static StartMenuStyle>>=OnceLock::new();
    *S.get_or_init(||match scenes().get("start_menu"){Some(Scene::StartMenu(s)) if s.enabled=>Some(s),_=>None})
}
#[derive(serde::Deserialize)]
pub(crate) struct BagPoint {pub x:i32,pub y:i32}
#[derive(serde::Deserialize)]
pub(crate) struct BagStyle {
    enabled:bool,pub positions:BTreeMap<String,BagPoint>,pub list_width:i32,pub rows:usize,pub row_height:i32,
    pub colors:BTreeMap<String,String>,pub pockets:BTreeMap<String,String>,pub actions:BTreeMap<String,String>,
    pub cancel_label:String,pub close_description:String,
}
impl BagStyle {
    pub fn color(&self,key:&str)->Rgba {color(self.colors.get(key).map(String::as_str).unwrap_or("#000000"),([0,0,0],0))}
}
pub(crate) fn bag_menu()->Option<&'static BagStyle>{
    static S:OnceLock<Option<&'static BagStyle>>=OnceLock::new();
    *S.get_or_init(||match scenes().get("bag_menu"){Some(Scene::Bag(s)) if s.enabled=>Some(s),_=>None})
}
#[derive(serde::Deserialize)]
struct HudPosition{x:i32,y:i32}
#[derive(serde::Deserialize)]
struct BattleHud{enabled:bool,positions:BTreeMap<String,HudPosition>,colors:BTreeMap<String,String>}
fn hud()->Option<&'static BattleHud>{
    static S:OnceLock<Option<&'static BattleHud>>=OnceLock::new();
    *S.get_or_init(||match scenes().get("battle_hud"){Some(Scene::Hud(h)) if h.enabled=>Some(h),_=>None})
}
pub(crate) fn hud_enabled()->bool{hud().is_some()}
pub(crate) const HUD_DOUBLES:[&str;4]=["double_player_left","double_opponent_left","double_player_right","double_opponent_right"];
pub(crate) fn hud_offset(role:&str)->(i32,i32){
    let Some(p)=hud().and_then(|h|h.positions.get(role)) else{return (0,0)};
    let base=match role{"single_player"=>(126,73),"single_opponent"=>(12,14),"double_player_left"=>(127,59),"double_opponent_left"=>(12,3),"double_player_right"=>(139,84),"double_opponent_right"=>(0,28),"safari"=>(126,56),_=>(0,0)};
    (p.x-base.0,p.y-base.1)
}
pub(crate) fn hud_slide(role:&str,time:Option<u32>,foe:bool)->Option<i32>{
    let p=hud()?.positions.get(role)?;let distance=if foe{p.x+128}else{240-p.x};
    let amount=time.map_or(distance,|t|(distance.max(115)*(23-t.min(23)) as i32+22)/23);
    Some(if foe{-amount}else{amount})
}
pub(crate) fn hud_color(c:Rgba,flash:Option<u8>)->Rgba {
    let Some(h)=hud() else{return c};
    static COLORS:OnceLock<BTreeMap<u32,u32>>=OnceLock::new();
    let parse=|s:&str|u32::from_str_radix(s.trim_start_matches('#'),16).unwrap_or(0);
    let colors=COLORS.get_or_init(||h.colors.iter().map(|(k,v)|(parse(k),parse(v))).collect());
    let key=|c:[u8;3]|((c[0] as u32)<<16)|((c[1] as u32)<<8)|c[2] as u32;
    let rgb=|n:u32|[(n>>16) as u8,(n>>8) as u8,n as u8];
    let source=[c.r,c.g,c.b];
    if let Some(coeff)=flash {let old=crate::battle::LEVEL_FLASH_BASE;let target=crate::battle::LevelFlash::TARGET;
        let flashed=std::array::from_fn::<_,3,_>(|i|crate::battle::blend5(old[i],target[i],coeff));
        if source==flashed {let base=rgb(*colors.get(&key(old)).unwrap_or(&key(old)));let v=std::array::from_fn::<_,3,_>(|i|crate::battle::blend5(base[i],target[i],coeff));return Rgba::new(v[0],v[1],v[2],c.a);}
    }
    let mapped=rgb(*colors.get(&key(source)).unwrap_or(&key(source)));Rgba::new(mapped[0],mapped[1],mapped[2],c.a)
}
#[derive(serde::Deserialize)]
pub(crate) struct FrameImage { asset:String,sprite:String,frame:usize }
#[derive(serde::Deserialize)]
pub(crate) struct DialogueStyle { enabled:bool,pub y:i32,palette:[String;16],frame:Option<FrameImage> }
impl DialogueStyle {
    pub fn palette(&self)->[[u8;3];16] {std::array::from_fn(|i|{let n=u32::from_str_radix(self.palette[i].trim_start_matches('#'),16).unwrap_or(0);[(n>>16) as u8,(n>>8) as u8,n as u8]})}
    pub fn choice_y(&self)->i32 {if self.y>=48 {self.y-40}else{self.y+56}}
    pub fn draw_frame(&self,fb:&mut FrameBuffer)->bool {
        let Some(frame)=&self.frame else{return false};
        let Some((24,24,pixels))=firered_data::studio_graphics::sprite_frame(&frame.asset,&frame.sprite,frame.frame) else{return false};
        // 8px corners stay fixed; the middle patch repeats without scaling.
        for y in 0..48usize {let sy=if y<8{y}else if y>=40{16+y-40}else{8+(y-8)%8};
            for x in 0..240usize {let sx=if x<8{x}else if x>=232{16+x-232}else{8+(x-8)%8};let p=&pixels[(sy*24+sx)*4..][..4];
                if p[3]!=0{fb.set_pixel(x as u32,(self.y+y as i32) as u32,Rgba::rgb(p[0],p[1],p[2]));}
            }
        }true
    }
}
pub(crate) fn dialogue(signpost:bool)->Option<&'static DialogueStyle>{
    static DIALOGUE:OnceLock<Option<&'static DialogueStyle>>=OnceLock::new();
    static SIGNPOST:OnceLock<Option<&'static DialogueStyle>>=OnceLock::new();
    if signpost {
        *SIGNPOST.get_or_init(||match scenes().get("signpost"){Some(Scene::Window(s)) if s.enabled=>Some(s),_=>None})
    } else {
        *DIALOGUE.get_or_init(||match scenes().get("dialogue"){Some(Scene::Window(s)) if s.enabled=>Some(s),_=>None})
    }
}
#[derive(serde::Deserialize)]
struct Document {scenes:BTreeMap<String,Scene>}
fn scenes()-> &'static BTreeMap<String,Scene> {
    #[cfg(target_os = "none")]
    {
        static EMPTY: BTreeMap<String, Scene> = BTreeMap::new();
        return &EMPTY;
    }
    #[cfg(not(target_os = "none"))]
    {
        static DOC:OnceLock<Document>=OnceLock::new();
        &DOC.get_or_init(||{
            let raw = include_str!("../../../assets/editor/ui-scenes.json");
            if !raw.contains("\"enabled\": true") && !raw.contains("\"enabled\":true") {
                return Document { scenes: BTreeMap::new() };
            }
            serde_json::from_str(raw).expect("validated interface scenes")
        }).scenes
    }
}
fn color(hex:&str,fade:([u8;3],u32))->Rgba {
    let n=u32::from_str_radix(hex.trim_start_matches('#'),16).unwrap_or(0);
    faded([(n>>16) as u8,(n>>8) as u8,n as u8],fade)
}
fn faded(base:[u8;3],fade:([u8;3],u32))->Rgba {
    let amount=fade.1.min(16);
    let c=std::array::from_fn::<_,3,_>(|i|((u32::from(base[i])*(16-amount)+u32::from(fade.0[i])*amount)/16) as u8);
    Rgba::new(c[0],c[1],c[2],255)
}
pub(crate) fn draw(name:&str,fb:&mut FrameBuffer,frame:u32,fade:([u8;3],u32))->bool {
    let Some(Scene::Title(scene))=scenes().get(name) else{return false};
    if !scene.enabled{return false;}
    draw_scene(scene,fb,frame,fade,None,None);true
}
fn draw_scene(scene:&TitleScene,fb:&mut FrameBuffer,frame:u32,fade:([u8;3],u32),images:Option<&firered_data::studio_graphics::PreviewSprites>,values:Option<&BTreeMap<String,u16>>) {
    fb.clear(color(&scene.background,fade));
    for layer in &scene.layers {
        match layer {
            Layer::Image{x,y,asset,sprite,frame:initial,scale,animation}=>{
                let selected=animation.as_ref().map_or(*initial,|a|a.frame_at(frame,*initial));
                let Some((w,_,pixels))=(match images{Some(p)=>p.sprite_frame(asset,sprite,selected),None=>firered_data::studio_graphics::sprite_frame(asset,sprite,selected)}) else {continue;};
                for (i,p) in pixels.chunks_exact(4).enumerate(){if p[3]==0{continue;}let c=faded([p[0],p[1],p[2]],fade);
                    for sy in 0..*scale {for sx in 0..*scale {let px=x+(i%w) as u32*scale+sx;let py=y+(i/w) as u32*scale+sy;
                        if px<240&&py<160{fb.set_pixel(px,py,c);}
                    }}
                }
            }
            Layer::Rect{x,y,width,height,color:hex}=>{
                let c=color(hex,fade);for py in *y..y.saturating_add(*height).min(160){for px in *x..x.saturating_add(*width).min(240){fb.set_pixel(px,py,c);}}
            }
            Layer::Text{x,y,text,color:hex,scale,blink,binding}=>{
                let resolved=binding.as_ref().map(|b|format!("{}{}{}",text,values.and_then(|v|v.get(&b.var)).copied().unwrap_or(0),b.suffix));
                let text=resolved.as_deref().unwrap_or(text);
                if *blink>0&&(frame/blink)%2==1{continue;}
                let c=color(hex,fade);let mut dx=*x;
                for ch in text.chars(){let Some(code)=LatinFont::code_char(ch) else {continue;};
                    for gy in 0..16 {for gx in 0..16 {if LatinFont::shade(code,gx,gy)!=1{continue;}for sy in 0..*scale {for sx in 0..*scale {
                        let px=dx+gx as u32*scale+sx;let py=y+gy as u32*scale+sy;if px<240&&py<160 {fb.set_pixel(px,py,c);}
                    }}}}
                    dx+=LatinFont::width(code) as u32*scale;
                }
            }
        }
    }
}

#[derive(serde::Deserialize)]
pub(crate) struct PartyStyle {enabled:bool,layouts:BTreeMap<String,Vec<BagPoint>>,colors:BTreeMap<String,String>}
pub(crate) fn party_menu()->Option<&'static PartyStyle>{
    static S:OnceLock<Option<&'static PartyStyle>>=OnceLock::new();
    *S.get_or_init(||match scenes().get("party_menu"){Some(Scene::Party(s)) if s.enabled=>Some(s),_=>None})
}
impl PartyStyle {
    pub fn origin(&self,layout:firered_data::party_menu::Layout,slot:usize)->(i32,i32){
        let key=match layout{firered_data::party_menu::Layout::Single=>"single",firered_data::party_menu::Layout::Double=>"double"};
        self.layouts.get(key).and_then(|v|v.get(slot)).map(|p|(p.x,p.y)).unwrap_or_else(||layout.window_origin(slot))
    }
    pub fn colour(&self,c:[u8;3])->[u8;3]{
        static PALETTE:OnceLock<BTreeMap<u32,[u8;3]>>=OnceLock::new();
        let map=PALETTE.get_or_init(||self.colors.iter().map(|(k,v)|{let p=color(v,([0,0,0],0));(u32::from_str_radix(&k[1..],16).unwrap_or(0),[p.r,p.g,p.b])}).collect());
        let key=(c[0] as u32)<<16|(c[1] as u32)<<8|c[2] as u32;map.get(&key).copied().unwrap_or(c)
    }
}
pub(crate) fn party_colour(c:[u8;3])->[u8;3]{party_menu().map(|s|s.colour(c)).unwrap_or(c)}

#[derive(serde::Deserialize)]
pub(crate) struct SummaryStyle { enabled:bool, pub portrait:BagPoint, pub page_titles:BTreeMap<String,String>, colors:BTreeMap<String,String> }
pub(crate) fn summary()->Option<&'static SummaryStyle>{
    static S:OnceLock<Option<&'static SummaryStyle>>=OnceLock::new();
    *S.get_or_init(||match scenes().get("summary"){Some(Scene::Summary(s)) if s.enabled=>Some(s),_=>None})
}
impl SummaryStyle {
    pub fn colour(&self,c:[u8;3])->[u8;3]{
        static PALETTE:OnceLock<BTreeMap<u32,[u8;3]>>=OnceLock::new();
        let map=PALETTE.get_or_init(||self.colors.iter().map(|(k,v)|{let p=color(v,([0,0,0],0));(u32::from_str_radix(&k[1..],16).unwrap_or(0),[p.r,p.g,p.b])}).collect());
        let key=(c[0] as u32)<<16|(c[1] as u32)<<8|c[2] as u32;map.get(&key).copied().unwrap_or(c)
    }
}

#[derive(serde::Deserialize)]
pub(crate) struct PcGrid {pub x:i32,pub y:i32,pub dx:i32,pub dy:i32}
#[derive(serde::Deserialize)]
pub(crate) struct PcStyle {enabled:bool,pub box_grid:PcGrid,pub portrait:BagPoint,pub scroll_background:bool,colors:BTreeMap<String,String>}
pub(crate) fn pc_storage()->Option<&'static PcStyle>{
    static S:OnceLock<Option<&'static PcStyle>>=OnceLock::new();
    *S.get_or_init(||match scenes().get("pc_storage"){Some(Scene::Pc(s)) if s.enabled=>Some(s),_=>None})
}
pub(crate) fn pc_slot(slot:usize)->(i32,i32){
    let (x,y,dx,dy)=pc_storage().map(|s|(s.box_grid.x,s.box_grid.y,s.box_grid.dx,s.box_grid.dy)).unwrap_or((84,28,24,24));
    (x+dx*(slot%6) as i32,y+dy*(slot/6) as i32)
}
pub(crate) fn pc_colour(c:[u8;3])->Rgba{
    let Some(s)=pc_storage() else{return Rgba::new(c[0],c[1],c[2],255)};
    static PALETTE:OnceLock<BTreeMap<u32,[u8;3]>>=OnceLock::new();
    let map=PALETTE.get_or_init(||s.colors.iter().map(|(k,v)|{let p=color(v,([0,0,0],0));(u32::from_str_radix(&k[1..],16).unwrap_or(0),[p.r,p.g,p.b])}).collect());
    let key=(c[0] as u32)<<16|(c[1] as u32)<<8|c[2] as u32;let p=map.get(&key).copied().unwrap_or(c);Rgba::new(p[0],p[1],p[2],255)
}

#[derive(Clone,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CardLayout {enabled:bool,card_maps:BTreeMap<String,Vec<u16>>,#[serde(default)] card_positions:BTreeMap<String,CardPoint>}
#[derive(Clone,serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CardPoint {x:i32,y:i32}
impl CardLayout {
    pub(crate) fn from_json(raw:&str)->Result<Self,String>{
        let value:Self=serde_json::from_str(raw).map_err(|e|e.to_string())?;
        if value.card_maps.len()!=3||["background","front","back"].iter().any(|key|value.card_maps.get(*key).is_none_or(|cells|cells.len()!=600||cells.iter().any(|e|e&1023>=192||e>>12>4))){return Err("Invalid trainer card tilemap".into());}
        for (key,p) in &value.card_positions {
            let (w,h)=match key.as_str(){"front_name"=>(120,16),"front_id"=>(80,16),"front_money"|"front_time"=>(116,16),"front_dex"=>(148,16),"front_portrait"=>(64,64),"back_name"=>(84,16),"back_hof"|"back_links"|"back_trades"|"back_union"|"back_berry"=>(216,16),_=>return Err("Unknown trainer card control".into())};
            if p.x<0||p.y<0||p.x.checked_add(w).is_none_or(|x|x>240)||p.y.checked_add(h).is_none_or(|y|y>160){return Err("Trainer card control outside screen".into());}
        }
        Ok(value)
    }
}
pub(crate) fn card_position(key:&str,x:i32,y:i32,draft:Option<&CardLayout>)->(i32,i32){
    let style=draft.or_else(||match scenes().get("trainer_card"){Some(Scene::Card(s))=>Some(s),_=>None});
    style.filter(|s|s.enabled).and_then(|s|s.card_positions.get(key)).map(|p|(p.x,p.y)).unwrap_or((x,y))
}
pub(crate) fn card_tilemap(key:&str,native:&'static [u8],draft:Option<&CardLayout>)->std::borrow::Cow<'static,[u8]> {
    let style=draft.or_else(||match scenes().get("trainer_card"){Some(Scene::Card(s))=>Some(s),_=>None});
    if let Some(style)=style {
        if style.enabled {
            if let Some(cells)=style.card_maps.get(key).filter(|v|v.len()==600&&v.iter().all(|e|e&1023<192&&e>>12<=4)) {
                return std::borrow::Cow::Owned(cells.iter().flat_map(|e|e.to_le_bytes()).collect());
            }
        }
    }
    std::borrow::Cow::Borrowed(native)
}

#[derive(serde::Deserialize)]
pub(crate) struct ShopStyle {enabled:bool,shop_positions:BTreeMap<String,BagPoint>,rows:BTreeMap<String,usize>,colors:BTreeMap<String,String>}
pub(crate) fn shop()->Option<&'static ShopStyle>{
    static S:OnceLock<Option<&'static ShopStyle>>=OnceLock::new();
    *S.get_or_init(||match scenes().get("shop"){Some(Scene::Shop(s)) if s.enabled=>Some(s),_=>None})
}
impl ShopStyle {
    pub fn color(&self,key:&str)->Rgba {color(self.colors.get(key).map(String::as_str).unwrap_or("#000000"),([0,0,0],0))}
}
pub(crate) fn shop_position(key:&str,x:i32,y:i32)->(i32,i32){shop().and_then(|s|s.shop_positions.get(key)).map(|p|(p.x,p.y)).unwrap_or((x,y))}
pub(crate) fn shop_rows(tm:bool)->usize {shop().and_then(|s|s.rows.get(if tm{"tm"}else{"normal"})).copied().unwrap_or(if tm{5}else{6})}

#[derive(serde::Deserialize)]
pub(crate) struct ActionStyle {enabled:bool,pub action_origin:BagPoint,pub labels:BTreeMap<String,String>,colors:BTreeMap<String,String>}
pub(crate) fn battle_actions()->Option<&'static ActionStyle>{
    static S:OnceLock<Option<&'static ActionStyle>>=OnceLock::new();
    *S.get_or_init(||match scenes().get("battle_actions"){Some(Scene::Actions(s)) if s.enabled=>Some(s),_=>None})
}
impl ActionStyle {
    pub fn colour(&self,c:Rgba)->Rgba {
        static PALETTE:OnceLock<BTreeMap<u32,[u8;3]>>=OnceLock::new();
        let map=PALETTE.get_or_init(||self.colors.iter().map(|(k,v)|{let p=color(v,([0,0,0],0));(u32::from_str_radix(&k[1..],16).unwrap_or(0),[p.r,p.g,p.b])}).collect());
        let key=(c.r as u32)<<16|(c.g as u32)<<8|c.b as u32;
        map.get(&key).map(|p|Rgba::rgb(p[0],p[1],p[2])).unwrap_or(c)
    }
}

#[cfg(test)]
mod animation_tests {
    use super::*;
    #[test]
    fn image_animation_timing_modes_and_legacy_layers() {
        let mut a=ImageAnimation{frames:vec![2,0,1],ticks:2,delay:3,mode:ImageAnimationMode::Loop};
        assert_eq!((0..11).map(|t|a.frame_at(t,9)).collect::<Vec<_>>(),vec![9,9,9,2,2,0,0,1,1,2,2]);
        a.mode=ImageAnimationMode::Once;
        assert_eq!(a.frame_at(100,9),1);
        a.mode=ImageAnimationMode::PingPong;
        assert_eq!((0..9).map(|t|a.frame_at(3+t*2,9)).collect::<Vec<_>>(),vec![2,0,1,0,2,0,1,0,2]);
        a.frames=vec![4];assert_eq!(a.frame_at(u32::MAX,9),4);
        let old:Layer=serde_json::from_str(r#"{"kind":"image","x":0,"y":0,"asset":"a","sprite":"b","frame":1,"scale":1}"#).unwrap();
        assert!(matches!(old,Layer::Image{animation:None,..}));
    }
}

#[cfg(test)]
mod interface_tests {
    use super::*;
    use dotzuki_renderer::input::GbButton;
    #[test]
    fn variable_text_matches_static_glyphs_and_reopens_with_new_value() {
        let mut value=serde_json::json!({"kind":"interface","layout":{"enabled":true,"background":"#183040","layers":[{"kind":"text","x":10,"y":10,"text":"COUNT: ","color":"#FFFFFF","scale":1,"blink":0,"binding":{"var":"VAR_UI_COUNT","suffix":" / 9"}}]},"buttons":[{"id":"CLOSE","label":"CLOSE","x":10,"y":120,"width":80,"height":24,"result":0}],"initial":0,"cancel_result":127,"colors":{"button":"#304858","selected":"#587868","text":"#FFFFFF","border":"#A0B8C0"}});
        let mut dynamic=InterfaceState::from_value(&value).unwrap();assert_eq!(dynamic.value_names().collect::<Vec<_>>(),vec!["VAR_UI_COUNT"]);
        for number in [0,3,65535] {
            dynamic.resolve_conditions(|_|false,|_|number);
            let mut fixed=value.clone();fixed["layout"]["layers"][0].as_object_mut().unwrap().remove("binding");fixed["layout"]["layers"][0]["text"]=serde_json::json!(format!("COUNT: {number} / 9"));let fixed=InterfaceState::from_value(&fixed).unwrap();
            let mut a=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);let mut b=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);dynamic.draw(&mut a);fixed.draw(&mut b);assert_eq!(a.data,b.data);
        }
        value["layout"]["layers"][0]["x"]=serde_json::json!(230);assert!(InterfaceState::from_value(&value).is_err());
    }
    #[test]
    fn spatial_interface_navigation_follows_layout_not_order() {
        let buttons=vec![(110,90),(10,20),(110,20),(10,90)].into_iter().enumerate().map(|(i,(x,y))|InterfaceButton{id:format!("B{i}"),label:"OK".into(),x,y,width:80,height:24,result:i as u16,description:String::new(),condition:None,disabled:false}).collect::<Vec<_>>();
        assert_eq!(spatial_focus(&buttons,1,GbButton::Right),2);
        assert_eq!(spatial_focus(&buttons,1,GbButton::Down),3);
        assert_eq!(spatial_focus(&buttons,0,GbButton::Up),2);
        assert_eq!(spatial_focus(&buttons,0,GbButton::Left),3);
        assert_eq!(spatial_focus(&buttons,0,GbButton::Right),0);
        assert_eq!(spatial_focus(&buttons,1,GbButton::Up),1);
        assert_eq!(spatial_focus(&buttons[..1],0,GbButton::Down),0);
        let mut value=serde_json::json!({"kind":"interface","layout":{"enabled":true,"background":"#183040","layers":[]},"buttons":[{"id":"A","label":"OK","x":10,"y":20,"width":80,"height":24,"result":42},{"id":"B","label":"OK","x":110,"y":20,"width":80,"height":24,"result":9}],"initial":0,"navigation":"spatial","cancel_result":127,"colors":{"button":"#304858","selected":"#587868","text":"#FFFFFF","border":"#A0B8C0"}});
        let mut state=InterfaceState::from_value(&value).unwrap();
        state.update(&[GbButton::Down]);assert_eq!(state.update(&[GbButton::A]),Some(42));
        state.update(&[GbButton::Right]);assert_eq!(state.update(&[GbButton::A]),Some(9));
        state.update(&[GbButton::Right]);assert_eq!(state.update(&[GbButton::A]),Some(9));
        value["navigation"]=serde_json::json!("invalid");assert!(InterfaceState::from_value(&value).is_err());
    }
    #[test]
    fn scrolling_interface_tracks_focus_wraps_and_clips() {
        let mut value=serde_json::json!({"kind":"interface","layout":{"enabled":true,"background":"#183040","layers":[]},"buttons":[],"initial":18,"navigation":"list","list_layout":{"x":20,"y":20,"width":200,"row_height":24,"rows":3},"cancel_result":127,"colors":{"button":"#304858","selected":"#587868","text":"#FFFFFF","border":"#A0B8C0"}});
        value["buttons"]=serde_json::json!((0..20).map(|i|serde_json::json!({"id":format!("B{i}"),"label":"OK","x":0,"y":120,"width":80,"height":24,"result":i})).collect::<Vec<_>>());
        let mut state=InterfaceState::from_value(&value).unwrap();
        assert_eq!((state.cursor,state.top),(18,16));
        state.scene.buttons[19].disabled=true;
        state.update(&[GbButton::Down]);assert_eq!((state.cursor,state.top),(0,0));
        state.update(&[GbButton::Up]);assert_eq!((state.cursor,state.top),(18,16));
        assert_eq!(state.update(&[GbButton::A]),Some(18));
        assert_eq!(state.update(&[GbButton::B]),Some(127));
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);state.draw(&mut fb);
        assert_eq!(fb.get_pixel(30,85),Some(Rgba::rgb(88,120,104)));
        assert_eq!(fb.get_pixel(30,100),Some(Rgba::rgb(24,48,64)));
        assert_eq!(fb.get_pixel(30,130),Some(Rgba::rgb(24,48,64)));
        value["list_layout"]["rows"]=serde_json::json!(1);
        let state=InterfaceState::from_value(&value).unwrap();state.draw(&mut fb);
        assert_eq!(fb.get_pixel(213,23),Some(Rgba::rgb(255,255,255)));
        assert_eq!(fb.get_pixel(213,40),Some(Rgba::rgb(255,255,255)));
        assert_eq!(state.debug_snapshot()["top"],18);
        for invalid in [serde_json::Value::Null,serde_json::json!({"x":20,"y":20,"width":200,"row_height":24,"rows":0}),serde_json::json!({"x":20,"y":20,"width":200,"row_height":24,"rows":8})] {
            let mut bad=value.clone();bad["list_layout"]=invalid;assert!(InterfaceState::from_value(&bad).is_err());
        }
        value["navigation"]=serde_json::json!("spatial");assert!(InterfaceState::from_value(&value).is_err());
        value.as_object_mut().unwrap().remove("list_layout");assert!(InterfaceState::from_value(&value).is_err());
    }
    #[test]
    fn selection_details_follow_focus_and_validate_bounds() {
        let mut value=serde_json::json!({"kind":"interface","layout":{"enabled":true,"background":"#183040","layers":[]},"buttons":[{"id":"A","label":"YES","description":"FIRST\nQUEST","x":10,"y":120,"width":80,"height":24,"result":42},{"id":"B","label":"NO","description":"SECOND","x":110,"y":120,"width":80,"height":24,"result":9}],"details":{"x":20,"y":20,"width":200,"height":32,"color":"#FFFFFF"},"initial":0,"cancel_result":127,"colors":{"button":"#304858","selected":"#587868","text":"#FFFFFF","border":"#A0B8C0"}});
        let mut state=InterfaceState::from_value(&value).unwrap();
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);state.draw(&mut fb);
        let before=fb.data.clone();state.update(&[GbButton::Down]);state.draw(&mut fb);assert_ne!(before,fb.data);
        let mut fixed=value.clone();fixed.as_object_mut().unwrap().remove("details");fixed["initial"]=serde_json::json!(1);fixed["layout"]["layers"]=serde_json::json!([{"kind":"text","x":20,"y":20,"text":"SECOND","color":"#FFFFFF","scale":1,"blink":0}]);
        let mut expected=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);InterfaceState::from_value(&fixed).unwrap().draw(&mut expected);assert_eq!(fb.data,expected.data);
        for details in [serde_json::Value::Null,serde_json::json!({"x":20,"y":20,"width":200,"height":16,"color":"#FFFFFF"})]{let mut bad=value.clone();bad["details"]=details;assert!(InterfaceState::from_value(&bad).is_err());}
        value["buttons"][0]["description"]=serde_json::Value::Null;assert!(InterfaceState::from_value(&value).is_err());
    }
    #[test]
    fn authored_interface_renders_focus_and_returns_choices() {
        let value=serde_json::json!({"kind":"interface","layout":{"enabled":true,"background":"#183040","layers":[{"kind":"rect","x":0,"y":0,"width":8,"height":8,"color":"#FF8800"}]},"buttons":[{"id":"FIRST","label":"YES","x":10,"y":40,"width":80,"height":24,"result":42},{"id":"SECOND","label":"NO","x":110,"y":40,"width":80,"height":24,"result":9}],"initial":0,"cancel_result":127,"colors":{"button":"#304858","selected":"#587868","text":"#FFFFFF","border":"#A0B8C0"}});
        let scene:Scene=serde_json::from_value(value).unwrap();
        let Scene::Interface(scene)=scene else{panic!("custom scene must not deserialize as a title")};
        let mut state=InterfaceState{values:BTreeMap::new(),cursor:scene.initial,top:0,scene,frame:0,images:None};
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        state.draw(&mut fb);
        assert_eq!(fb.get_pixel(2,2),Some(Rgba::rgb(255,136,0)));
        assert_eq!(fb.get_pixel(80,60),Some(Rgba::rgb(88,120,104)));
        assert_eq!(fb.get_pixel(180,60),Some(Rgba::rgb(48,72,88)));
        assert_eq!(state.update(&[GbButton::Right]),None);state.draw(&mut fb);
        assert_eq!(fb.get_pixel(180,60),Some(Rgba::rgb(88,120,104)));
        assert_eq!(state.update(&[GbButton::A]),Some(9));
        assert_eq!(state.update(&[GbButton::Down]),None);
        assert_eq!(state.update(&[GbButton::A]),Some(42));
        assert_eq!(state.update(&[GbButton::B]),Some(127));
        state.scene.cancel_result=None;
        assert_eq!(state.update(&[GbButton::B]),None);
        assert_eq!(state.update(&[GbButton::Left]),None);
        assert_eq!(state.cursor,1);
    }
}
