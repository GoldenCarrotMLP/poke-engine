#![cfg(not(any(feature = "gen1", feature = "gen2", feature = "gen3")))]
// (PokeSim fork) Z-Moves: src/genx/zpower.rs, src/genx/zmoves.rs.

use poke_engine::choices::Choices;
use poke_engine::engine::generate_instructions::generate_instructions_from_move_pair;
use poke_engine::engine::state::{MoveChoice, PokemonVolatileStatus};
use poke_engine::instruction::{Instruction, StateInstructions};
use poke_engine::state::{PokemonMoveIndex, PokemonType, SideReference, State};

fn generate(state: &mut State, one: MoveChoice, two: MoveChoice) -> Vec<StateInstructions> {
    let before = format!("{:?}", state);
    let instructions = generate_instructions_from_move_pair(state, &one, &two, false);
    assert_eq!(before, format!("{:?}", state), "the state is left as it was");
    instructions
}

// The damage side two took, weighted by each branch's chance.
fn damage_to_side_two(instructions: &[StateInstructions]) -> f32 {
    instructions
        .iter()
        .map(|si| {
            let dealt: i16 = si
                .instruction_list
                .iter()
                .map(|i| match i {
                    Instruction::Damage(d) if d.side_ref == SideReference::SideTwo => d.damage_amount,
                    _ => 0,
                })
                .sum();
            dealt as f32 * si.percentage / 100.0
        })
        .sum()
}

fn fire_state() -> State {
    let mut state = State::default();
    state.side_one.get_active().replace_move(PokemonMoveIndex::M0, Choices::FLAMETHROWER);
    state.side_one.get_active().replace_move(PokemonMoveIndex::M1, Choices::SURF);
    state.side_one.get_active().z_crystal = PokemonType::FIRE;
    state.side_two.get_active().hp = 500;
    state.side_two.get_active().maxhp = 500;
    state
}

#[test]
fn test_z_move_is_offered_for_the_crystals_type_only() {
    let state = fire_state();
    let (s1, s2) = state.get_all_options();
    assert!(s1.contains(&MoveChoice::MoveZ(PokemonMoveIndex::M0)), "Flamethrower with Firium Z");
    assert!(!s1.contains(&MoveChoice::MoveZ(PokemonMoveIndex::M1)), "not Surf");
    assert!(!s2.iter().any(|c| matches!(c, MoveChoice::MoveZ(_))), "side two holds no crystal");
}

#[test]
#[cfg(feature = "terastallization")]
fn test_a_z_crystal_holder_may_terastallize_unless_its_tera_type_is_typeless() {
    let mut state = fire_state();
    state.side_one.get_active().tera_type = PokemonType::FIRE;
    let (s1, _) = state.get_all_options();
    assert!(s1.contains(&MoveChoice::MoveTera(PokemonMoveIndex::M0)), "Tera and Z: both offered");
    assert!(s1.contains(&MoveChoice::MoveZ(PokemonMoveIndex::M0)));
    state.side_one.get_active().tera_type = PokemonType::TYPELESS;
    let (s1, _) = state.get_all_options();
    assert!(!s1.iter().any(|c| matches!(c, MoveChoice::MoveTera(_))), "Typeless: the battle says no Tera");
}

#[test]
fn test_z_move_is_not_offered_once_the_side_used_it() {
    let mut state = fire_state();
    state.side_one.z_move_used = true;
    let (s1, _) = state.get_all_options();
    assert!(!s1.iter().any(|c| matches!(c, MoveChoice::MoveZ(_))));
}

#[test]
fn test_z_move_hits_harder_and_spends_the_sides_z_move() {
    let mut state = fire_state();
    let plain = generate(&mut state, MoveChoice::Move(PokemonMoveIndex::M0), MoveChoice::None);
    let z = generate(&mut state, MoveChoice::MoveZ(PokemonMoveIndex::M0), MoveChoice::None);
    let (plain_dmg, z_dmg) = (damage_to_side_two(&plain), damage_to_side_two(&z));
    // Flamethrower 90 -> Inferno Overdrive 175
    assert!(z_dmg > plain_dmg * 1.7 && z_dmg < plain_dmg * 2.2, "plain {} z {}", plain_dmg, z_dmg);
    for si in &z {
        assert!(si.instruction_list.iter().any(|i| matches!(i, Instruction::ToggleZMoveUsed(t) if t.side_ref == SideReference::SideOne)));
    }
    assert!(!z.iter().any(|si| si.instruction_list.iter().any(|i| matches!(i, Instruction::ChangeStatus(_)))), "no burn from a Z-Move");
}

#[test]
fn test_z_move_hits_through_protect_for_a_quarter() {
    let mut state = fire_state();
    state.side_two.get_active().replace_move(PokemonMoveIndex::M0, Choices::PROTECT);
    let open = generate(&mut state, MoveChoice::MoveZ(PokemonMoveIndex::M0), MoveChoice::None);
    let protected = generate(&mut state, MoveChoice::MoveZ(PokemonMoveIndex::M0), MoveChoice::Move(PokemonMoveIndex::M0));
    let (open_dmg, protected_dmg) = (damage_to_side_two(&open), damage_to_side_two(&protected));
    assert!(protected_dmg > 0.0, "it gets through");
    assert!(protected_dmg < open_dmg * 0.35, "open {} protected {}", open_dmg, protected_dmg);
    let plain = generate(&mut state, MoveChoice::Move(PokemonMoveIndex::M0), MoveChoice::Move(PokemonMoveIndex::M0));
    assert_eq!(damage_to_side_two(&plain), 0.0, "a plain Flamethrower is stopped");
}

#[test]
fn test_status_z_move_clears_negative_boosts_before_its_effect() {
    let mut state = State::default();
    state.side_one.get_active().replace_move(PokemonMoveIndex::M0, Choices::SWORDSDANCE);
    state.side_one.get_active().z_crystal = PokemonType::NORMAL;
    state.side_one.attack_boost = -2;
    let z = generate(&mut state, MoveChoice::MoveZ(PokemonMoveIndex::M0), MoveChoice::None);
    let mut s = state.clone();
    s.apply_instructions(&z[0].instruction_list);
    assert_eq!(s.side_one.attack_boost, 2, "-2 cleared to 0, then +2");
    assert!(s.side_one.z_move_used);
}

#[test]
fn test_status_z_move_boosts() {
    let mut state = State::default();
    state.side_one.get_active().replace_move(PokemonMoveIndex::M0, Choices::THUNDERWAVE);
    state.side_one.get_active().z_crystal = PokemonType::ELECTRIC;
    let z = generate(&mut state, MoveChoice::MoveZ(PokemonMoveIndex::M0), MoveChoice::None);
    let mut s = state.clone();
    s.apply_instructions(&z[0].instruction_list);
    assert_eq!(s.side_one.special_defense_boost, 1, "Z-Thunder Wave: +1 Sp. Def");
    assert!(!s.side_one.volatile_statuses.contains(&PokemonVolatileStatus::PROTECT));
}

#[test]
fn test_z_crystal_and_z_move_used_survive_the_state_string() {
    let mut state = fire_state();
    state.side_two.z_move_used = true;
    let again = State::deserialize(&state.serialize());
    assert_eq!(again.side_one.pokemon[again.side_one.active_index].z_crystal, PokemonType::FIRE);
    assert!(again.side_two.z_move_used);
    assert!(!again.side_one.z_move_used);
    assert_eq!(
        MoveChoice::from_string("flamethrower-z", &again.side_one),
        Some(MoveChoice::MoveZ(PokemonMoveIndex::M0))
    );
    assert_eq!(MoveChoice::MoveZ(PokemonMoveIndex::M0).to_string(&again.side_one), "flamethrower-z");
}

#[test]
fn test_a_state_string_without_the_z_field_still_reads() {
    let state = fire_state();
    let text = state.serialize();
    // drop each side's trailing z_move_used field (strings written before the fork)
    let old = text.replace("=false/", "/").replace("=true/", "/");
    let again = State::deserialize(&old);
    assert!(!again.side_one.z_move_used && !again.side_two.z_move_used);
}

#[test]
#[cfg(feature = "terastallization")]
fn test_tera_and_z_in_one_turn() {
    let mut state = fire_state();
    state.side_one.get_active().tera_type = PokemonType::FIRE;
    let (s1, _) = state.get_all_options();
    assert!(s1.contains(&MoveChoice::MoveTeraZ(PokemonMoveIndex::M0)), "both in one move");
    assert!(!s1.contains(&MoveChoice::MoveTeraZ(PokemonMoveIndex::M1)), "not for Surf");
    let z = generate(&mut state, MoveChoice::MoveZ(PokemonMoveIndex::M0), MoveChoice::None);
    let both = generate(&mut state, MoveChoice::MoveTeraZ(PokemonMoveIndex::M0), MoveChoice::None);
    // Tera Fire on a Normal type: the Z-Move gets the same-type bonus
    let (z_dmg, both_dmg) = (damage_to_side_two(&z), damage_to_side_two(&both));
    assert!(both_dmg > z_dmg * 1.4, "z {} tera+z {}", z_dmg, both_dmg);
    for si in &both {
        assert!(si.instruction_list.iter().any(|i| matches!(i, Instruction::ToggleTerastallized(_))));
        assert!(si.instruction_list.iter().any(|i| matches!(i, Instruction::ToggleZMoveUsed(_))));
    }
    assert_eq!(MoveChoice::from_string("flamethrower-teraz", &state.side_one), Some(MoveChoice::MoveTeraZ(PokemonMoveIndex::M0)));
    state.side_one.get_active().tera_type = PokemonType::TYPELESS;
    let (s1, _) = state.get_all_options();
    assert!(!s1.iter().any(|c| matches!(c, MoveChoice::MoveTeraZ(_))), "no Tera allowed: no Tera + Z");
}
