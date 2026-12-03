//! Map events parsed from converted decomp `events.json`: warps, NPC objects,
//! and map connections.
//!
//! Warp semantics follow the decomp: a warp event occupies one metatile; the
//! player entering that tile is teleported to `dest_warp_id`-th warp *of the
//! destination map*, standing on that warp's tile. Connections are the seamless
//! map edges (routes/cities): walking off the map edge transfers to the
//! neighboring map at `coord - offset` (see [`resolve_connection`]).

use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct WarpEvent {
    pub x: i32,
    pub y: i32,
    #[serde(default)]
    pub elevation: u8,
    /// Asset map name; `None` when the destination wasn't converted (skip).
    pub dest_map_name: Option<String>,
    pub dest_warp_id: usize,
}

/// map.json `flag` is either a "FLAG_HIDE_*" string or `0` — map to
/// `None` in the unlikely numeric case.
fn de_flag<'de, D>(d: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = Option::<serde_json::Value>::deserialize(d)?;
    Ok(v.and_then(|v| match v {
        serde_json::Value::String(s) if s != "0" => Some(s),
        _ => None,
    }))
}

#[derive(Deserialize, Debug, Clone)]
pub struct ObjectEvent {
    #[serde(default)]
    pub local_id: Option<String>,
    /// Stable Studio identity; native assets retain their one-based template index.
    #[serde(default)]
    pub object_id: Option<u16>,
    pub graphics_id: String,
    pub x: i32,
    pub y: i32,
    #[serde(default)]
    pub elevation: u8,
    #[serde(default)]
    pub movement_type: String,
    #[serde(default)]
    pub movement_range_x: u8,
    #[serde(default)]
    pub movement_range_y: u8,
    /// NPC script label (e.g. `..._EventScript_Brock`).
    #[serde(default)]
    pub script: String,
    /// First `msgbox` text of the NPC's script (decomp dialogue, escapes
    /// preserved: `\n` line break, `\p` page break).
    #[serde(default)]
    pub text: Option<String>,
    /// Trainer bound to this object (`trainerbattle_single TRAINER_X` in its
    /// script) — `Some` for map trainers and gym leaders.
    #[serde(default)]
    pub trainer_id: Option<String>,
    /// TRAINER_TYPE_* verbatim from map.json (`TRAINER_TYPE_NORMAL` = sight
    /// battle; `TRAINER_TYPE_NONE` = plain NPC).
    #[serde(default)]
    pub trainer_type: String,
    /// Sight range for eye-contact battles (`trainer_sight_or_berry_tree_id`).
    #[serde(default, rename = "trainer_sight_or_berry_tree_id")]
    pub trainer_sight: String,
    /// Ground item from `finditem ITEM_X` / `giveitem_msg ... ITEM_X` (item
    /// balls, fossils).
    #[serde(default)]
    pub item: Option<String>,
    /// `pokemart <label>` of this clerk's own script, if any.
    #[serde(default)]
    pub mart_label: Option<String>,
    #[serde(default)]
    pub prize_counter: Option<String>,
    /// FLAG_HIDE_* mirror from map.json (string, or 0 when unset).
    #[serde(default, deserialize_with = "de_flag")]
    pub flag: Option<String>,
}

impl ObjectEvent {
    /// Asset sprite name: `OBJ_EVENT_GFX_WOMAN_1` -> `woman_1`.
    pub fn sprite_name(&self) -> String {
        let name = self
            .graphics_id
            .trim_start_matches("OBJ_EVENT_GFX_")
            .to_lowercase();
        name
    }
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectDir {
    #[serde(rename = "up")]
    Up,
    #[serde(rename = "down")]
    Down,
    #[serde(rename = "left")]
    Left,
    #[serde(rename = "right")]
    Right,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Connection {
    pub direction: ConnectDir,
    pub offset: i32,
    /// Asset map name; `None` when the neighbor wasn't converted (edge walled).
    pub map_name: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct BgEvent {
    /// "sign" / "hidden item" / ...
    #[serde(default, rename = "type")]
    pub kind: String,
    pub x: i32,
    pub y: i32,
    /// Zero accepts any elevation; otherwise match the player's tile.
    #[serde(default)]
    pub elevation: i32,
    /// Empty / ANY accepts all sides; cardinal names constrain the player.
    #[serde(default)]
    pub player_facing_dir: String,
    #[serde(default)]
    pub script: String,
    /// First `msgbox` text of the sign's script.
    #[serde(default)]
    pub text: Option<String>,
    /// Hidden-item bg events: decomp item id ("ITEM_SUPER_POTION"),
    /// per-map flag ("FLAG_HIDDEN_ITEM_ROUTE10_SUPER_POTION"), stack
    /// count, and whether the player must be STANDING on the spot
    /// instead of facing it. Empty on plain signs.
    #[serde(default)]
    pub item: Option<String>,
    #[serde(default)]
    pub flag: Option<String>,
    #[serde(default)]
    pub quantity: u32,
    #[serde(default)]
    pub underfoot: bool,
}

/// A coordinate (trigger) event: stepping on the tile runs `script`, but only
/// while the map's `var` reads `var_value` — the decomp's
/// `TryRunCoordEventScript` (`field_control_avatar.c:1025`:
/// `VarGet(coordEvent->trigger) == coordEvent->index`).
#[derive(Deserialize, Debug, Clone)]
pub struct CoordEvent {
    #[serde(default, rename = "type")]
    pub kind: String,
    pub x: i32,
    pub y: i32,
    #[serde(default)]
    pub elevation: i32,
    #[serde(default)]
    pub var: String,
    #[serde(default)]
    pub var_value: String,
    #[serde(default)]
    pub script: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct MapEvents {
    #[serde(default)]
    pub warps: Vec<WarpEvent>,
    #[serde(default)]
    pub objects: Vec<ObjectEvent>,
    #[serde(default)]
    pub coord_events: Vec<CoordEvent>,
    #[serde(default)]
    pub bg_events: Vec<BgEvent>,
    #[serde(default)]
    pub connections: Vec<Connection>,
    /// Shop stock (`pokemart` label) in this map, item ids in order.
    #[serde(default)]
    pub mart: Vec<String>,
    /// Every shop list in the map's scripts: label -> item ids.
    #[serde(default)]
    pub marts: std::collections::HashMap<String, Vec<String>>,
}

/// Connection edge as seen from one map (its side + the neighbor).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnectionEdge {
    pub dir: ConnectDir,
    pub offset: i32,
}

impl MapEvents {
    pub fn parse(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// The warp event whose tile is `(x, y)`, if any (elevation ignored — FireRed
    /// interior door mats are elevation 3, door tiles outside are 0).
    pub fn warp_at(&self, x: i32, y: i32) -> Option<&WarpEvent> {
        self.warps.iter().find(|w| w.x == x && w.y == y)
    }

    /// The `id`-th warp's tile (where a warp into this map places the player).
    pub fn warp_tile(&self, id: usize) -> Option<(i32, i32)> {
        self.warps.get(id).map(|w| (w.x, w.y))
    }

    /// A bg event (sign / tips) at `(x, y)`, if any.
    pub fn bg_at(&self, x: i32, y: i32) -> Option<&BgEvent> {
        self.bg_events.iter().find(|b| b.x == x && b.y == y)
    }

    /// A coordinate (trigger) event at `(x, y)`, if any.
    pub fn coord_at(&self, x: i32, y: i32) -> Option<&CoordEvent> {
        self.coord_events.iter().find(|c| c.x == x && c.y == y)
    }

    pub fn connection(&self, dir: ConnectDir) -> Option<&Connection> {
        self.connections.iter().find(|c| c.direction == dir)
    }
}

/// Resolve walking off `map` (sized `w`×`h`) at `(x, y)` into a destination
/// `(map_name, dest_x, dest_y)` via a connection, if that edge has one.
///
/// The decomp places the neighbor so that its coordinate `0` lines up with this
/// map's coordinate `offset` along the shared edge — equivalently
/// `dest = coord - offset`. `dest_dims` resolves a neighbor's `(w, h)` (used to
/// fold the across-edge coordinate back into the destination map). Unreachable
/// (`None` map_name) neighbors return `None` (edge stays walled).
pub fn resolve_connection<'a>(
    ev: &'a MapEvents,
    w: i32,
    h: i32,
    x: i32,
    y: i32,
    dest_dims: &dyn Fn(&str) -> Option<(i32, i32)>,
) -> Option<(&'a str, i32, i32)> {
    let (dir, along) = if y < 0 {
        (ConnectDir::Up, x)
    } else if y >= h {
        (ConnectDir::Down, x)
    } else if x < 0 {
        (ConnectDir::Left, y)
    } else if x >= w {
        (ConnectDir::Right, y)
    } else {
        return None; // inside the map — not a connection transition
    };
    // A direction can contain several destination segments (for example Six
    // Island's WaterPath). Resolve each segment against its actual tile bounds;
    // missing neighbors and gaps must not hide later valid connections.
    let along_max = match dir {
        ConnectDir::Up | ConnectDir::Down => w,
        ConnectDir::Left | ConnectDir::Right => h,
    };
    for conn in ev.connections.iter().filter(|c| c.direction == dir) {
        let Some(name) = conn.map_name.as_ref() else { continue; };
        let Some((dw, dh)) = dest_dims(name) else { continue; };
        // Preserve GetIncomingConnection's source/destination overlap span.
        let dest_max = match dir {
            ConnectDir::Up | ConnectDir::Down => dw,
            ConnectDir::Left | ConnectDir::Right => dh,
        };
        if along < conn.offset.max(0) || along > along_max.min(dest_max + conn.offset) {
            continue;
        }
        let (nx, ny) = match dir {
            ConnectDir::Up => (along - conn.offset, dh + y),
            ConnectDir::Down => (along - conn.offset, y - h),
            ConnectDir::Left => (dw + x, along - conn.offset),
            ConnectDir::Right => (x - w, along - conn.offset),
        };
        // Each segment occupies only its destination's span along this edge.
        // Continue through gaps and unconverted neighbors to later segments.
        if nx >= 0 && ny >= 0 && nx < dw && ny < dh {
            return Some((name.as_str(), nx, ny));
        }
    }
    None
}

/// Neighbor cells copied by Fill*Connection into the padded virtual grid.
/// This is the drawing/SaveMapView span, which includes corner cells outside
/// the walking seam. Native VMap is (width + 15) by (height + 14), offset 7.
pub fn resolve_connection_view<'a>(
    ev: &'a MapEvents, w: i32, h: i32, x: i32, y: i32,
    dest_dims: &dyn Fn(&str) -> Option<(i32, i32)>,
) -> Option<(&'a str, i32, i32)> {
    if x < -7 || x >= w + 8 || y < -7 || y >= h + 7
        || (x >= 0 && x < w && y >= 0 && y < h) {
        return None;
    }
    // InitMap iterates connections in order; later rectangles overwrite
    // earlier ones when their padded corners overlap.
    for conn in ev.connections.iter().rev() {
        let Some(name) = conn.map_name.as_deref() else { continue };
        let Some((dw, dh)) = dest_dims(name) else { continue };
        let coords = match conn.direction {
            ConnectDir::Up if y < 0 => Some((x - conn.offset, dh + y)),
            ConnectDir::Down if y >= h => Some((x - conn.offset, y - h)),
            ConnectDir::Left if x < 0 => Some((dw + x, y - conn.offset)),
            ConnectDir::Right if x >= w => Some((x - w, y - conn.offset)),
            _ => None,
        };
        if let Some((nx, ny)) = coords {
            if nx >= 0 && ny >= 0 && nx < dw && ny < dh {
                return Some((name, nx, ny));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maps::GameMap;

    fn events(name: &str) -> (GameMap, MapEvents) {
        let m = GameMap::load(name).expect("map embedded");
        let e = MapEvents::parse(m.events_json()).expect("events parse");
        (m, e)
    }

    fn dims(name: &str) -> Option<(i32, i32)> {
        GameMap::load(name).map(|m| (m.map_width() as i32, m.map_height() as i32))
    }

    fn resolve(e: &MapEvents, m: &GameMap, x: i32, y: i32) -> Option<(String, i32, i32)> {
        resolve_connection(
            e,
            m.map_width() as i32,
            m.map_height() as i32,
            x,
            y,
            &dims,
        )
        .map(|(n, nx, ny)| (n.to_string(), nx, ny))
    }

    #[test]
    fn segmented_connections_resolve_each_edge_and_leave_gaps_walled() {
        let (_,mut e)=events("PalletTown");
        for dir in [ConnectDir::Up,ConnectDir::Down,ConnectDir::Left,ConnectDir::Right] {
            e.connections=vec![Connection{direction:dir,offset:0,map_name:None},Connection{direction:dir,offset:0,map_name:Some("A".into())},Connection{direction:dir,offset:4,map_name:Some("B".into())}];
            let coord=|along|match dir {ConnectDir::Up=>(along,-1),ConnectDir::Down=>(along,10),ConnectDir::Left=>(-1,along),ConnectDir::Right=>(10,along)};
            let dims=|name:&str|match name {"A"=>Some((2,2)),"B"=>Some((3,3)),_=>None};
            for (along,want) in [(0,Some("A")),(1,Some("A")),(2,None),(3,None),(4,Some("B")),(6,Some("B")),(7,None)] {
                let (x,y)=coord(along);let got=resolve_connection(&e,10,10,x,y,&dims);
                assert_eq!(got.map(|v|v.0),want);
            }
        }
    }

    #[test]
    fn connections_do_not_extend_beyond_the_source_map_span() {
        let (_, mut e) = events("PalletTown");
        for dir in [ConnectDir::Up, ConnectDir::Down, ConnectDir::Left, ConnectDir::Right] {
            e.connections = vec![Connection {
                direction: dir,
                offset: 0,
                map_name: Some("LargerNeighbor".into()),
            }];
            let (x, y) = match dir {
                ConnectDir::Up => (15, -1),
                ConnectDir::Down => (15, 10),
                ConnectDir::Left => (-1, 15),
                ConnectDir::Right => (10, 15),
            };
            assert!(resolve_connection(&e, 10, 10, x, y, &|_| Some((20, 20))).is_none());
        }
    }

    #[test]
    fn pallet_town_warps_parse() {
        let (_, e) = events("PalletTown");
        // Player's house, rival's house, Oak's lab + the two exit mats.
        assert!(e.warps.len() >= 3);
        let first = &e.warps[0];
        assert_eq!((first.x, first.y), (6, 7));
        assert_eq!(first.dest_map_name.as_deref(), Some("PalletTown_PlayersHouse_1F"));
        assert_eq!(first.dest_warp_id, 1);
    }

    #[test]
    fn warp_at_and_warp_tile() {
        let (_, e) = events("PalletTown");
        assert!(e.warp_at(6, 7).is_some());
        assert!(e.warp_at(0, 0).is_none());
        assert_eq!(e.warp_tile(1), e.warps.get(1).map(|w| (w.x, w.y)));
    }

    #[test]
    fn all_warp_destinations_are_embedded() {
        // Every warp dest that resolved to a converted map must exist in the
        // asset table. `None` dests (maps outside the converted slice, e.g.
        // ViridianCity's Pokémon Center) are skipped at runtime, not an error.
        for name in GameMap::available() {
            let (_, e) = events(name);
            for w in &e.warps {
                if let Some(dest) = w.dest_map_name.as_deref() {
                    assert!(
                        GameMap::load(dest).is_some(),
                        "{name}: warp dest {dest} missing from asset table"
                    );
                }
            }
        }
    }

    #[test]
    fn connection_view_includes_native_corners_without_extending_walk_seams() {
        let (m, ev) = events("Route24");
        assert!(resolve(&ev, &m, -3, 42).is_none(), "walking remains bounded");
        assert_eq!(resolve_connection_view(&ev, 24, 40, -3, 42, &dims),
                   Some(("CeruleanCity", 9, 2)));
        assert!(resolve_connection_view(&ev, 24, 40, -8, 42, &dims).is_none());
        assert!(resolve_connection_view(&ev, 24, 40, -3, 47, &dims).is_none());
    }

    #[test]
    fn route1_connection_roundtrip() {
        // Route1 24x40: up->ViridianCity offset -12, down->PalletTown offset 0.
        let (r1, er1) = events("Route1");

        let (name, nx, ny) = resolve(&er1, &r1, 12, -1).expect("up edge");
        assert_eq!((name.as_str(), nx, ny), ("ViridianCity", 24, 39));

        let (name, nx, ny) = resolve(&er1, &r1, 5, r1.map_height() as i32).expect("down edge");
        assert_eq!((name.as_str(), nx, ny), ("PalletTown", 5, 0));

        // Inside the map: no connection.
        assert!(resolve(&er1, &r1, 5, 5).is_none());

        // Reverse: ViridianCity 48x40, down->Route1 offset 12.
        let (vir, evir) = events("ViridianCity");
        let vh = vir.map_height() as i32;
        let (name, nx, ny) = resolve(&evir, &vir, 24, vh).expect("viridian down");
        assert_eq!((name.as_str(), nx, ny), ("Route1", 12, 0));
    }

    #[test]
    fn all_connection_edges_resolve_inbounds() {
        // Strong invariant over the whole map set: for every map and every
        // connection direction, a mid-edge crossing either resolves to a
        // destination inside the target map or is walled (None) — never out
        // of bounds.
        for name in GameMap::available() {
            let (m, e) = events(name);
            let w = m.map_width() as i32;
            let h = m.map_height() as i32;
            for c in &e.connections {
                // Sample the middle of the connected edge.
                let (x, y) = match c.direction {
                    ConnectDir::Up => (w / 2, -1),
                    ConnectDir::Down => (w / 2, h),
                    ConnectDir::Left => (-1, h / 2),
                    ConnectDir::Right => (w, h / 2),
                };
                if let Some((dest, nx, ny)) = resolve_connection(&e, w, h, x, y, &dims) {
                    let (dw, dh) = dims(&dest).expect("dest map exists");
                    assert!(
                        nx >= 0 && ny >= 0 && nx < dw && ny < dh,
                        "{name}->{dest}: out-of-bounds ({nx},{ny}) in {dw}x{dh}"
                    );
                }
            }
        }
    }

    #[test]
    fn connection_outside_seam_is_walled() {
        // Route24 24x40 right->Route25 (72x20, offset 0): only the overlapping
        // 20 rows are a real seam. Stepping off at y=30 would land outside
        // Route25 — the edge must be walled instead.
        let (r24, er24) = events("Route24");
        assert!(resolve(&er24, &r24, 24, 30).is_none());
        assert!(resolve(&er24, &r24, 24, 5).is_some());
        // Cerulean up->Route24 offset 12: x=47 would land outside Route24.
        let (cer, ecer) = events("CeruleanCity");
        assert!(resolve(&ecer, &cer, 47, -1).is_none());
        assert!(resolve(&ecer, &cer, 28, -1).is_some());
    }
}

fn graphics_numbers() -> &'static std::collections::HashMap<String,u16> {
    static DATA:std::sync::OnceLock<std::collections::HashMap<String,u16>>=std::sync::OnceLock::new();
    DATA.get_or_init(||serde_json::from_str(include_str!("../../../assets/object_graphics_numbers.json")).expect("object graphics numbers"))
}
pub fn graphics_number(name:&str)->Option<u16>{graphics_numbers().get(name).copied()}
pub fn graphics_name(number:u16)->Option<String>{graphics_numbers().iter().find(|(_,v)|**v==number).map(|(k,_)|k.trim_start_matches("OBJ_EVENT_GFX_").to_lowercase())}

pub fn graphics_size(name:&str)->Option<(usize,usize)>{
    static DATA:std::sync::OnceLock<std::collections::HashMap<String,[usize;2]>>=std::sync::OnceLock::new();
    DATA.get_or_init(||serde_json::from_str(include_str!("../../../assets/object_graphics_sizes.json")).expect("object graphics sizes"))
        .get(name).map(|v|(v[0],v[1]))
}
