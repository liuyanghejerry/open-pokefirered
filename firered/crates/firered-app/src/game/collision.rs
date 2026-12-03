use super::*;

/// Walkability view over the current map for the generic [`OverworldActor`]
/// (orphan rules: the foreign `OverworldCollision` is implemented on this local
/// newtype). Off-map tiles consult the map connections: a step that lands on a
/// walkable tile of a *connected* map is allowed (the world switches on arrival).
/// Transient sprite fields: native saves persist ObjectEvent.fixedPriority,
/// but Continue recreates the sprite from its OAM template.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FixedObjectSpritePriority { pub(super) priority:u8, pub(super) subpriority:u8 }

/// Native object collision tests both logical coordinates, including invisible
/// active objects. Only elevation zero is a wildcard.
#[derive(Clone, Copy)]
pub(super) struct ObjectCollisionSample {
    pub(super) owner: ObjectSlotOwner,
    pub(super) current: (i32, i32),
    pub(super) previous: (i32, i32),
    pub(super) elevation: Option<u8>,
}

impl ObjectCollisionSample {
    pub(super) fn blocks(&self, mover: ObjectSlotOwner, elevation: Option<u8>, target: (i32, i32)) -> bool {
        self.owner != mover && (self.current == target || self.previous == target)
            && match (elevation, self.elevation) {
                (Some(a), Some(b)) => a == 0 || b == 0 || a == b,
                _ => true, // Legacy saves have no elevation history.
            }
    }
}

pub(super) struct Collide<'a> {
    pub(super) registry: &'a MapRegistry,
    pub(super) map: &'a GameMap,
    pub(super) events: &'a MapEvents,
    pub(super) npcs: &'a [Npc],
    pub(super) elevation: Option<u8>,
    pub(super) objects: Option<[Option<ObjectCollisionSample>; 16]>,
    /// The mover's own tile: elevation and one-way checks are relative to it
    /// (`objectEvent->currentElevation` / `currentMetatileBehavior`).
    pub(super) from: (i32, i32),
}

/// MapGridGetElevationAt over the virtual grid: saved padding overrides the
/// connection. MAPGRID_UNDEFINED (0x03ff) has elevation 0, per fieldmap.c.
/// Shared by all owners; a real elevation-15 cell is a different value.
pub(super) fn virtual_grid_block(map: &GameMap, events: &MapEvents, registry: &MapRegistry, x: i32, y: i32) -> u16 {
    map.backup_block_at(x, y).unwrap_or_else(|| {
        let dims = |name: &str| registry.find(name)
            .map(|m| (m.map_width() as i32, m.map_height() as i32));
        firered_data::events::resolve_connection_view(events, map.map_width() as i32,
            map.map_height() as i32, x, y, &dims)
            .and_then(|(name, nx, ny)| registry.find(name).and_then(|m| m.backup_block_at(nx, ny)))
            .unwrap_or(firered_data::map_view::UNDEFINED)
    })
}

pub(super) fn virtual_grid_elevation(map:&GameMap,events:&MapEvents,registry:&MapRegistry,x:i32,y:i32)->u8 {
    GameMap::block_elevation(virtual_grid_block(map,events,registry,x,y))
}

/// MapGridGetMetatileBehaviorAt resolves virtual-grid IDs with the *current*
/// map's tileset attributes, including cells copied from a connected map.
/// Undefined cells use the current map border; unavailable converted attributes
/// retain the native attribute-reader error byte rather than invent a behavior.
pub(super) fn virtual_grid_behavior(map:&GameMap,events:&MapEvents,registry:&MapRegistry,x:i32,y:i32)->u16 {
    let raw=virtual_grid_block(map,events,registry,x,y);
    let block=if raw==firered_data::map_view::UNDEFINED {map.block_at(x,y)}else{raw};
    map.metatile(GameMap::block_metatile_id(block)).map_or(0xff,|m|m.behavior)
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub(super) enum FieldCollision {None,Impassable,ElevationMismatch,Object}

impl Collide<'_> {
    /// Available player GetCollisionAtCoords checks in native order: map and
    /// directional blocking, cached elevation, object collision. Off-map cells
    /// require an available connection. This does not implement native movement
    /// range or the full camera task restriction. Party moves bypass no checks.
    pub(super) fn collision_at(&self,x:i32,y:i32)->FieldCollision {
        let in_bounds=x>=0 && y>=0 && x<self.map.map_width() as i32 && y<self.map.map_height() as i32;
        let raw=virtual_grid_block(self.map,self.events,self.registry,x,y);
        if raw==firered_data::map_view::UNDEFINED || GameMap::block_collision(raw)!=0
            || (!in_bounds && self.transition(x, y).is_none()) || self.directionally_blocked(x,y) {
            return FieldCollision::Impassable;
        }
        let here=self.elevation.unwrap_or_else(||virtual_grid_elevation(self.map,self.events,self.registry,self.from.0,self.from.1));
        let there=GameMap::block_elevation(raw);
        if here!=0 && there!=0 && there!=15 && there!=here {return FieldCollision::ElevationMismatch;}
        let blocked=match &self.objects {
            Some(objects)=>objects.iter().flatten().any(|o|o.blocks(ObjectSlotOwner::Player,Some(here),(x,y))),
            None=>self.npcs.iter().any(|n|n.active && n.tile()==(x,y)),
        };
        if blocked {FieldCollision::Object} else {FieldCollision::None}
    }
    /// `IsMetatileDirectionallyImpassable` (event_object_movement.c:4889):
    /// a metatile can forbid one side of a crossing — either the mover's own
    /// tile (`MB_IMPASSABLE_*` on the edge it is leaving) or the target tile
    /// (on the edge being entered). The eight behaviors are 0x30..=0x37.
    pub(super) fn directionally_blocked(&self, x: i32, y: i32) -> bool {
        let (fx, fy) = self.from;
        let dir = match (x - fx, y - fy) {
            (0, 1) => 1u8,  // south
            (0, -1) => 2,   // north
            (-1, 0) => 3,   // west
            (1, 0) => 4,    // east
            _ => return false,
        };
        let here = virtual_grid_behavior(self.map,self.events,self.registry,fx,fy);
        let there = virtual_grid_behavior(self.map,self.events,self.registry,x,y);
        match dir {
            // gOppositeDirectionBlockedMetatileFuncs / gDirectionBlocked...
            1 => blocks_south(here) || blocks_north(there),
            2 => blocks_north(here) || blocks_south(there),
            3 => blocks_west(here) || blocks_east(there),
            _ => blocks_east(here) || blocks_west(there),
        }
    }

    pub(super) fn transition(&self, x: i32, y: i32) -> Option<(String, i32, i32)> {
        connection_destination(self.map, self.events, self.registry, x, y)
    }
}

/// Where a step onto off-map `(x, y)` leads: `(map_name, nx, ny)` in the
/// neighbor, requiring the landing tile to exist and be walkable there.
pub(super) fn connection_destination(map: &GameMap, events: &MapEvents, registry: &MapRegistry, x: i32, y: i32) -> Option<(String, i32, i32)> {
    let dims = |name: &str| {
        let m = registry.find(name)?;
        Some((m.map_width() as i32, m.map_height() as i32))
    };
    let (name, nx, ny) = resolve_connection(events, map.map_width() as i32,
                                            map.map_height() as i32, x, y, &dims)?;
    let Some(dest) = registry.find(name) else {
        return None;
    };
    if nx < 0 || ny < 0 || nx >= dest.map_width() as i32 || ny >= dest.map_height() as i32 {
        return None;
    }
    if let Some(raw) = map.saved_padding_at(x, y) {
        if raw == firered_data::map_view::UNDEFINED || GameMap::block_collision(raw) != 0 {
            return None;
        }
    } else if dest.is_blocked(nx, ny) {
        return None;
    }
    Some((name.to_string(), nx, ny))
}

/// The collision view a **scripted** walk uses: nothing blocks, because the
/// ROM's forced movements never ask the map — `MovementAction_WalkNormal*`
/// walks the object's coords straight (`InitNpcForMovement` →
/// `ShiftObjectEventCoords`, src/event_object_movement.c:5309-5323) and the
/// scripts are written against that (the League's ending pushes the player
/// *onto* the building wall beside the door, `Movement_PushPlayerOutOfWay`).
pub(super) struct ScriptedMove;

impl OverworldCollision for ScriptedMove {
    fn is_blocked(&self, _x: i32, _y: i32) -> bool {
        false
    }
}

impl OverworldCollision for Collide<'_> {
    fn is_blocked(&self,x:i32,y:i32)->bool {self.collision_at(x,y)!=FieldCollision::None}
}
