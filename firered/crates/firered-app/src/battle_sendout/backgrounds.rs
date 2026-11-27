//! Same Opening-owned physical BG VRAM/GPU registers. No per-window screen.
use super::palettes::Palettes;
#[derive(Clone,Copy)]
pub struct GpuPlane {pub char_base:u8,pub map_base:u8,pub screen_size:u8,pub priority:u8,pub mosaic:bool}
pub struct Plane {
    pub char_base:u8,pub map_base:u8,pub cpu_map:Box<[u16;0x800]>,
    pub scroll:[i16;2],pub live_scroll:[i16;2],pub priority:u8,pub screen_size:u8,
    pub enabled:bool,pub gpu:GpuPlane,
}
impl Default for Plane {fn default()->Self{Self{char_base:0,map_base:28,cpu_map:Box::new([0;0x800]),
    scroll:[0;2],live_scroll:[0;2],priority:2,screen_size:1,enabled:false,gpu:GpuPlane{char_base:0,map_base:28,screen_size:1,priority:2,mosaic:false}}}}
impl Plane {
    /// SetBgAttribute/ShowBg use the BG-manager saved config. In contrast,
    /// SetAnimBgAttribute edits only the hardware BGCNT. A later priority
    /// write only updates that config; the following ShowBg restores its
    /// original screen dimensions into BGCNT.
    pub fn sync_gpu_config(&mut self){self.gpu=GpuPlane{char_base:self.char_base,map_base:self.map_base,screen_size:self.screen_size,priority:self.priority,mosaic:false};}
    pub fn set_priority(&mut self,value:u8){self.priority=value;}
    pub fn show(&mut self){self.enabled=true;self.sync_gpu_config();}
}
#[derive(Clone)]
enum Dma{AnimTiles{source:usize,destination:usize,count:usize},PlaneMapRange{bg:usize,count:usize},WindowTiles{window:usize},Fill{destination:usize,count:usize},CopyPlaneMap{bg:usize},CopyStaticTiles{destination:usize,bytes:&'static[u8]}}
pub struct Window{pub template:[u16;7],pub pixels:Vec<u8>}
#[path="background_windows.rs"]mod window_ops;
#[derive(Clone, Copy)]
pub(super) struct PublishedGpu {
    pub planes: [GpuPlane; 4],
    pub enabled: [bool; 4],
    pub blend: [u16; 3],
    pub windows: [u16; 4],
    pub dispcnt: u16,
    pub winin: u16,
    pub winout: u16,
    pub mosaic: u16,
}
pub struct Backgrounds{pub(super) published:Option<PublishedGpu>,pub(super) scanline:Option<super::scanline::Scanline>,pub anim_tiles:Box<[u8;0x2000]>,pub vram:Box<[u8;0x10000]>,pub planes:[Plane;4],queue:Vec<Dma>,pub windows:Vec<Window>,pub user_frame:Option<u8>,pub bldcnt:u16,pub bldalpha:u16,pub bldy:u16,pub window_registers:[u16;4],pub mosaic:u16,pub dispcnt:u16,pub winin:u16,pub winout:u16}
impl Default for Backgrounds{fn default()->Self{Self{published:None,scanline:None,anim_tiles:Box::new([0;0x2000]),vram:Box::new([0;0x10000]),planes:std::array::from_fn(|i|{let mut p=Plane::default();p.map_base=match i{0=>28,1=>30,2=>24,_=>26};p.char_base=if i==3{2}else{0};p.screen_size=if i==1||i==3{1}else{2};p.priority=if i==3{3}else if i==1{1}else{0};p.enabled=false;p.sync_gpu_config();p}),queue:Vec::new(),windows:Vec::new(),user_frame:None,bldcnt:0,bldalpha:0,bldy:0,window_registers:[0;4],mosaic:0,dispcnt:0x1f40,winin:0x3f,winout:0x3f}}}
#[path="reshow_window_templates.rs"]mod templates;
impl Backgrounds{
    pub fn dma_busy(&self)->bool { !self.queue.is_empty() }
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
    pub fn vblank_registers(&mut self){
        for plane in &mut self.planes { plane.live_scroll=plane.scroll; }
        if let Some(scan) = &mut self.scanline {
            if scan.update_window && scan.state != 0 { self.window_registers[1] = scan.win0v; }
            scan.vblank();
        }
    }
    pub fn blend_registers(&self) -> [u16; 3] {
        self.published.as_ref().map_or([self.bldcnt,self.bldalpha,self.bldy], |p|p.blend)
    }
    pub fn plane_enabled(&self, plane: usize) -> bool {
        self.published.as_ref().map_or(self.planes[plane].enabled, |p|p.enabled[plane])
    }
    pub fn window_mask(&self, x: usize, y: usize) -> u8 {
        self.window_mask_with_objwin(x, y, false)
    }
    pub fn window_mask_with_objwin(&self, x: usize, y: usize, in_obj_win: bool) -> u8 {
        let (dispcnt,winin,winout,windows) = self.published.as_ref().map_or(
            (self.dispcnt,self.winin,self.winout,&self.window_registers),
            |p|(p.dispcnt,p.winin,p.winout,&p.windows));
        if dispcnt & 0xe000 == 0 || (winin & 0x3f3f == 0x3f3f && winout & 0x3f3f == 0x3f3f) { return 0x3f; }
        let inside = |value: usize, range: u16| {
            let start = usize::from(range >> 8);
            let end = usize::from(range & 255);
            if start <= end { value >= start && value < end }
            else { value >= start || value < end }
        };
        for n in 0..2 {
            if dispcnt & (0x2000 << n) != 0
                && inside(x, windows[n * 2])
                && inside(y, windows[n * 2 + 1]) {
                return (winin >> (8 * n)) as u8 & 0x3f;
            }
        }
        if dispcnt & 0x8000 != 0 && in_obj_win {
            return (winout >> 8) as u8 & 0x3f;
        }
        winout as u8 & 0x3f
    }
    pub fn pixel(&self,bg:usize,x:usize,y:usize)->Option<(u8,usize)>{
        let plane=&self.planes[bg];if !self.plane_enabled(bg){return None;}
        let gpu=self.published.as_ref().map_or(plane.gpu, |p|p.planes[bg]);
        // GBA MOSAIC groups display pixels before BG scroll/character lookup.
        // GBATEK: https://mgba-emu.github.io/gbatek/#lcd-io-mosaic-function
        let mosaic=self.published.as_ref().map_or(self.mosaic,|p|p.mosaic);
        let (x,y)=if gpu.mosaic {
            let w=usize::from(mosaic&15)+1;let h=usize::from((mosaic>>4)&15)+1;
            (x-x%w,y-y%h)
        }else{(x,y)};
        let width=if gpu.screen_size&1!=0{512}else{256};let height=if gpu.screen_size&2!=0{512}else{256};
        let hofs = self.scanline.as_ref().filter(|s|s.plane==bg)
            .and_then(|s|s.live.as_ref()).map_or(plane.live_scroll[0],|rows|rows[y]);
        let sx=(x as i32+i32::from(hofs)).rem_euclid(width)as usize;
        let sy=(y as i32+i32::from(plane.live_scroll[1])).rem_euclid(height)as usize;
        let block=if gpu.screen_size==2{sy/256}else{sx/256+(sy/256)*2};
        let index=usize::from(gpu.map_base)*0x800+(block*1024+((sy%256)/8)*32+(sx%256)/8)*2;
        let entry=u16::from_le_bytes([self.vram[index],self.vram[index+1]]);
        let xx=if entry&0x400!=0{7-sx%8}else{sx%8};let yy=if entry&0x800!=0{7-sy%8}else{sy%8};
        let at=usize::from(gpu.char_base)*0x4000+usize::from(entry&0x3ff)*32+yy*4+xx/2;let q=(self.vram[at]>>((xx&1)*4))&15;
        (q!=0).then_some((gpu.priority,usize::from(entry>>12)*16+usize::from(q)))
    }
    pub fn global_dma_tail(&mut self){for job in self.queue.drain(..){match job{
        Dma::AnimTiles{source,destination,count}=>self.vram[destination..destination+count].copy_from_slice(&self.anim_tiles[source..source+count]),
        Dma::PlaneMapRange{bg,count}=>{let at=usize::from(self.planes[bg].map_base)*0x800;for i in 0..count{self.vram[at+i*2..at+i*2+2].copy_from_slice(&self.planes[bg].cpu_map[i].to_le_bytes());}},
        Dma::WindowTiles{window}=>{let window=&self.windows[window];let at=usize::from(self.planes[usize::from(window.template[0])].char_base)*0x4000+usize::from(window.template[6])*32;self.vram[at..at+window.pixels.len()].copy_from_slice(&window.pixels);},
        Dma::Fill{destination,count}=>self.vram[destination..destination+count].fill(0),
        Dma::CopyPlaneMap{bg}=>{let at=usize::from(self.planes[bg].map_base)*0x800;for i in 0..0x800{self.vram[at+i*2..at+i*2+2].copy_from_slice(&self.planes[bg].cpu_map[i].to_le_bytes());}},
        Dma::CopyStaticTiles{destination,bytes}=>self.vram[destination..destination+bytes.len()].copy_from_slice(bytes),
    }}
        // main.c CopyBufferedValuesToGpuRegs follows the scene's VBlank,
        // including any hardware palette-fade register writes above.
        self.published=Some(PublishedGpu {
            planes:std::array::from_fn(|i|self.planes[i].gpu),
            enabled:std::array::from_fn(|i|self.planes[i].enabled),
            blend:[self.bldcnt,self.bldalpha,self.bldy],windows:self.window_registers,
            dispcnt:self.dispcnt,winin:self.winin,winout:self.winout,mosaic:self.mosaic,
        });
    }
}
impl Backgrounds{
    pub fn prepare_level_window_graphics(&mut self,frame:u8,palettes:&mut Palettes)->Result<(),String>{
        if frame>=10{return Err("original user frame index exceeds ten source rows".into());}
        if self.user_frame==Some(frame){return Ok(());}
        let tiles=firered_data::text_window_native::user_frame(frame);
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
        let tiles=firered_data::text_window_native::user_frame(frame);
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

impl Backgrounds {
    pub fn queue_anim_tiles(&mut self,destination:usize,count:usize){self.queue_anim_tiles_from(0,destination,count);}
    pub fn queue_anim_tiles_from(&mut self,source:usize,destination:usize,count:usize){self.queue.push(Dma::AnimTiles{source,destination,count});}
    pub fn queue_anim_map(&mut self,bg:usize,count:usize){self.queue.push(Dma::PlaneMapRange{bg,count});}
    pub fn queue_fill(&mut self,destination:usize,count:usize){self.queue.push(Dma::Fill{destination,count});}
}
