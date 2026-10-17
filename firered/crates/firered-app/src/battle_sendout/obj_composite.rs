//! Published OAM/BG compositor for native battle resources. There is exactly
//! one selected OBJ pixel at each screen coordinate: semi-transparent OBJ is
//! blended with the next BG plane, never recursively with lower OBJ pixels.
use super::{backgrounds::Backgrounds,palettes::Palettes,sprites::Pool};
use dotzuki_engine::render::{FrameBuffer,Rgba};
impl Pool {
    pub fn draw_composited(&self,fb:&mut FrameBuffer,palettes:&Palettes,bg:&Backgrounds){
        let mut objects=vec![None::<(u8,usize,bool)>;240*160];
        // Published OAM order is already the native priority/subpriority/Y
        // sort. At OBJ/OBJ overlap the lower OAM entry wins, not priority bits.
        for o in &self.published_oam{
            let w=i32::from(o.width);let h=i32::from(o.height);
            let bw=if o.affine_double{w*2}else{w};let bh=if o.affine_double{h*2}else{h};
            let sx=if o.x>=256{i32::from(o.x)-512}else{i32::from(o.x)};
            let sy=if o.y>=160{i32::from(o.y)-256}else{i32::from(o.y)};
            for yy in 0..bh{for xx in 0..bw{
                let(u,v)=if let Some(matrix)=o.matrix{
                    let[a,b,c,d]=self.published_matrices[usize::from(matrix)];let(rx,ry)=(xx-bw/2,yy-bh/2);
                    (((i32::from(a)*rx+i32::from(b)*ry)>>8)+w/2,((i32::from(c)*rx+i32::from(d)*ry)>>8)+h/2)
                }else{(if o.hflip{w-1-xx}else{xx},if o.vflip{h-1-yy}else{yy})};
                let(x,y)=(sx+xx,sy+yy);
                if !(0..w).contains(&u)||!(0..h).contains(&v)||!(0..240).contains(&x)||!(0..160).contains(&y){continue;}
                let pixel=y as usize*240+x as usize;if objects[pixel].is_some(){continue;}
                let tile=usize::from(o.tile)+(v as usize/8)*(w as usize/8)+u as usize/8;
                let at=tile*32+(v as usize%8)*4+(u as usize%8)/2;
                let q=(self.obj_vram[at]>>((u as usize&1)*4))&15;if q==0{continue;}
                objects[pixel]=Some((o.priority,256+usize::from(o.palette)*16+usize::from(q),o.semi_transparent));
            }}
        }
        for y in 0..160{for x in 0..240{
            let at=(y*240+x)*4;
            // Existing terrain renderer is BG3. Its colors are expanded
            // RGB555 values; >>3 recovers the exact hardware5bit channels.
            let mut under=if bg.planes[3].enabled{(palettes.rgb(0),4u8,5usize)}else{([fb.data[at],fb.data[at+1],fb.data[at+2]],3u8,3usize)};
            for(id,native_id)in[(3,3),(1,2),(0,1),(2,0)]{if let Some((priority,index))=bg.pixel(id,x,y){
                if priority<=under.1{under=(palettes.rgb(index),priority,native_id);}
            }}
            let mut rgb=under.0;let mut top_layer=under.2;let mut alpha_applied=false;
            if let Some((priority,index,semi))=objects[y*240+x]{
                if priority<=under.1{
                    let object=palettes.rgb(index);top_layer=4;
                    rgb=if semi&&bg.bldcnt&(1u16<<(under.2+8))!=0{
                        alpha_applied=true;
                        let a=(bg.bldalpha&31).min(16);let b=((bg.bldalpha>>8)&31).min(16);
                        std::array::from_fn(|i|{
                            let value=((u16::from(object[i]>>3)*a+u16::from(under.0[i]>>3)*b)>>4).min(31)as u8;
                            (value<<3)|(value>>2)
                        })
                    }else{object};
                }
            }
            // GBA brightness runs after selecting the winning pixel. In
            // particular Reshow's real hardware fade affects OBJ and BG0 too.
            let mode=(bg.bldcnt>>6)&3;
            if !alpha_applied&&bg.bldcnt&(1u16<<top_layer)!=0&&(mode==2||mode==3){
                let coefficient=bg.bldy.min(16);
                rgb=rgb.map(|v|{let q=u16::from(v>>3);let n=if mode==2{q+(((31-q)*coefficient)>>4)}else{q-((q*coefficient)>>4)}as u8;(n<<3)|(n>>2)});
            }
            fb.set_pixel(x as u32,y as u32,Rgba::new(rgb[0],rgb[1],rgb[2],255));
        }}
    }
}
