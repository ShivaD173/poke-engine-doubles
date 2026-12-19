use super::abilities::Abilities;
use super::state::{PokemonVolatileStatus, Terrain, Weather};
use crate::choices::{Choice, MoveCategory};
use crate::choices::{Choices, MoveChoiceTarget};
use crate::state::{
    Pokemon, PokemonBoostableStat, PokemonIndex, PokemonStatus, PokemonType, Side, SideReference,
    SideSlot, SlotReference, State,
};

#[rustfmt::skip]
const TYPE_MATCHUP_DAMAGE_MULTIPICATION: [[f32; 19]; 19] = [
/*         0    1    2    3    4    5    6    7    8    9   10   11   12   13   14   15   16   17   18  */
/*  0 */ [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.5, 0.0, 1.0, 1.0, 0.5, 1.0, 1.0],
/*  1 */ [1.0, 0.5, 0.5, 1.0, 2.0, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 0.5, 1.0, 0.5, 1.0, 2.0, 1.0, 1.0],
/*  2 */ [1.0, 2.0, 0.5, 1.0, 0.5, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0, 2.0, 1.0, 0.5, 1.0, 1.0, 1.0, 1.0],
/*  3 */ [1.0, 1.0, 2.0, 0.5, 0.5, 1.0, 1.0, 1.0, 0.0, 2.0, 1.0, 1.0, 1.0, 1.0, 0.5, 1.0, 1.0, 1.0, 1.0],
/*  4 */ [1.0, 0.5, 2.0, 1.0, 0.5, 1.0, 1.0, 0.5, 2.0, 0.5, 1.0, 0.5, 2.0, 1.0, 0.5, 1.0, 0.5, 1.0, 1.0],
/*  5 */ [1.0, 0.5, 0.5, 1.0, 2.0, 0.5, 1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 0.5, 1.0, 1.0],
/*  6 */ [2.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 0.5, 1.0, 0.5, 0.5, 0.5, 2.0, 0.0, 1.0, 2.0, 2.0, 0.5, 1.0],
/*  7 */ [1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 0.5, 0.5, 1.0, 1.0, 1.0, 0.5, 0.5, 1.0, 1.0, 0.0, 2.0, 1.0],
/*  8 */ [1.0, 2.0, 1.0, 2.0, 0.5, 1.0, 1.0, 2.0, 1.0, 0.0, 1.0, 0.5, 2.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0],
/*  9 */ [1.0, 1.0, 1.0, 0.5, 2.0, 1.0, 2.0, 1.0, 1.0, 1.0, 1.0, 2.0, 0.5, 1.0, 1.0, 1.0, 0.5, 1.0, 1.0],
/* 10 */ [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 0.5, 1.0, 1.0, 1.0, 1.0, 0.0, 0.5, 1.0, 1.0],
/* 11 */ [1.0, 0.5, 1.0, 1.0, 2.0, 1.0, 0.5, 0.5, 1.0, 0.5, 2.0, 1.0, 1.0, 0.5, 1.0, 2.0, 0.5, 0.5, 1.0],
/* 12 */ [1.0, 2.0, 1.0, 1.0, 1.0, 2.0, 0.5, 1.0, 0.5, 2.0, 1.0, 2.0, 1.0, 1.0, 1.0, 1.0, 0.5, 1.0, 1.0],
/* 13 */ [0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 2.0, 1.0, 0.5, 1.0, 1.0, 1.0],
/* 14 */ [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 0.5, 0.0, 1.0],
/* 15 */ [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.5, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 2.0, 1.0, 0.5, 1.0, 0.5, 1.0],
/* 16 */ [1.0, 0.5, 0.5, 0.5, 1.0, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0, 0.5, 2.0, 1.0],
/* 17 */ [1.0, 0.5, 1.0, 1.0, 1.0, 1.0, 2.0, 0.5, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 0.5, 1.0, 1.0],
/* 18 */ [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0]
];

pub const CRIT_MULTIPLIER: f32 = 1.5;

#[allow(dead_code)]
pub enum DamageRolls {
    Average,
    Min,
    Max,
}

fn type_enum_to_type_matchup_int(type_enum: &PokemonType) -> usize {
    match type_enum {
        PokemonType::NORMAL => 0,
        PokemonType::FIRE => 1,
        PokemonType::WATER => 2,
        PokemonType::ELECTRIC => 3,
        PokemonType::GRASS => 4,
        PokemonType::ICE => 5,
        PokemonType::FIGHTING => 6,
        PokemonType::POISON => 7,
        PokemonType::GROUND => 8,
        PokemonType::FLYING => 9,
        PokemonType::PSYCHIC => 10,
        PokemonType::BUG => 11,
        PokemonType::ROCK => 12,
        PokemonType::GHOST => 13,
        PokemonType::DRAGON => 14,
        PokemonType::DARK => 15,
        PokemonType::STEEL => 16,
        PokemonType::FAIRY => 17,
        PokemonType::TYPELESS => 18,
        PokemonType::STELLAR => 18, // Stellar is typeless for type effectiveness
    }
}

pub fn type_effectiveness_modifier(attacking_type: &PokemonType, defender: &Pokemon) -> f32 {
    #[cfg(not(feature = "terastallization"))]
    let defending_types = defender.types;
    #[cfg(feature = "terastallization")]
    let defending_types = if defender.terastallized {
        (defender.tera_type, PokemonType::TYPELESS)
    } else {
        defender.types
    };
    _type_effectiveness_modifier(attacking_type, &defending_types)
}

fn _type_effectiveness_modifier(
    attacking_type: &PokemonType,
    defending_types: &(PokemonType, PokemonType),
) -> f32 {
    let mut modifier = 1.0;
    let attacking_type_index = type_enum_to_type_matchup_int(attacking_type);
    modifier = modifier
        * TYPE_MATCHUP_DAMAGE_MULTIPICATION[attacking_type_index]
            [type_enum_to_type_matchup_int(&defending_types.0)];
    modifier = modifier
        * TYPE_MATCHUP_DAMAGE_MULTIPICATION[attacking_type_index]
            [type_enum_to_type_matchup_int(&defending_types.1)];
    modifier
}

fn weather_modifier(attacking_move_type: &PokemonType, weather: &Weather) -> f32 {
    match weather {
        Weather::SUN => match attacking_move_type {
            PokemonType::FIRE => 1.5,
            PokemonType::WATER => 0.5,
            _ => 1.0,
        },
        Weather::RAIN => match attacking_move_type {
            PokemonType::WATER => 1.5,
            PokemonType::FIRE => 0.5,
            _ => 1.0,
        },
        Weather::HARSHSUN => match attacking_move_type {
            PokemonType::FIRE => 1.5,
            PokemonType::WATER => 0.0,
            _ => 1.0,
        },
        Weather::HEAVYRAIN => match attacking_move_type {
            PokemonType::WATER => 1.5,
            PokemonType::FIRE => 0.0,
            _ => 1.0,
        },
        _ => 1.0,
    }
}

fn stab_modifier(attacking_move_type: &PokemonType, active_pkmn: &Pokemon) -> f32 {
    if attacking_move_type == &PokemonType::TYPELESS {
        return 1.0;
    }

    let active_types = active_pkmn.types;
    let move_has_basic_stab =
        attacking_move_type == &active_types.0 || attacking_move_type == &active_types.1;
    if active_pkmn.terastallized {
        if &active_pkmn.tera_type == attacking_move_type && move_has_basic_stab {
            return 2.0;
        } else if &active_pkmn.tera_type == attacking_move_type || move_has_basic_stab {
            return 1.5;
        }
    } else if move_has_basic_stab {
        return 1.5;
    }
    1.0
}

fn burn_modifier(
    attacking_move_category: &MoveCategory,
    attacking_pokemon_status: &PokemonStatus,
) -> f32 {
    if attacking_pokemon_status == &PokemonStatus::BURN
        && attacking_move_category == &MoveCategory::Physical
    {
        return 0.5;
    }

    1.0
}

fn terrain_modifier(
    terrain: &Terrain,
    attacker: &Pokemon,
    defender: &Pokemon,
    choice: &Choice,
) -> f32 {
    let terrain_boost = 5325.0 / 4096.0;

    match terrain {
        Terrain::ELECTRICTERRAIN => {
            if choice.move_type == PokemonType::ELECTRIC && attacker.is_grounded() {
                terrain_boost
            } else {
                1.0
            }
        }
        Terrain::GRASSYTERRAIN => {
            if choice.move_type == PokemonType::GRASS && attacker.is_grounded() {
                terrain_boost
            } else if matches!(
                choice.move_id,
                Choices::EARTHQUAKE | Choices::BULLDOZE | Choices::MAGNITUDE
            ) && defender.is_grounded()
            {
                0.5
            } else {
                1.0
            }
        }
        Terrain::MISTYTERRAIN => {
            if choice.move_type == PokemonType::DRAGON && defender.is_grounded() {
                0.5
            } else {
                1.0
            }
        }
        Terrain::PSYCHICTERRAIN => {
            if choice.move_type == PokemonType::PSYCHIC && attacker.is_grounded() {
                terrain_boost
            } else {
                1.0
            }
        }
        Terrain::NONE => 1.0,
    }
}

fn volatile_status_modifier(
    choice: &Choice,
    attacking_slot: &SideSlot,
    defending_slot: &SideSlot,
) -> f32 {
    let mut modifier = 1.0;
    let atk = &attacking_slot.volatile_statuses;

    if atk.contains(&PokemonVolatileStatus::FLASHFIRE) && choice.move_type == PokemonType::FIRE {
        modifier *= 1.5;
    }
    if atk.contains(&PokemonVolatileStatus::SLOWSTART) && choice.category == MoveCategory::Physical
    {
        modifier *= 0.5;
    }
    if (atk.contains(&PokemonVolatileStatus::PROTOSYNTHESISATK)
        || atk.contains(&PokemonVolatileStatus::QUARKDRIVEATK))
        && choice.category == MoveCategory::Physical
    {
        modifier *= 1.3;
    }
    if (atk.contains(&PokemonVolatileStatus::PROTOSYNTHESISSPA)
        || atk.contains(&PokemonVolatileStatus::QUARKDRIVESPA))
        && choice.category == MoveCategory::Special
    {
        modifier *= 1.3;
    }

    let def = &defending_slot.volatile_statuses;

    if def.contains(&PokemonVolatileStatus::MAGNETRISE)
        && choice.move_type == PokemonType::GROUND
        && choice.move_id != Choices::THOUSANDARROWS
    {
        return 0.0;
    }
    if def.contains(&PokemonVolatileStatus::PHANTOMFORCE)
        || def.contains(&PokemonVolatileStatus::SHADOWFORCE)
        || def.contains(&PokemonVolatileStatus::BOUNCE)
        || def.contains(&PokemonVolatileStatus::DIG)
        || def.contains(&PokemonVolatileStatus::DIVE)
        || def.contains(&PokemonVolatileStatus::FLY)
    {
        return 0.0;
    }
    if def.contains(&PokemonVolatileStatus::TARSHOT) && choice.move_type == PokemonType::FIRE {
        modifier *= 2.0;
    }
    if def.contains(&PokemonVolatileStatus::GLAIVERUSH) {
        modifier *= 2.0;
    }
    if (def.contains(&PokemonVolatileStatus::PROTOSYNTHESISDEF)
        || def.contains(&PokemonVolatileStatus::QUARKDRIVEDEF))
        && choice.category == MoveCategory::Physical
    {
        modifier /= 1.3;
    }
    if (def.contains(&PokemonVolatileStatus::PROTOSYNTHESISSPD)
        || def.contains(&PokemonVolatileStatus::QUARKDRIVESPD))
        && choice.category == MoveCategory::Special
    {
        modifier /= 1.3;
    }

    modifier
}

fn get_defending_types(
    slot: &SideSlot,
    defending_pkmn: &Pokemon,
    attacking_pkmn: &Pokemon,
    attacking_choice: &Choice,
) -> (PokemonType, PokemonType) {
    let mut defender_types =
        if defending_pkmn.terastallized && !(defending_pkmn.tera_type == PokemonType::STELLAR) {
            (defending_pkmn.tera_type, PokemonType::TYPELESS)
        } else {
            defending_pkmn.types
        };
    if slot
        .volatile_statuses
        .contains(&PokemonVolatileStatus::ROOST)
    {
        if defender_types.0 == PokemonType::FLYING {
            defender_types = (PokemonType::TYPELESS, defender_types.1);
        }
        if defender_types.1 == PokemonType::FLYING {
            defender_types = (defender_types.0, PokemonType::TYPELESS);
        }
    }
    if (attacking_pkmn.ability == Abilities::SCRAPPY
        || attacking_pkmn.ability == Abilities::MINDSEYE)
        && (attacking_choice.move_type == PokemonType::NORMAL
            || attacking_choice.move_type == PokemonType::FIGHTING)
    {
        if defender_types.0 == PokemonType::GHOST {
            defender_types = (PokemonType::TYPELESS, defender_types.1);
        }
        if defender_types.1 == PokemonType::GHOST {
            defender_types = (defender_types.0, PokemonType::TYPELESS);
        }
    }
    defender_types
}

fn get_attacking_and_defending_stats(
    attacker: &Pokemon,
    defender: &Pokemon,
    attacking_side: &Side,
    attacking_slot_ref: &SlotReference,
    defending_side: &Side,
    defending_slot_ref: &SlotReference,
    state: &State,
    choice: &Choice,
    effective_weather: Weather,
) -> (i16, i16, i16, i16) {
    let mut should_calc_attacker_boost = true;
    let mut should_calc_defender_boost = true;
    let (attacking_stat, defending_stat);
    let (
        mut attacking_final_stat,
        mut defending_final_stat,
        mut crit_attacking_stat,
        mut crit_defending_stat,
    );

    match choice.category {
        MoveCategory::Physical => {
            if attacking_side
                .get_slot_immutable(attacking_slot_ref)
                .attack_boost
                > 0
            {
                crit_attacking_stat = attacking_side
                    .calculate_boosted_stat(attacking_slot_ref, PokemonBoostableStat::Attack);
            } else {
                crit_attacking_stat = attacker.attack;
            }
            if defending_side
                .get_slot_immutable(defending_slot_ref)
                .defense_boost
                <= 0
            {
                crit_defending_stat = defending_side
                    .calculate_boosted_stat(defending_slot_ref, PokemonBoostableStat::Defense);
            } else {
                crit_defending_stat = defender.defense;
            }

            // Unaware checks
            if defender.ability == Abilities::UNAWARE && attacker.ability != Abilities::MOLDBREAKER
            {
                should_calc_attacker_boost = false;
            }
            if attacker.ability == Abilities::UNAWARE && defender.ability != Abilities::MOLDBREAKER
            {
                should_calc_defender_boost = false;
            }

            // Get the attacking stat

            // checks for moves that change which stat is used for the attacking_stat
            if choice.move_id == Choices::FOULPLAY {
                if should_calc_attacker_boost {
                    attacking_final_stat = defending_side
                        .calculate_boosted_stat(defending_slot_ref, PokemonBoostableStat::Attack);
                } else {
                    attacking_final_stat = defender.attack;
                }
                attacking_stat = PokemonBoostableStat::Attack;
                crit_attacking_stat = defending_side
                    .get_active_immutable(defending_slot_ref)
                    .attack;
            } else if choice.move_id == Choices::BODYPRESS {
                if should_calc_attacker_boost {
                    attacking_final_stat = attacking_side
                        .calculate_boosted_stat(attacking_slot_ref, PokemonBoostableStat::Defense);
                } else {
                    attacking_final_stat = attacker.defense;
                }
                attacking_stat = PokemonBoostableStat::Defense;
                crit_attacking_stat = attacking_side
                    .get_active_immutable(attacking_slot_ref)
                    .defense;
            } else if should_calc_attacker_boost {
                attacking_final_stat = attacking_side
                    .calculate_boosted_stat(attacking_slot_ref, PokemonBoostableStat::Attack);
                attacking_stat = PokemonBoostableStat::Attack;
            } else {
                attacking_final_stat = attacker.attack;
                attacking_stat = PokemonBoostableStat::Attack;
            }

            // Get the defending stat
            defending_stat = PokemonBoostableStat::Defense;
            if should_calc_defender_boost {
                defending_final_stat = defending_side
                    .calculate_boosted_stat(defending_slot_ref, PokemonBoostableStat::Defense);
            } else {
                defending_final_stat = defender.defense;
            }
        }
        MoveCategory::Special => {
            attacking_stat = PokemonBoostableStat::SpecialAttack;

            if attacking_side
                .get_slot_immutable(attacking_slot_ref)
                .special_attack_boost
                > 0
            {
                crit_attacking_stat = attacking_side.calculate_boosted_stat(
                    attacking_slot_ref,
                    PokemonBoostableStat::SpecialAttack,
                );
            } else {
                crit_attacking_stat = attacker.special_attack;
            }
            if defending_side
                .get_slot_immutable(defending_slot_ref)
                .special_defense_boost
                <= 0
            {
                crit_defending_stat = defending_side.calculate_boosted_stat(
                    defending_slot_ref,
                    PokemonBoostableStat::SpecialDefense,
                );
            } else {
                crit_defending_stat = defender.special_defense;
            }

            // Unaware checks
            if defender.ability == Abilities::UNAWARE && attacker.ability != Abilities::MOLDBREAKER
            {
                should_calc_attacker_boost = false;
            }
            if attacker.ability == Abilities::UNAWARE && defender.ability != Abilities::MOLDBREAKER
            {
                should_calc_defender_boost = false;
            }

            // Get the attacking stat
            if should_calc_attacker_boost {
                attacking_final_stat = attacking_side.calculate_boosted_stat(
                    attacking_slot_ref,
                    PokemonBoostableStat::SpecialAttack,
                );
            } else {
                attacking_final_stat = attacker.special_attack;
            }

            // Get the defending stat
            // check for moves that change which stat is used for the defending_stat
            if choice.move_id == Choices::PSYSHOCK
                || choice.move_id == Choices::SECRETSWORD
                || choice.move_id == Choices::PSYSTRIKE
            {
                if defending_side
                    .get_slot_immutable(defending_slot_ref)
                    .defense_boost
                    <= 0
                {
                    crit_defending_stat = defending_side
                        .calculate_boosted_stat(defending_slot_ref, PokemonBoostableStat::Defense);
                } else {
                    crit_defending_stat = defender.defense;
                }

                defending_stat = PokemonBoostableStat::Defense;
                if should_calc_defender_boost {
                    defending_final_stat = defending_side
                        .calculate_boosted_stat(defending_slot_ref, PokemonBoostableStat::Defense);
                } else {
                    defending_final_stat = defender.defense;
                }
            } else {
                defending_stat = PokemonBoostableStat::SpecialDefense;
                if should_calc_defender_boost {
                    defending_final_stat = defending_side.calculate_boosted_stat(
                        defending_slot_ref,
                        PokemonBoostableStat::SpecialDefense,
                    );
                } else {
                    defending_final_stat = defender.special_defense;
                }
            }
        }
        _ => panic!("Can only calculate damage for physical or special moves"),
    }

    if effective_weather == Weather::SNOW
        && defender.has_type(&PokemonType::ICE)
        && defending_stat == PokemonBoostableStat::Defense
    {
        defending_final_stat = (defending_final_stat as f32 * 1.5) as i16;
        crit_defending_stat = (crit_defending_stat as f32 * 1.5) as i16;
    } else if effective_weather == Weather::SAND
        && defender.has_type(&PokemonType::ROCK)
        && defending_stat == PokemonBoostableStat::SpecialDefense
    {
        defending_final_stat = (defending_final_stat as f32 * 1.5) as i16;
        crit_defending_stat = (crit_defending_stat as f32 * 1.5) as i16;
    }

    let neutralizing_gas_is_active = state.neutralizing_gas_is_active();

    if attacking_stat == PokemonBoostableStat::Attack
        && attacker.ability != Abilities::TABLETSOFRUIN
        && attacker.ability != Abilities::MOLDBREAKER
        && state.ability_is_active(Abilities::TABLETSOFRUIN)
        && !neutralizing_gas_is_active
    {
        attacking_final_stat = (attacking_final_stat as f32 * 0.75) as i16;
        crit_attacking_stat = (crit_attacking_stat as f32 * 0.75) as i16;
    } else if attacking_stat == PokemonBoostableStat::SpecialAttack
        && attacker.ability != Abilities::VESSELOFRUIN
        && attacker.ability != Abilities::MOLDBREAKER
        && state.ability_is_active(Abilities::VESSELOFRUIN)
        && !neutralizing_gas_is_active
    {
        attacking_final_stat = (attacking_final_stat as f32 * 0.75) as i16;
        crit_attacking_stat = (crit_attacking_stat as f32 * 0.75) as i16;
    }

    if defending_stat == PokemonBoostableStat::Defense
        && defender.ability != Abilities::SWORDOFRUIN
        && state.ability_is_active(Abilities::SWORDOFRUIN)
        && !neutralizing_gas_is_active
    {
        defending_final_stat = (defending_final_stat as f32 * 0.75) as i16;
        crit_defending_stat = (crit_defending_stat as f32 * 0.75) as i16;
    } else if defending_stat == PokemonBoostableStat::SpecialDefense
        && defender.ability != Abilities::BEADSOFRUIN
        && state.ability_is_active(Abilities::BEADSOFRUIN)
        && !neutralizing_gas_is_active
    {
        defending_final_stat = (defending_final_stat as f32 * 0.75) as i16;
        crit_defending_stat = (crit_defending_stat as f32 * 0.75) as i16;
    }

    (
        attacking_final_stat,
        defending_final_stat,
        crit_attacking_stat,
        crit_defending_stat,
    )
}

// Showdown rounds fixed-point modifiers to nearest, with exact halves down.
// The random factor, critical multiplier and resistances instead round down.
#[inline]
fn modify(value: u32, multiplier: u32) -> u32 {
    (value * multiplier + 2047) >> 12
}

#[derive(Clone, Copy, Default)]
pub(crate) struct DamageRange {
    base: u32,
    stab: u32,
    effectiveness: u32,
    final_modifier: u32,
    burn: bool,
}

impl DamageRange {
    pub(crate) fn is_immune(self) -> bool {
        self.base == 0 || self.effectiveness == 0
    }

    #[inline]
    pub(crate) fn roll(self, percent: u32) -> i16 {
        if self.is_immune() {
            return 0;
        }
        let randomized = self.base * percent / 100;
        let stab = modify(randomized, self.stab);
        // Effectiveness is a power of two. Four units represent neutral damage.
        let mut damage = (stab * self.effectiveness) >> 2;
        if self.burn {
            damage /= 2;
        }
        modify(damage, self.final_modifier).clamp(1, i16::MAX as u32) as i16
    }

    pub(crate) fn rolls(self) -> impl Iterator<Item = i16> {
        (85..=100).map(move |percent| self.roll(percent))
    }

    pub(crate) fn mean(self) -> i16 {
        (self.rolls().map(i32::from).sum::<i32>() / 16) as i16
    }
}

pub(crate) fn damage_ranges(
    state: &State,
    attacking_side_ref: SideReference,
    attacking_slot_ref: &SlotReference,
    target_side_ref: SideReference,
    target_slot_ref: &SlotReference,
    choice: &Choice,
) -> Option<(DamageRange, DamageRange)> {
    if choice.category == MoveCategory::Status || choice.category == MoveCategory::Switch {
        return None;
    } else if choice.base_power == 0.0 {
        return Some(Default::default());
    }
    let attacking_side = state.get_side_immutable(attacking_side_ref);
    let attacking_slot = attacking_side.get_slot_immutable(attacking_slot_ref);
    let defending_side = state.get_side_immutable(target_side_ref);
    let defending_slot = defending_side.get_slot_immutable(target_slot_ref);
    let attacker = attacking_side.get_active_immutable(attacking_slot_ref);
    let defender = defending_side.get_active_immutable(target_slot_ref);

    let effective_weather = if attacker.ability == Abilities::MEGASOL {
        Weather::SUN
    } else {
        state.get_weather()
    };

    let (attacking_stat, defending_stat, crit_attacking_stat, crit_defending_stat) =
        get_attacking_and_defending_stats(
            attacker,
            defender,
            attacking_side,
            attacking_slot_ref,
            defending_side,
            target_slot_ref,
            state,
            &choice,
            effective_weather,
        );

    let defending_types = get_defending_types(defending_slot, defender, attacker, choice);
    let effectiveness = if defender.terastallized && choice.move_type == PokemonType::STELLAR {
        2.0
    } else if defender.ability == Abilities::TERASHELL && defender.hp == defender.maxhp {
        0.5
    } else {
        _type_effectiveness_modifier(&choice.move_type, &defending_types)
    };
    let weather = weather_modifier(&choice.move_type, &effective_weather);
    let volatile = volatile_status_modifier(choice, attacking_slot, defending_slot);
    if effectiveness == 0.0 || weather == 0.0 || volatile == 0.0 {
        return Some(Default::default());
    }
    let mut power =
        choice.base_power * terrain_modifier(&state.get_terrain(), attacker, defender, choice);
    let statuses = &attacking_slot.volatile_statuses;
    if statuses.contains(&PokemonVolatileStatus::HELPINGHAND) {
        power *= 1.5;
    }
    if statuses.contains(&PokemonVolatileStatus::CHARGE)
        && choice.move_type == PokemonType::ELECTRIC
    {
        power *= 2.0;
    }
    // Round positive base power to nearest, breaking ties downward.
    let power = (power - 0.5).ceil().max(1.0) as u32;
    let spread = choice.spread_hit.unwrap_or(matches!(
        choice.move_choice_target,
        MoveChoiceTarget::AllFoes | MoveChoiceTarget::AllOther
    ));
    let stab = stab_modifier(&choice.move_type, attacker);
    let stab = if choice.adaptability && stab == 2.0 {
        9216
    } else if choice.adaptability && stab == 1.5 {
        8192
    } else {
        (stab * 4096.0) as u32
    };
    let burn = !choice.guts
        && choice.move_id != Choices::FACADE
        && burn_modifier(&choice.category, &attacker.status) < 1.0;
    let conditions = &defending_side.side_conditions;
    let screen = attacker.ability != Abilities::INFILTRATOR
        && (conditions.aurora_veil > 0
            || (conditions.reflect > 0 && choice.category == MoveCategory::Physical)
            || (conditions.light_screen > 0 && choice.category == MoveCategory::Special));
    let level_power = (2 * attacker.level as u32 / 5 + 2) * power;
    let range = |attack: i16, defense: i16, critical: bool| {
        let attack = modify(attack as u32, choice.attack_modifier).max(1);
        let defense = modify(defense as u32, choice.defense_modifier).max(1);
        let mut base = level_power * attack / (50 * defense) + 2;
        if spread {
            base = modify(base, 3072);
        }
        base = modify(base, (weather * 4096.0) as u32);
        if critical {
            base = base * 3 / 2;
        }
        let mut final_modifier = (choice.damage_modifier as f32 * volatile) as u32;
        if screen && !critical {
            final_modifier = (final_modifier * 2732 + 2048) >> 12;
        }
        DamageRange {
            base,
            stab,
            effectiveness: (effectiveness * 4.0) as u32,
            final_modifier,
            burn,
        }
    };
    Some((
        range(attacking_stat, defending_stat, false),
        range(crit_attacking_stat, crit_defending_stat, true),
    ))
}

pub fn calculate_damage(
    state: &State,
    attacking_side_ref: SideReference,
    attacking_slot_ref: &SlotReference,
    target_side_ref: SideReference,
    target_slot_ref: &SlotReference,
    choice: &Choice,
    damage_rolls: DamageRolls,
) -> Option<(i16, i16)> {
    let (normal, critical) = damage_ranges(
        state,
        attacking_side_ref,
        attacking_slot_ref,
        target_side_ref,
        target_slot_ref,
        choice,
    )?;
    let select = |range: DamageRange| match damage_rolls {
        DamageRolls::Average => range.mean(),
        DamageRolls::Min => range.roll(85),
        DamageRolls::Max => range.roll(100),
    };
    Some((select(normal), select(critical)))
}

pub fn calculate_futuresight_damage(
    _attacking_side: &Side,
    _defending_side: &Side,
    _attacking_side_pokemon_index: &PokemonIndex,
) -> i16 {
    0
}
