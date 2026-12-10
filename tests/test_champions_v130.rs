#![cfg(not(any(feature = "gen1", feature = "gen2", feature = "gen3")))]
// (PokeSim fork) Pokemon Champions v1.3.0 (Showdown 2026-12-02, "Implement Champions v1.3.0 data") as the engine plays it:
// the balance patch's moves (Champions builds), Toxic Boost (physical only; doubled in Champions), and the two abilities
// Champions made available, Aura Guard and Special Order (any build: only a Pokemon that has one is touched).

use poke_engine::choices::{Choices, MOVES};
use poke_engine::engine::abilities::Abilities;
use poke_engine::engine::generate_instructions::generate_instructions_from_move_pair;
use poke_engine::engine::state::MoveChoice;
use poke_engine::instruction::{Instruction, StateInstructions};
use poke_engine::state::{PokemonBoostableStat, PokemonIndex, PokemonMoveIndex, PokemonStatus, SideReference, State};

fn generate(state: &mut State, one: MoveChoice, two: MoveChoice) -> Vec<StateInstructions> {
    generate_instructions_from_move_pair(state, &one, &two, false)
}

// The damage side two took in the likeliest branch (a hit, no critical hit).
fn damage_to_side_two(instructions: &[StateInstructions]) -> i16 {
    let likeliest = instructions
        .iter()
        .max_by(|a, b| a.percentage.partial_cmp(&b.percentage).unwrap())
        .unwrap();
    likeliest
        .instruction_list
        .iter()
        .map(|i| match i {
            Instruction::Damage(d) if d.side_ref == SideReference::SideTwo => d.damage_amount,
            _ => 0,
        })
        .sum()
}

// Side one's move M0 against a side two that does nothing; side two has plenty of HP so nothing faints.
fn hit(attacker_status: PokemonStatus, defender_ability: Abilities, attack: Choices) -> i16 {
    let mut state = State::default();
    state.side_one.get_active().replace_move(PokemonMoveIndex::M0, attack);
    state.side_one.get_active().status = attacker_status;
    state.side_two.get_active().ability = defender_ability;
    state.side_two.get_active().hp = 1000;
    state.side_two.get_active().maxhp = 1000;
    let instructions = generate(&mut state, MoveChoice::Move(PokemonMoveIndex::M0), MoveChoice::None);
    damage_to_side_two(&instructions)
}

#[test]
#[cfg(feature = "champions")]
fn test_the_balance_patchs_accuracy_and_flinch() {
    for m in [Choices::FROSTBREATH, Choices::METALSOUND, Choices::SCREECH, Choices::STEELWING] {
        assert_eq!(MOVES.get(&m).unwrap().accuracy, 100.0, "{:?}", m);
    }
    let rock_slide = MOVES.get(&Choices::ROCKSLIDE).unwrap();
    assert_eq!(rock_slide.accuracy, 95.0);
    let flinch = rock_slide.secondaries.as_ref().unwrap();
    assert_eq!(flinch.len(), 1);
    assert_eq!(flinch[0].chance, 20.0);
}

#[test]
#[cfg(not(feature = "champions"))]
fn test_other_builds_keep_the_games_numbers() {
    assert_eq!(MOVES.get(&Choices::FROSTBREATH).unwrap().accuracy, 90.0);
    assert_eq!(MOVES.get(&Choices::ROCKSLIDE).unwrap().accuracy, 90.0);
}

#[test]
fn test_toxic_boost_powers_physical_moves_only() {
    let plain = hit(PokemonStatus::NONE, Abilities::NONE, Choices::TACKLE);
    let boosted = {
        let mut state = State::default();
        state.side_one.get_active().ability = Abilities::TOXICBOOST;
        state.side_one.get_active().status = PokemonStatus::POISON;
        state.side_one.get_active().replace_move(PokemonMoveIndex::M0, Choices::TACKLE);
        state.side_two.get_active().hp = 1000;
        state.side_two.get_active().maxhp = 1000;
        damage_to_side_two(&generate(&mut state, MoveChoice::Move(PokemonMoveIndex::M0), MoveChoice::None))
    };
    let ratio = boosted as f32 / plain as f32;
    let expected = if cfg!(feature = "champions") { 2.0 } else { 1.5 };
    assert!((ratio - expected).abs() < 0.15, "plain {} boosted {} ratio {}", plain, boosted, ratio);

    let special = |status: PokemonStatus| {
        let mut state = State::default();
        state.side_one.get_active().ability = Abilities::TOXICBOOST;
        state.side_one.get_active().status = status;
        state.side_one.get_active().replace_move(PokemonMoveIndex::M0, Choices::WATERGUN);
        state.side_two.get_active().hp = 1000;
        state.side_two.get_active().maxhp = 1000;
        damage_to_side_two(&generate(&mut state, MoveChoice::Move(PokemonMoveIndex::M0), MoveChoice::None))
    };
    assert_eq!(special(PokemonStatus::POISON), special(PokemonStatus::NONE), "a special move isn't boosted");
}

#[test]
fn test_aura_guard_halves_contact_damage() {
    let plain = hit(PokemonStatus::NONE, Abilities::NONE, Choices::TACKLE);
    let guarded = hit(PokemonStatus::NONE, Abilities::AURAGUARD, Choices::TACKLE);
    let ratio = guarded as f32 / plain as f32;
    assert!((ratio - 0.5).abs() < 0.1, "plain {} guarded {}", plain, guarded);
    assert_eq!(
        hit(PokemonStatus::NONE, Abilities::AURAGUARD, Choices::WATERGUN),
        hit(PokemonStatus::NONE, Abilities::NONE, Choices::WATERGUN),
        "no contact, no change"
    );
}

#[test]
fn test_special_order_raises_special_attack_on_entry() {
    let mut state = State::default();
    state.side_one.pokemon[PokemonIndex::P1].ability = Abilities::SPECIALORDER;
    let instructions = generate(&mut state, MoveChoice::Switch(PokemonIndex::P1), MoveChoice::None);
    let boosted = instructions[0].instruction_list.iter().any(|i| {
        matches!(i, Instruction::Boost(b) if b.side_ref == SideReference::SideOne
            && b.stat == PokemonBoostableStat::SpecialAttack && b.amount == 1)
    });
    assert!(boosted, "{:?}", instructions[0].instruction_list);
}
