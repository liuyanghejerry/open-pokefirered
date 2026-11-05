//! Badge award and trainer defeat are separate original event bits.
use super::*;

/// Compatibility mapping for pre-independent-badge saves only. Live battles
/// never consult this mapping to grant or read a badge.
pub(super) const BADGES: [(&str,&str);8]=[
    ("LEADER_BROCK","FLAG_BADGE01_GET"),
    ("LEADER_MISTY","FLAG_BADGE02_GET"),
    ("LEADER_LT_SURGE","FLAG_BADGE03_GET"),
    ("LEADER_ERIKA","FLAG_BADGE04_GET"),
    ("LEADER_KOGA","FLAG_BADGE05_GET"),
    ("LEADER_SABRINA","FLAG_BADGE06_GET"),
    ("LEADER_BLAINE","FLAG_BADGE07_GET"),
    ("LEADER_GIOVANNI","FLAG_BADGE08_GET"),
];

impl FireRedGame {
    pub(super) fn migrate_loaded_badge_flags(&mut self,independent:bool) {
        for (leader,flag) in BADGES {
            let legacy_award=!independent && self.defeated_trainers.iter().any(|t|t==leader);
            let lower=flag.strip_prefix("FLAG_").unwrap().to_lowercase();
            let hidden=format!("hidden:{flag}");
            // Inspect the loaded save, independently of any outgoing Quest
            // Log playback's transient FlagGet override.
            let explicit=self.flags.get(flag)==Some(true)
                || self.story_flags.iter().any(|f|f==flag || f==&lower || f==&hidden);
            if legacy_award || explicit {
                self.set_flag(flag);
                // Retire the old spelling so a later actual clearflag cannot
                // resurrect it through the compatibility story-name lookup.
                self.story_flags.retain(|f|f!=&lower);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::tests::{game_on,step_onto,drive_scene_pressing,field029_wait_until};

    #[test]
    fn live_badge_award_and_clear_are_independent_of_all_eight_leader_defeats() {
        let mut g=game_on("PalletTown",8,9);
        for (leader,flag) in BADGES {
            g.defeated_trainers.push(leader.into());
            assert!(!g.has_flag(flag),"{leader} defeat alone is not {flag}");
            assert_eq!(g.badge_count(),0);
            let boosts=g.badge_boosts();
            assert!(!boosts.atk && !boosts.def && !boosts.sp_atk && !boosts.sp_def);
            g.set_flag(flag);
            assert!(g.has_flag(flag));assert_eq!(g.badge_count(),1);
            let boosts=g.badge_boosts();
            assert_eq!(boosts.atk,flag=="FLAG_BADGE01_GET");
            assert_eq!(boosts.def,flag=="FLAG_BADGE05_GET");
            assert_eq!(boosts.sp_atk,flag=="FLAG_BADGE07_GET");
            assert_eq!(boosts.sp_def,flag=="FLAG_BADGE07_GET");
            g.clear_flag(flag);
            assert!(!g.has_flag(flag));assert_eq!(g.badge_count(),0);
            assert!(g.defeated_trainers.iter().any(|t|t==leader));
        }
        assert!(g.gate_refusal("ViridianCity",36,10).is_some());
        for (_,flag) in &BADGES[1..7] {g.set_flag(flag);}
        assert!(g.gate_refusal("ViridianCity",36,10).is_none());
    }

    #[test]
    fn legacy_badges_migrate_once_in_memory_and_new_saves_keep_explicit_absence() {
        let mut g=game_on("PalletTown",8,9);
        g.defeated_trainers=BADGES.iter().map(|(leader,_)|leader.to_string()).collect();
        let native=g.to_save();assert!(native.badge_flags_independent);
        // New saves with defeated leaders and no badges preserve precisely
        // that state; in particular clearing one is not undone on Continue.
        g.load_save(&native);assert_eq!(g.badge_count(),0);
        let mut old_json=serde_json::to_value(&native).unwrap();
        old_json.as_object_mut().unwrap().remove("badge_flags_independent");
        let legacy:SaveState=serde_json::from_value(old_json.clone()).unwrap();
        assert!(!legacy.badge_flags_independent);
        let input=serde_json::to_value(&legacy).unwrap();
        g.load_save(&legacy);assert_eq!(g.badge_count(),8);
        for (_,flag) in BADGES {assert_eq!(g.flags.get(flag),Some(true));}
        assert_eq!(serde_json::to_value(&legacy).unwrap(),input,"input SAVE untouched");
        let migrated=g.to_save();assert!(migrated.badge_flags_independent);
        g.clear_flag("FLAG_BADGE01_GET");
        let cleared=g.to_save();g.load_save(&cleared);
        assert!(!g.has_flag("FLAG_BADGE01_GET"));assert_eq!(g.badge_count(),7);
        let roundtrip:SaveState=serde_json::from_str(&serde_json::to_string(&cleared).unwrap()).unwrap();
        g.load_save(&roundtrip);assert_eq!(g.badge_count(),7);
    }

    #[test]
    fn explicit_old_badge_spellings_canonicalize_without_a_leader_and_stay_clearable() {
        for spelling in ["badge02_get","FLAG_BADGE02_GET","hidden:FLAG_BADGE02_GET"] {
            let mut g=game_on("PalletTown",8,9);
            let mut s=g.to_save();s.story_flags.push(spelling.into());
            g.load_save(&s);
            assert_eq!(g.flags.get("FLAG_BADGE02_GET"),Some(true));
            assert_eq!(g.badge_count(),1);
            g.clear_flag("FLAG_BADGE02_GET");
            assert!(!g.has_flag("FLAG_BADGE02_GET"),"{spelling} cannot resurrect badge");
            g.load_save(&g.to_save());assert_eq!(g.badge_count(),0);
        }
    }

    #[test]
    fn original_boulder_guard_refuses_defeated_brock_until_badge_is_actually_set() {
        let mut g=game_on("Route22_NorthEntrance",7,3);
        g.defeated_trainers.push("LEADER_BROCK".into());
        step_onto(&mut g,GbButton::Up,(7,2),240);
        field029_wait_until(&mut g,"original guard refusal",|g|
            g.native_field_message.source.is_some());
        let refused=drive_scene_pressing(&mut g,500).join(" ");
        assert!(refused.contains("allowed through"),"{refused}");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ROUTE23"),0);
        // Release occurs before the already-issued player walk finishes.
        field029_wait_until(&mut g,"guard push-back physically finishes",|g|
            g.actor.tile()==(7,3) && !g.actor.is_moving());
        assert_eq!(g.actor.tile(),(7,3));
        g.set_flag("FLAG_BADGE01_GET");
        step_onto(&mut g,GbButton::Up,(7,2),240);
        field029_wait_until(&mut g,"original guard admission",|g|
            g.native_field_message.source.is_some());
        let admitted=drive_scene_pressing(&mut g,500).join(" ");
        assert!(admitted.contains("BOULDERBADGE"),"{admitted}");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ROUTE23"),1);
    }
}
