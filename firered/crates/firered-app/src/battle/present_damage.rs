//! NORMAL PRESENT's CalculateBaseDamage owner (pokemon.c:2385-2663,
//! pret/pokefirered 037335f4c725d7c9aecdac87066f2002b4bd7e14).
//!
//! This is the base returned to Cmd_damagecalc, before its external critical
//! and scripting multipliers, STAB/typecalc or random damage adjustment. The
//! current Single/Double hosts have no Link/e-Reader battle flags or per-battler
//! Enigma hold-effect override. Its native non-link item catalog and owned
//! behavior aliases are used here; dynamic Enigma effects need that owner.
use super::*;

impl Battle {
    pub(super) fn present_base_damage(&self, player: bool, power: u16, crit: bool) -> u32 {
        let (attacker, defender, atk_stages, def_stages, atk_status, def_status, reflect) = if player {
            (&self.player, &self.enemy, &self.player_stages, &self.enemy_stages,
                self.player_status, self.enemy_status, self.enemy_reflect != 0)
        } else {
            (&self.enemy, &self.player, &self.enemy_stages, &self.player_stages,
                self.enemy_status, self.player_status, self.player_reflect != 0)
        };
        normal_base_damage(attacker,atk_stages,atk_status,defender,def_stages,def_status,
            power,crit,player&&self.badges.atk,!player&&self.badges.def,reflect,false)
    }
}

/// Native NORMAL Present base arithmetic for the actual supplied participants.
/// `double_reflect` is the original DOUBLE && two non-absent defenders test;
/// critical/Helping Hand/type/random multipliers remain with their opcodes.
pub(crate) fn normal_base_damage(
    attacker:&Mon,atk_stages:&StatStages,atk_status:StatusCondition,
    defender:&Mon,def_stages:&StatStages,def_status:StatusCondition,
    power:u16,crit:bool,attack_badge:bool,defense_badge:bool,
    reflect:bool,double_reflect:bool,
)->u32 {
        // A zero override selects the original move-table power (Present: 1).
        let power=if power==0 {1}else {power};
        // attack/defense are native u16 locals. Each assignment narrows before
        // the next modifier; stat-stage results below are signed32, not u16.
        let mut attack = attacker.attack;
        let mut defense = defender.defense;
        if matches!(attacker.ability.as_deref(), Some("HUGE_POWER" | "PURE_POWER")) {
            attack = attack.wrapping_mul(2);
        }
        if attack_badge {attack = (110 * u32::from(attack) / 100) as u16;}
        if defense_badge {defense = (110 * u32::from(defense) / 100) as u16;}

        // sHoldEffectToType boosts the raw physical stat. NORMAL's only
        // native member is SILK_SCARF, whose actual holdEffectParam is 10.
        if attacker.held_behavior() == Some("SILK_SCARF") {
            attack = (u32::from(attack) * 110 / 100) as u16;
        }
        if attacker.held_behavior() == Some("CHOICE_BAND") {
            attack = (150 * u32::from(attack) / 100) as u16;
        }
        // TRANSFORM copies species into BattlePokemon, so checking the live
        // species also preserves native METAL_POWDER's transformed boundary.
        if defender.held_behavior() == Some("METAL_POWDER") && defender.species == "DITTO" {
            defense = defense.wrapping_mul(2);
        }
        if attacker.held_behavior() == Some("THICK_CLUB")
            && matches!(attacker.species.as_str(), "CUBONE" | "MAROWAK") {
            attack = attack.wrapping_mul(2);
        }
        if attacker.ability.as_deref() == Some("HUSTLE") {
            attack = (150 * u32::from(attack) / 100) as u16;
        }
        // Native ability tests use status1, never STATUS2_CONFUSION.
        let has_status1 = |s| matches!(s, StatusCondition::Poison | StatusCondition::Burn
            | StatusCondition::Paralysis | StatusCondition::Freeze | StatusCondition::Sleep(1..));
        if attacker.ability.as_deref() == Some("GUTS") && has_status1(atk_status) {
            attack = (150 * u32::from(attack) / 100) as u16;
        }
        if defender.ability.as_deref() == Some("MARVEL_SCALE") && has_status1(def_status) {
            defense = (150 * u32::from(defense) / 100) as u16;
        }

        // APPLY_STAT_MOD's actual ratio table and signed32 destination.
        const RATIOS: [(i32,i32);13] = [(10,40),(10,35),(10,30),(10,25),(10,20),(10,15),
            (10,10),(15,10),(20,10),(25,10),(30,10),(35,10),(40,10)];
        let stage = |value: u16, position: i8| {
            let (num, den) = RATIOS[(position + 6) as usize];
            i32::from(value) * num / den
        };
        let mut damage = if crit && atk_stages.attack <= 0 {i32::from(attack)}
            else {stage(attack, atk_stages.attack)};
        damage = damage.wrapping_mul(i32::from(power));
        damage = damage.wrapping_mul(2 * i32::from(attacker.level) / 5 + 2);
        let defense = if crit && def_stages.defense >= 0 {i32::from(defense)}
            else {stage(defense, def_stages.defense)};
        // ARM __divsi3 returns zero for a zero denominator. Ordinary native
        // species stats cannot reach it; retain the machine's division leaf
        // for owned diagnostic stats as the shared damage core does.
        damage = damage.checked_div(defense).unwrap_or(0);
        damage /= 50;
        if atk_status == StatusCondition::Burn && attacker.ability.as_deref() != Some("GUTS") {
            damage /= 2;
        }
        if reflect && !crit {damage=if double_reflect {2*(damage/3)}else{damage/2};}
        if damage == 0 {damage = 1;}
        damage.wrapping_add(2) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(serde::Deserialize,Debug)]
    struct Case {
        suite:String,actor:u8,attack:u16,defense:u16,level:u8,
        attack_stage:i8,defense_stage:i8,power:u16,critical:u8,reflect:u8,
        attacker_species:String,defender_species:String,attacker_ability:String,defender_ability:String,
        attacker_item:String,defender_item:String,attacker_status:String,defender_status:String,
        badges:u8,#[serde(alias="base")] damage:u32,dynamic_power:u16,
    }
    fn optional(value:&str)->Option<String> {
        (value!="NONE").then(||value.to_owned())
    }
    fn status(value:&str)->StatusCondition {
        match value {
            "NONE"=>StatusCondition::None,"POISON"=>StatusCondition::Poison,
            "BURN"=>StatusCondition::Burn,"FREEZE"=>StatusCondition::Freeze,
            "PARALYSIS"=>StatusCondition::Paralysis,"SLEEP3"=>StatusCondition::Sleep(3),
            // The C arithmetic input has status1=0 here. Volatile confusion
            // must not activate either status1-dependent native ability.
            "CONFUSION"=>StatusCondition::Confusion(3),
            _=>panic!("unadmitted native status {value}"),
        }
    }
    #[test]
    fn present_base_matches_complete_native_calculate_base_damage_all_stages_and_modifiers() {
        let dex=Pokedex::shared();
        let mon=Mon::new(dex,"DELIBIRD",37,&["PRESENT"]);
        let mut b=Battle::new(dex,vec![mon],"DELIBIRD",50,41);
        let rows=include_str!("../../../../assets/recreation-battle-pp/present-damage-native/trace.jsonl");
        let mut counts=[0;4];
        for line in rows.lines() {
            let c:Case=serde_json::from_str(line).unwrap();
            let player=c.actor==0;
            let (attacker,defender)=if player {(&mut b.player,&mut b.enemy)}else {(&mut b.enemy,&mut b.player)};
            attacker.species=c.attacker_species.clone();defender.species=c.defender_species.clone();
            attacker.attack=c.attack;defender.defense=c.defense;attacker.level=c.level;
            attacker.hp=90;attacker.max_hp=100;defender.hp=90;defender.max_hp=100;
            attacker.ability=optional(&c.attacker_ability);defender.ability=optional(&c.defender_ability);
            attacker.held_item=optional(&c.attacker_item);defender.held_item=optional(&c.defender_item);
            b.player_stages=StatStages::default();b.enemy_stages=StatStages::default();
            let (astage,dstage,astatus,dstatus)=if player {(&mut b.player_stages,&mut b.enemy_stages,&mut b.player_status,&mut b.enemy_status)}
                else {(&mut b.enemy_stages,&mut b.player_stages,&mut b.enemy_status,&mut b.player_status)};
            astage.attack=c.attack_stage;dstage.defense=c.defense_stage;
            *astatus=status(&c.attacker_status);*dstatus=status(&c.defender_status);
            b.badges=firered_data::BadgeBoosts {atk:c.badges&1!=0,def:c.badges&2!=0,sp_atk:c.badges&4!=0,sp_def:c.badges&4!=0};
            b.player_reflect=if !player {c.reflect}else{0};b.enemy_reflect=if player {c.reflect}else{0};
            assert_eq!(b.present_base_damage(player,c.power,c.critical!=0),c.damage,"original CalculateBaseDamage {c:?}");
            assert_eq!(c.dynamic_power,if c.power==0 {1}else{c.power},"zero override selects the native Present table power1");
            counts[match c.suite.as_str() {"all-native-stages"=>0,"native-modifiers"=>1,"diagnostic-u16-narrowing"=>2,"zero-override-table-power"=>3,_=>panic!("unknown C suite")}]+=1;
        }
        assert_eq!(counts,[12168,2448,648,8]);
    }

    #[test]
    fn present_double_base_matches_native_four_positions_absence_reflect_and_modifiers() {
        #[derive(serde::Deserialize,Debug)]
        struct DoubleCase {
            #[serde(flatten)] common:Case,
            target:u8,absent:u8,defender_count:u8,partner_hp_zero:u8,
        }
        let dex=Pokedex::shared();
        let mut attacker=Mon::new(dex,"DELIBIRD",37,&["PRESENT"]);
        let mut defender=Mon::new(dex,"DELIBIRD",50,&["PRESENT"]);
        let mut counts=[0;4];
        for line in include_str!("../../../../assets/recreation-battle-pp/present-double-damage-native/trace.jsonl").lines() {
            let d:DoubleCase=serde_json::from_str(line).unwrap();let c=&d.common;
            attacker.species=c.attacker_species.clone();defender.species=c.defender_species.clone();
            attacker.attack=c.attack;defender.defense=c.defense;attacker.level=c.level;
            attacker.ability=optional(&c.attacker_ability);defender.ability=optional(&c.defender_ability);
            attacker.held_item=optional(&c.attacker_item);defender.held_item=optional(&c.defender_item);
            let mut astage=StatStages::default();astage.attack=c.attack_stage;
            let mut dstage=StatStages::default();dstage.defense=c.defense_stage;
            assert_ne!(c.actor,d.target,"different physical battlers");
            let count=(0..4).filter(|id|id&1==usize::from(d.target&1)&&d.absent&(1<<id)==0).count();
            assert_eq!(usize::from(d.defender_count),count,"native CountAlive uses absence flags");
            if d.partner_hp_zero!=0 {assert_eq!(d.defender_count,2,"zero HP alone is still non-absent");}
            let base=normal_base_damage(&attacker,&astage,status(&c.attacker_status),
                &defender,&dstage,status(&c.defender_status),c.power,c.critical!=0,
                c.actor&1==0&&c.badges&1!=0,d.target&1==0&&c.badges&2!=0,
                c.reflect!=0,count==2);
            assert_eq!(base,c.damage,"literal original Double CalculateBaseDamage {d:?}");
            assert_eq!(c.dynamic_power,c.power);
            counts[match c.suite.as_str(){"all-native-stages"=>0,"four-native-positions"=>1,
                "native-modifiers"=>2,"zero-hp-not-absent"=>3,_=>panic!("unknown native Double suite")}]+=1;
        }
        assert_eq!(counts,[4056,480,13440,144]);
    }

    #[test]
    fn present_base_owned_item_aliases_keep_native_stat_arithmetic_and_identity() {
        // The exact bases below are native-modifiers C rows, actor0, raw
        // Atk103/Def73/level37, stages0, power80, no crit/Reflect/badges.
        for (native,species,on_defender,expected) in [("SILK_SCARF","DELIBIRD",false,41),
            ("CHOICE_BAND","DELIBIRD",false,56),("THICK_CLUB","CUBONE",false,74),
            ("METAL_POWDER","DITTO",true,20)] {
            let alias=format!("CUSTOM_PRESENT_{native}");
            let mut item=firered_data::ItemDb::shared().get(native).unwrap().clone();
            item.name=alias.clone();item.behavior=Some(native.into());
            let mut dex=Pokedex::shared().clone();
            dex.set_preview_items(firered_data::ItemDb::with_overrides([item]));
            let mon=Mon::new(&dex,if on_defender {"DELIBIRD"}else{species},37,&["PRESENT"]);
            let mut b=Battle::new(&dex,vec![mon],if on_defender {species}else{"DELIBIRD"},50,41);
            b.player.attack=103;b.enemy.defense=73;
            b.player.ability=None;b.enemy.ability=None;
            if on_defender {b.enemy.held_item=Some(alias.clone());}else {b.player.held_item=Some(alias.clone());}
            assert_eq!(b.present_base_damage(true,80,false),expected,"owned {native}");
            assert_eq!(if on_defender {b.enemy.held_item.as_deref()}else{b.player.held_item.as_deref()},Some(alias.as_str()));
            assert!(firered_data::ItemDb::shared().get(&alias).is_none(),"owned catalog must not escape to the native singleton");
        }
    }
}
