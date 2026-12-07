//! Actual shared OBJ storage, callback pool, image-copy queue and OAM.
//! The host invokes callbacks on these slots; published drawing reads the same
//! slots' queued OAM and actual OBJ-VRAM, never a send-out progress evaluator.
use super::api::SpriteFunction;
use crate::{move_anim::AffineAnim, sprite_anim::SpriteAnim};
use firered_data::{move_anim_gfx::AffineOp, sprite_anims::AnimCmd};

pub const CAPACITY: usize = 64;
pub const MAX_COPIES: usize = 64;
pub const OBJ_TILES: usize = 1024;
#[cfg(test)]
#[path = "image_original_tests.rs"]
mod image_original_tests;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Subsprite {
    pub x: i16, pub y: i16, pub width: u8, pub height: u8,
    pub tile_offset: u16, pub priority: u8,
}
#[derive(Clone, Debug)]
pub struct Slot {
    pub in_use: bool,
    pub callback: SpriteFunction, pub followup: SpriteFunction,
    pub data: [i16; 8],
    pub x: i16, pub y: i16, pub x2: i16, pub y2: i16,
    pub center_x: i16, pub center_y: i16,
    pub width: u8, pub height: u8,
    pub tile_num: u16, pub palette: u8, pub priority: u8, pub subpriority: u8,
    pub invisible: bool, pub affine_double: bool,pub semi_transparent:bool,pub obj_window:bool,
    pub affine_param: u16, pub matrix: Option<u8>,
    pub hflip: bool, pub vflip: bool,
    pub non_affine_matrix_low:u8,pub oam_hflip:bool,pub oam_vflip:bool,
    pub coord_offset: bool,
    pub using_sheet: bool, pub sheet_start: u16,
    pub frame_bytes: usize, pub frames: Vec<Vec<u8>>,
    /// gMonSpritesGfxPtr->sprites[b]: frame-image requests retain this LIVE
    /// bank identity until VBlank instead of cloning pixels at request time.
    pub image_bank: Option<u8>,
    pub image: SpriteAnim, pub image_program: Vec<AnimCmd>, pub image_paused: bool,
    pub image_flips: Vec<[bool;2]>,
    pub affine: Option<AffineAnim>,
    pub subsprites: Vec<Subsprite>,
    /// SUBSPRITES_IGNORE_PRIORITY uses the parent's priority instead.
    pub subsprite_ignore_priority: bool,
    oam_x: u16, oam_y: u8,
}
impl Default for Slot {
    fn default() -> Self {
        // sDummySprite (the native unused slot participates in SortSprites).
        Self {
            in_use: false, callback: SpriteFunction::Dummy, followup: SpriteFunction::Dummy,
            data: [0;8], x:304,y:160,x2:0,y2:0, center_x:0,center_y:0,
            width:8,height:8,tile_num:0,palette:0,priority:3,subpriority:255,
            invisible:false,affine_double:false,semi_transparent:false,obj_window:false,affine_param:0,matrix:None,
            hflip:false,vflip:false,non_affine_matrix_low:0,oam_hflip:false,oam_vflip:false,coord_offset:false,using_sheet:true,sheet_start:0,
            frame_bytes:0,frames:Vec::new(),image_bank:None,image:SpriteAnim::new(),
            image_program:vec![AnimCmd::End],image_paused:false,image_flips:Vec::new(),affine:None,
            subsprites:Vec::new(),subsprite_ignore_priority:false,oam_x:304,oam_y:160,
        }
    }
}
impl Slot {
    pub fn new(width:u8,height:u8,x:i16,y:i16,subpriority:u8) -> Self {
        Self {in_use:true,width,height,x,y,subpriority,
            center_x:-(i16::from(width)/2),center_y:-(i16::from(height)/2),
            ..Self::default()}
    }
    pub fn start_image(&mut self,program:Vec<AnimCmd>) {
        self.image.native_start();self.image_program=program;
    }
    pub fn start_affine(
        &mut self,
        program: impl Into<std::borrow::Cow<'static, [AffineOp]>>,
        number: usize,
    ) {
        if let Some(owner)=self.affine.as_mut() {owner.start(program,number);}
        else {self.affine=Some(AffineAnim::new_variant(program,number));}
    }
    pub fn set_affine_double(&mut self,double:bool) {
        self.affine_double=double;
        let n=if double {2}else{1};
        self.center_x=-(i16::from(self.width)/2)*n;
        self.center_y=-(i16::from(self.height)/2)*n;
    }
    fn sort_y(&self)->i16 {
        let mut y=i16::from(self.oam_y);
        if y>=160 {y-=256;}
        // Source's size3 square/vertical-double correction. All migrated
        // double-affine mons are 64x64; vertical32x64 is retained as well.
        if self.affine_double && matches!((self.width,self.height),(64,64)|(32,64)) && y>128 {y-=256;}
        y
    }
}
#[derive(Clone, Debug)]
pub struct Oam {
    pub sprite:u8,pub x:u16,pub y:u8,pub width:u8,pub height:u8,
    pub tile:u16,pub palette:u8,pub priority:u8,pub semi_transparent:bool,pub obj_window:bool,
    pub hflip:bool,pub vflip:bool,pub affine_double:bool,pub matrix:Option<u8>,
}
#[derive(Clone)]
enum CopySource {ImageBank{bank:u8,frame:usize},ImmutableFrame(Vec<u8>)}
#[derive(Clone)]
struct CopyRequest {offset:usize,source:CopySource}

pub struct Pool {
    pub slots:Box<[Slot;CAPACITY+1]>,
    pub matrices:[[i16;4];32],pub matrix_used:[bool;32],
    /// CPU image requests target the actual OBJ VRAM published at VBlank.
    pub obj_vram:Box<[u8;OBJ_TILES*32]>,
    pub image_banks:[Vec<Vec<u8>>;4],
    tile_used:Box<[bool;OBJ_TILES]>,
    pub order:[u8;CAPACITY],pub queued_oam:Vec<Oam>,pub published_oam:Vec<Oam>,
    pub queued_matrices:[[i16;4];32],pub published_matrices:[[i16;4];32],
    copies:Vec<CopyRequest>,copies_ready:bool,
    pub coord_offset:[i16;2],pub oam_load_disabled:bool,
}
impl Default for Pool {
    fn default()->Self {
        let slots: Box<[Slot; CAPACITY + 1]> = (0..CAPACITY + 1)
            .map(|_| Slot::default())
            .collect::<Vec<_>>()
            .into_boxed_slice()
            .try_into()
            .unwrap_or_else(|_| unreachable!());
        let obj_vram: Box<[u8; OBJ_TILES * 32]> = vec![0u8; OBJ_TILES * 32]
            .into_boxed_slice()
            .try_into()
            .unwrap_or_else(|_| unreachable!());
        let tile_used: Box<[bool; OBJ_TILES]> = vec![false; OBJ_TILES]
            .into_boxed_slice()
            .try_into()
            .unwrap_or_else(|_| unreachable!());
        Self {slots,
            matrices:[[256,0,0,256];32],matrix_used:[false;32],obj_vram,
            image_banks:std::array::from_fn(|_|vec![vec![0;2048]]),
            tile_used,order:std::array::from_fn(|i|i as u8),
            queued_oam:Vec::new(),published_oam:Vec::new(),
            queued_matrices:[[256,0,0,256];32],published_matrices:[[256,0,0,256];32],
            copies:Vec::new(),copies_ready:false,coord_offset:[0;2],oam_load_disabled:false}
    }
}
impl Pool {
    pub fn reset(&mut self) {*self=Self::default();}
    /// Source ResetSpriteData resets CPU allocators/OAM, preserving real VRAM,
    /// image buffers and already-published OAM until the owning DMA runs.
    pub fn reset_cpu_sprite_data(&mut self){
        for slot in self.slots.iter_mut() { *slot = Slot::default(); }
        self.order=std::array::from_fn(|i|i as u8);
        self.queued_oam.clear();self.queued_matrices=[[0;4];32];
        self.copies.clear();self.copies_ready=false;self.matrix_used.fill(false);
        self.matrices=[[256,0,0,256];32];self.tile_used.fill(false);self.coord_offset=[0;2];
    }
    pub fn slot(&self,id:u8)->&Slot {&self.slots[usize::from(id)]}
    pub fn slot_mut(&mut self,id:u8)->&mut Slot {&mut self.slots[usize::from(id)]}
    pub fn create(&mut self,mut slot:Slot)->u8 {
        let Some(id)=self.slots.iter().take(CAPACITY).position(|s|!s.in_use) else {return 64;};
        if !slot.using_sheet {
            let count=slot.frame_bytes/32;
            let Some(tile)=self.alloc_tiles(count) else {return 64;};
            slot.tile_num=tile;slot.sheet_start=0;
        }
        slot.in_use=true;self.slots[id]=slot;id as u8
    }
    pub fn create_at_end(&mut self,mut slot:Slot)->u8 {
        let Some(id)=self.slots.iter().take(CAPACITY).rposition(|s|!s.in_use) else {return 64;};
        if !slot.using_sheet {
            let Some(tile)=self.alloc_tiles(slot.frame_bytes/32) else {return 64;};
            slot.tile_num=tile;slot.sheet_start=0;
        }
        slot.in_use=true;self.slots[id]=slot;id as u8
    }
    pub fn destroy(&mut self,id:u8) {
        let slot=&self.slots[usize::from(id)];
        if slot.in_use {
            if !slot.using_sheet {
                let start=usize::from(slot.tile_num);let end=start+slot.frame_bytes/32;
                self.tile_used[start..end].fill(false);
            }
            // DestroySprite does not free a separately allocated affine matrix.
            self.slots[usize::from(id)]=Slot::default();
        }
    }
    pub fn alloc_tiles(&mut self,count:usize)->Option<u16> {
        if count==0 {self.tile_used.fill(false);return Some(0);}
        if count>OBJ_TILES {return None;}
        let start=(0..=OBJ_TILES-count).find(|&i|self.tile_used[i..i+count].iter().all(|&b|!b))?;
        self.tile_used[start..start+count].fill(true);Some(start as u16)
    }
    pub fn free_tiles(&mut self,start:u16,count:usize) {self.tile_used[usize::from(start)..usize::from(start)+count].fill(false);}
    pub fn load_sheet(&mut self,bytes:&[u8])->Option<u16> {
        let start=self.alloc_tiles(bytes.len()/32)?;
        // Native LoadSpriteSheet/LoadCompressedSpriteSheet copy immediately;
        // only frame-image requests use the deferred request queue.
        let off=usize::from(start)*32;self.obj_vram[off..off+bytes.len()].copy_from_slice(bytes);Some(start)
    }
    /// RequestSpriteCopy for callback-owned image animations (mon icons).
    /// Uses the same bounded queue as ordinary AnimateSprite image requests.
    pub(crate) fn request_frame_copy(&mut self, id: u8, frame: usize) {
        if self.copies.len() == MAX_COPIES { return; }
        let sprite = self.slot(id);
        assert!(!sprite.using_sheet);
        let source = CopySource::ImmutableFrame(sprite.frames[frame].clone());
        let offset = usize::from(sprite.tile_num) * 32;
        self.copies.push(CopyRequest { offset, source });
    }
    pub fn alloc_matrix(&mut self)->u8 {
        let Some(id)=self.matrix_used.iter().position(|&v|!v) else {return 0xff;};
        self.matrix_used[id]=true;self.matrices[id]=[256,0,0,256];id as u8
    }
    pub fn free_matrix(&mut self,sprite:u8) {
        if let Some(matrix)=self.slot(sprite).matrix {
            self.matrix_used[usize::from(matrix)]=false;
            self.slot_mut(sprite).matrix=None;
        }
    }
    /// Called immediately after the slot's real callback in ascending ID order.
    /// The outer Host owns callback dispatch, so creation/destruction is live.
    pub fn animate_one(&mut self,id:u8) {
        let s=self.slot_mut(id);if !s.in_use {return;}
        let delay_before=s.image.native_delay();
        let beginning=s.image.native_beginning();
        s.image.native_tick(&s.image_program,s.image_paused);
        let entered=beginning || (delay_before==0&&!s.image_paused);
        let image=s.image.image(&s.image_program);
        let copy=if entered && !s.image.ended() {
            image.and_then(|value| {
                if s.using_sheet {s.tile_num=s.sheet_start.wrapping_add(value as u16)&0x3ff;None}
                else {let frame=usize::try_from(value).expect("native nonnegative image");
                    Some((usize::from(s.tile_num)*32,if let Some(bank)=s.image_bank {CopySource::ImageBank{bank,frame}}
                         else{CopySource::ImmutableFrame(s.frames[frame].clone())}))}
            })
        } else {None};
        // AnimCmd_end backs up the image cursor but does not rewrite OAM
        // flip bits. A callback's matrixNum change (e.g. a sweat droplet)
        // must survive the repeated end command on subsequent frames.
        if s.matrix.is_none()&&image.is_some()&&!s.image.ended() {
            let[h,v]=s.image_flips.get(s.image.cmd_index()as usize).copied().unwrap_or([false,false]);
            s.oam_hflip=h^s.hflip;s.oam_vflip=v^s.vflip;
        }
        let matrix=if let Some(a)=s.affine.as_mut() {
            let writes=a.native_tick_writes_matrix();let(a,b,c,d)=a.matrix();
            s.matrix.filter(|_|writes).map(|id|(id,[a as i16,b as i16,c as i16,d as i16]))
        }else{None};
        if let Some((offset,source))=copy {
            if self.copies.len()<MAX_COPIES {self.copies.push(CopyRequest{offset,source});}
        }
        if let Some((id,value))=matrix {self.matrices[usize::from(id)]=value;}
    }
    pub fn build_oam_buffer(&mut self) {
        for slot in &mut self.slots[..] {
            if slot.in_use&&!slot.invisible {
                let ox=if slot.coord_offset {self.coord_offset[0]}else{0};
                let oy=if slot.coord_offset {self.coord_offset[1]}else{0};
                slot.oam_x=slot.x.wrapping_add(slot.x2).wrapping_add(slot.center_x).wrapping_add(ox) as u16&0x1ff;
                slot.oam_y=slot.y.wrapping_add(slot.y2).wrapping_add(slot.center_y).wrapping_add(oy) as u8;
            }
        }
        // Stable native priority/Y insertion sort over the persistent order.
        // Guard j before loading j-1: the original C does one dead negative
        // index read at j=0 (documented UB), which has no portable value.
        for i in 1..CAPACITY {
            let mut j=i;
            while j>0 {
                let a=self.slot(self.order[j-1]);let b=self.slot(self.order[j]);
                let pa=u16::from(a.subpriority)|(u16::from(a.priority)<<8);
                let pb=u16::from(b.subpriority)|(u16::from(b.priority)<<8);
                if !(pa>pb || (pa==pb&&a.sort_y()<b.sort_y())) {break;}
                self.order.swap(j,j-1);j-=1;
            }
        }
        self.queued_oam.clear();
        for id in self.order {
            let s=self.slot(id);if !s.in_use||s.invisible {continue;}
            let entries=if s.subsprites.is_empty() {
                vec![Oam{sprite:id,x:s.oam_x,y:s.oam_y,width:s.width,height:s.height,
                    tile:s.tile_num,palette:s.palette,priority:s.priority,semi_transparent:s.semi_transparent,obj_window:s.obj_window,hflip:s.oam_hflip,vflip:s.oam_vflip,
                    affine_double:s.affine_double,matrix:s.matrix}]
            } else {
                let base_x=s.oam_x.wrapping_sub(s.center_x as u16);
                let base_y=i16::from(s.oam_y).wrapping_sub(s.center_y);
                s.subsprites.iter().map(|sub| {
                    let x=if s.oam_hflip {sub.x.wrapping_add(i16::from(sub.width)).wrapping_neg()}else{sub.x};
                    let y=if s.oam_vflip {sub.y.wrapping_add(i16::from(sub.height)).wrapping_neg()}else{sub.y};
                    Oam{sprite:id,x:base_x.wrapping_add(x as u16)&0x1ff,y:base_y.wrapping_add(y)as u8,
                        width:sub.width,height:sub.height,tile:s.tile_num.wrapping_add(sub.tile_offset)&0x3ff,
                        palette:s.palette,semi_transparent:s.semi_transparent,obj_window:s.obj_window,priority:if s.subsprite_ignore_priority{s.priority}else{sub.priority},
                        hflip:s.oam_hflip,vflip:s.oam_vflip,affine_double:s.affine_double,matrix:s.matrix}
                }).collect()
            };
            for entry in entries {if self.queued_oam.len()==64 {break;}self.queued_oam.push(entry);}
            if self.queued_oam.len()==64 {break;}
        }
        self.queued_matrices=self.matrices;self.copies_ready=true;
    }
    /// Real battle VBlank order: LoadOam, ProcessSpriteCopyRequests, palette.
    /// Caller transfers palettes after this function; draw never calls it.
    pub fn vblank(&mut self) {
        if !self.oam_load_disabled {
            self.published_oam.clone_from(&self.queued_oam);
            self.published_matrices=self.queued_matrices;
        }
        if self.copies_ready {
            for req in self.copies.drain(..) {
                let bytes=match &req.source {CopySource::ImageBank{bank,frame}=>&self.image_banks[usize::from(*bank)][*frame],CopySource::ImmutableFrame(bytes)=>bytes};
                self.obj_vram[req.offset..req.offset+bytes.len()].copy_from_slice(bytes);
            }
            self.copies_ready=false;
        }
    }
    pub fn draw(&self,fb:&mut dotzuki_engine::render::FrameBuffer,palettes:&super::palettes::Palettes) {
        use dotzuki_engine::render::Rgba;
        // Lower OAM index wins OBJ/OBJ ties, regardless OBJ priority. BG/OBJ
        // priority composition must be performed by the caller's BG planes.
        for o in self.published_oam.iter().rev() {
            if o.obj_window {continue;}
            let w=i32::from(o.width);let h=i32::from(o.height);
            let bw=if o.affine_double {w*2}else{w};let bh=if o.affine_double {h*2}else{h};
            let sx=if o.x>=256 {i32::from(o.x)-512}else{i32::from(o.x)};
            let sy=if o.y>=160 {i32::from(o.y)-256}else{i32::from(o.y)};
            for yy in 0..bh {for xx in 0..bw {
                let(u,v)=if let Some(matrix)=o.matrix {
                    let[a,b,c,d]=self.published_matrices[usize::from(matrix)];let rx=xx-bw/2;let ry=yy-bh/2;
                    (((i32::from(a)*rx+i32::from(b)*ry)>>8)+w/2,((i32::from(c)*rx+i32::from(d)*ry)>>8)+h/2)
                }else{(if o.hflip{w-1-xx}else{xx},if o.vflip{h-1-yy}else{yy})};
                let(x,y)=(sx+xx,sy+yy);if !(0..w).contains(&u)||!(0..h).contains(&v)||!(0..240).contains(&x)||!(0..160).contains(&y){continue;}
                let tile=usize::from(o.tile)+(v as usize/8)*(w as usize/8)+u as usize/8;
                let at=tile*32+(v as usize%8)*4+(u as usize%8)/2;
                let q=(self.obj_vram[at]>>((u as usize&1)*4))&15;if q==0 {continue;}
                let[r,g,b]=palettes.rgb(256+usize::from(o.palette)*16+usize::from(q));
                fb.set_pixel(x as u32,y as u32,Rgba::new(r,g,b,255));
            }}
        }
    }
}
