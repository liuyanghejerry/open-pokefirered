//! itemfinder.c's search, including its stable Manhattan-distance tie breaks.
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct Spot {
    pub x: i16, pub y: i16, pub taken: bool, pub underfoot: bool,
    pub flag: u16, pub item: u16,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Area { pub width: i16, pub height: i16, pub spots: Vec<Spot> }
#[derive(Clone, Debug, Deserialize)]
pub struct Connection { pub direction: u8, pub offset: i16, pub area: Area }
#[derive(Clone, Debug, Deserialize)]
pub struct World { pub area: Area, pub connections: Vec<Connection> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit { pub x: i16, pub y: i16, pub underfoot: Option<(u16,u16)>, pub dings: i16 }

fn register(hit: &mut Option<Hit>, x: i16, y: i16) {
    let closer = hit.is_none_or(|old| {
        let (ox,oy,nx,ny)=(old.x.abs(),old.y.abs(),x.abs(),y.abs());
        ox+oy>nx+ny || (ox+oy==nx+ny && (oy>ny || (oy==ny && old.y<y)))
    });
    if closer { *hit=Some(Hit{x,y,underfoot:None,dings:0}); }
}

impl World {
    pub fn search(&self, x:i16, y:i16)->Option<Hit> {
        let mut hit=None;
        for spot in &self.area.spots {
            if spot.taken {continue;}
            let (dx,dy)=(spot.x-x,spot.y-y);
            if spot.underfoot {
                if dx==0 && dy==0 {return Some(Hit{x:0,y:0,underfoot:Some((spot.flag,spot.item)),dings:3});}
            } else if (-7..=7).contains(&dx) && (-5..=5).contains(&dy) {
                register(&mut hit,dx,dy);
            }
        }
        // GetMapConnectionAtPos uses the FIRST matching connection and only
        // its transverse span, unlike the renderer's reversed rectangle scan.
        for cx in x-7..=x+7 { for cy in y-5..=y+5 {
            if cx>=0 && cy>=0 && cx<self.area.width && cy<self.area.height {continue;}
            let connection=self.connections.iter().find(|c|match c.direction {
                2=>cy<0 && (0..c.area.width).contains(&(cx-c.offset)),
                1=>cy>=self.area.height && (0..c.area.width).contains(&(cx-c.offset)),
                3=>cx<0 && (0..c.area.height).contains(&(cy-c.offset)),
                4=>cx>=self.area.width && (0..c.area.height).contains(&(cy-c.offset)),
                _=>false,
            });
            let Some(c)=connection else {continue;};
            let (nx,ny)=match c.direction {
                2=>(cx-c.offset,c.area.height+cy),
                1=>(cx-c.offset,cy-self.area.height),
                3=>(c.area.width+cx,cy-c.offset),
                4=>(cx-self.area.width,cy-c.offset),
                _=>unreachable!(),
            };
            // HiddenItemAtPos returns after the first matching hidden event,
            // even when that event is already taken or requires underfoot use.
            if c.area.spots.iter().find(|s|s.x as u16==nx as u16 && s.y as u16==ny as u16)
                .is_some_and(|s|!s.taken && !s.underfoot) {register(&mut hit,cx-x,cy-y);}
        }}
        if let Some(h)=&mut hit {h.dings=if h.x.abs().max(h.y.abs())>3 {2}else{4};}
        hit
    }
}

/// These are the original return codes, not cardinal meanings. The arrow
/// constructor maps SOUTH to up, NORTH to right, WEST to down, EAST to left.
pub fn direction(x:i16,y:i16)->u8 {
    if x==0 && y==0 {0} else if x.abs()>y.abs() {if x<0 {4}else{2}}
    else if y<0 {1}else{3}
}
