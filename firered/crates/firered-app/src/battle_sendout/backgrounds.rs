//! Same Opening-owned physical BG VRAM/GPU registers. No per-window screen.
use super::palettes::Palettes;
#[derive(Clone,Copy)]
pub struct GpuPlane {pub char_base:u8,pub map_base:u8,pub screen_size:u8,pub priority:u8}
pub struct Plane {
    pub char_base:u8,pub map_base:u8,pub cpu_map:Box<[u16;0x800]>,
    pub scroll:[i16;2],pub live_scroll:[i16;2],pub priority:u8,pub screen_size:u8,
    pub enabled:bool,pub gpu:GpuPlane,
}
impl Default for Plane {fn default()->Self{Self{char_base:0,map_base:28,cpu_map:Box::new([0;0x800]),
    scroll:[0;2],live_scroll:[0;2],priority:2,screen_size:1,enabled:false,gpu:GpuPlane{char_base:0,map_base:28,screen_size:1,priority:2}}}}
impl Plane {
    /// SetBgAttribute/ShowBg use the BG-manager saved config. In contrast,
    /// SetAnimBgAttribute edits only the hardware BGCNT. A later priority
    /// write only updates that config; the following ShowBg restores its
    /// original screen dimensions into BGCNT.
    pub fn sync_gpu_config(&mut self){self.gpu=GpuPlane{char_base:self.char_base,map_base:self.map_base,screen_size:self.screen_size,priority:self.priority};}
    pub fn set_priority(&mut self,value:u8){self.priority=value;}
    pub fn show(&mut self){self.enabled=true;self.sync_gpu_config();}
}
#[derive(Clone)]
enum Dma{CopyPlaneMap{bg:usize},CopyStaticTiles{destination:usize,bytes:&'static[u8]}}
pub struct Window{pub template:[u16;7],pub pixels:Vec<u8>}
pub struct Backgrounds{pub vram:Box<[u8;0x10000]>,pub planes:[Plane;4],queue:Vec<Dma>,pub windows:Vec<Window>,pub user_frame:Option<u8>,pub bldcnt:u16,pub bldalpha:u16,pub bldy:u16,pub window_registers:[u16;4],pub mosaic:u16,pub dispcnt:u16,pub winin:u16,pub winout:u16}
impl Default for Backgrounds{fn default()->Self{Self{vram:Box::new([0;0x10000]),planes:std::array::from_fn(|i|{let mut p=Plane::default();p.map_base=match i{0=>28,1=>30,2=>24,_=>26};p.char_base=if i==3{2}else{0};p.screen_size=if i==1||i==3{1}else{2};p.priority=if i==3{3}else if i==1{1}else{0};p.enabled=false;p.sync_gpu_config();p}),queue:Vec::new(),windows:Vec::new(),user_frame:None,bldcnt:0,bldalpha:0,bldy:0,window_registers:[0;4],mosaic:0,dispcnt:0x1f40,winin:0x3f,winout:0x3f}}}
#[path="reshow_window_templates.rs"]mod templates;
impl Backgrounds{
    pub fn allocate_window_buffers(&mut self){self.windows=templates::WINDOWS.iter().map(|&template|Window{template,pixels:vec![0;usize::from(template[3])*usize::from(template[4])*32]}).collect();}
    pub fn reshow_init_bgs_windows(&mut self){
        // ResetBgsAndClearDma3BusyFlags resets busy bits, not the global DMA
        // descriptor queue. An unconsumed old freed source is not cancelled.
        self.allocate_window_buffers();self.user_frame=None;
        for(i,p)in self.planes.iter_mut().enumerate(){
            p.char_base=if i==3{2}else{0};p.map_base=match i{0=>28,1=>30,2=>24,_=>26};
            p.screen_size=if i==1||i==3{1}else{2};p.priority=match i{1=>1,3=>3,_=>0};
            p.cpu_map.fill(0);p.scroll=[0;2];p.show();
        }
    }
    pub fn clear_bg_vram(&mut self){self.vram.fill(0);}
    pub fn reshow_action_cursor(&mut self,cursor:u8){
        let x=7*usize::from(cursor&1)+16;let y=35+usize::from(cursor&2);
        self.planes[2].cpu_map[y*32+x]=1;self.planes[2].cpu_map[(y+1)*32+x]=2;
        self.queue.push(Dma::CopyPlaneMap{bg:2});
    }
    pub fn interface_set_window_pals(&mut self){
        for(start,tiles,value)in[(0x240,9,15u8),(0x600,18,6u8)]{
            for byte in &mut self.vram[start..start+tiles*32]{
                if *byte&15==0{*byte|=value;}if *byte&240==0{*byte|=value<<4;}
            }
        }
    }
    pub fn vblank_registers(&mut self){for plane in &mut self.planes{plane.live_scroll=plane.scroll;}}
    pub fn pixel(&self,bg:usize,x:usize,y:usize)->Option<(u8,usize)>{
        let plane=&self.planes[bg];if !plane.enabled{return None;}
        let width=if plane.gpu.screen_size&1!=0{512}else{256};let height=if plane.gpu.screen_size&2!=0{512}else{256};
        let sx=(x as i32+i32::from(plane.live_scroll[0])).rem_euclid(width)as usize;
        let sy=(y as i32+i32::from(plane.live_scroll[1])).rem_euclid(height)as usize;
        let block=if plane.gpu.screen_size==2{sy/256}else{sx/256+(sy/256)*2};
        let index=usize::from(plane.gpu.map_base)*0x800+(block*1024+((sy%256)/8)*32+(sx%256)/8)*2;
        let entry=u16::from_le_bytes([self.vram[index],self.vram[index+1]]);
        let xx=if entry&0x400!=0{7-sx%8}else{sx%8};let yy=if entry&0x800!=0{7-sy%8}else{sy%8};
        let at=usize::from(plane.gpu.char_base)*0x4000+usize::from(entry&0x3ff)*32+yy*4+xx/2;let q=(self.vram[at]>>((xx&1)*4))&15;
        (q!=0).then_some((plane.gpu.priority,usize::from(entry>>12)*16+usize::from(q)))
    }
    pub fn global_dma_tail(&mut self){for job in self.queue.drain(..){match job{
        Dma::CopyPlaneMap{bg}=>{let at=usize::from(self.planes[bg].map_base)*0x800;for i in 0..0x800{self.vram[at+i*2..at+i*2+2].copy_from_slice(&self.planes[bg].cpu_map[i].to_le_bytes());}},
        Dma::CopyStaticTiles{destination,bytes}=>self.vram[destination..destination+bytes.len()].copy_from_slice(bytes),
    }}}
}
impl Backgrounds{
    pub fn prepare_level_window_graphics(&mut self,frame:u8,palettes:&mut Palettes)->Result<(),String>{
        if frame>=10{return Err("original user frame index exceeds ten source rows".into());}
        if self.user_frame==Some(frame){return Ok(());}
        let tiles=&firered_data::text_window_gen::USER_FRAME_TILES[usize::from(frame)*288..][..288];
        self.queue.push(Dma::CopyStaticTiles{destination:0x22*32,bytes:tiles});
        let palette=firered_data::text_window_gen::USER_FRAME_PALETTES[usize::from(frame)];
        let words:Vec<_>=palette.iter().map(|c|u16::from(c[0]>>3)|(u16::from(c[1]>>3)<<5)|(u16::from(c[2]>>3)<<10)).collect();
        palettes.load(16,&words);
        palettes.load(5*16+12,&[9|(9<<5)|(9<<10),9|(9<<5)|(9<<10),31|(31<<5)|(31<<10),26|(26<<5)|(25<<10)]);
        self.user_frame=Some(frame);Ok(())
    }
}
impl Backgrounds{
    pub fn adopt_post_intro_bg0(&mut self,frame:u8,palettes:&mut Palettes)->Result<(),String>{
        if frame>=10{return Err("native options frame exceeds original ten entries".into());}
        // Original LZDecompressVram is immediate; tilemap copy is global DMA.
        for plane in &mut self.planes[..3]{plane.enabled=true;}
        self.vram[..0x2000].copy_from_slice(TEXTBOX_TILES);
        for(i,word)in TEXTBOX_MAP.chunks_exact(2).enumerate(){self.planes[2].cpu_map[i]=u16::from_le_bytes([word[0],word[1]]);}
        let words:Vec<_>=TEXTBOX_PALETTE.chunks_exact(2).map(|c|u16::from_le_bytes([c[0],c[1]])).collect();palettes.load(0,&words);
        self.queue.push(Dma::CopyPlaneMap{bg:2});
        let tiles=&firered_data::text_window_gen::USER_FRAME_TILES[usize::from(frame)*288..][..288];
        // LoadBattleMenuWindowGfx has both original LoadUserWindowGfx calls.
        self.queue.push(Dma::CopyStaticTiles{destination:0x12*32,bytes:tiles});
        self.user_frame=None;self.prepare_level_window_graphics(frame,palettes)
    }
}
impl Backgrounds{
    pub fn load_battle_terrain(&mut self,terrain:u8,palettes:&mut Palettes)->Result<(),String>{
        let key=firered_data::BattleTerrain::from_id(terrain).asset_name();
        let tiles=super::assets::art(&format!("terrain/{key}/tiles"));
        let map=super::assets::art(&format!("terrain/{key}/map"));
        if tiles.len()>0x5000||map.len()!=0x1000{return Err("source battle terrain BG3 VRAM dimensions unsupported".into());}
        self.vram[0x8000..0x8000+tiles.len()].copy_from_slice(tiles);self.vram[0xd000..0xe000].copy_from_slice(map);
        for(i,word)in map.chunks_exact(2).enumerate(){self.planes[3].cpu_map[i]=u16::from_le_bytes([word[0],word[1]]);}
        self.planes[3].enabled=true;palettes.load(32,&super::assets::palette(&format!("terrain/{key}")));Ok(())
    }
}
const TEXTBOX_TILES:&[u8;0x2000]=include_bytes!("../../../../assets/battle_move_end_native/textbox.4bpp");
const TEXTBOX_PALETTE:&[u8;64]=include_bytes!("../../../../assets/battle_move_end_native/textbox.gbapal");
const TEXTBOX_MAP:&[u8;0x1000]=include_bytes!("../../../../assets/battle_move_end_native/textbox.bin");
