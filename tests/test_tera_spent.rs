#![cfg(feature = "terastallization")]
// (PokeSim fork) A side's Tera is spent once nobody left standing could use it, as if it had been used. PokeSim's Gym
// Leaders may Terastallize their ace only (the sim gives the rest a Typeless Tera type), and the evaluation counted an
// ace that fainted with its Tera unused as still holding it, worth USED_TERA's 75: going down holding it scored better
// than Terastallizing to survive at low HP (0 > 30 alive + 20 HP - 75).

use poke_engine::choices::Choices;
use poke_engine::engine::evaluate::evaluate;
use poke_engine::engine::state::MoveChoice;
use poke_engine::search::{expectiminimax_search, pick_safest};
use poke_engine::state::{PokemonMoveIndex, PokemonType, State};
use std::sync::{Arc, Mutex};

// A Gym Leader's side as PokeSim's sim builds it: only the ace (the active one) has a Tera type.
fn leader_state() -> State {
    let mut state = State::default();
    for p in state.side_one.pokemon.pkmn.iter_mut() {
        p.tera_type = PokemonType::TYPELESS;
    }
    state.side_one.get_active().tera_type = PokemonType::GHOST;
    state
}

fn pick(state: &mut State, s1: Vec<MoveChoice>, s2: Vec<MoveChoice>) -> MoveChoice {
    let scores = expectiminimax_search(state, 1, s1.clone(), s2.clone(), false, &Arc::new(Mutex::new(true)));
    let (best, _) = pick_safest(&scores, s1.len(), s2.len());
    s1[best].clone()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn test_using_it_costs_the_original_75_while_the_ace_stands() {
    let healthy = leader_state();
    let mut used = leader_state();
    used.side_one.get_active().terastallized = true;
    let cost = evaluate(&healthy) - evaluate(&used);
    assert!(near(cost, 75.0), "cost {}", cost);
}

#[test]
fn test_an_ace_down_with_its_tera_unused_has_spent_it() {
    let mut down = leader_state();
    down.side_one.get_active().hp = 0;
    let mut down_used = leader_state();
    down_used.side_one.get_active().hp = 0;
    down_used.side_one.get_active().terastallized = true;
    assert!(near(evaluate(&down), evaluate(&down_used)), "spent either way: {} vs {}", evaluate(&down), evaluate(&down_used));
}

// A random battle's side: every Pokemon has a Tera type, so another one standing still holds it.
#[test]
fn test_a_teammate_that_can_still_terastallize_keeps_it() {
    let mut down = State::default();
    down.side_one.get_active().hp = 0;
    let mut down_used = State::default();
    down_used.side_one.get_active().hp = 0;
    down_used.side_one.get_active().terastallized = true;
    let held = evaluate(&down) - evaluate(&down_used);
    assert!(near(held, 75.0), "still in hand: {}", held);
}

// The ace at a fifth of its HP, a Close Combat coming that knocks it out (teammates left: the faint isn't the end);
// Tera Ghost makes it immune. It Terastallizes and survives instead of going down holding it.
#[test]
fn test_an_ace_about_to_faint_terastallizes_to_survive() {
    let mut state = leader_state();
    state.side_one.get_active().hp = 20;
    state.side_one.get_active().replace_move(PokemonMoveIndex::M0, Choices::SPLASH);
    state.side_two.get_active().replace_move(PokemonMoveIndex::M0, Choices::CLOSECOMBAT);
    let s1 = vec![MoveChoice::Move(PokemonMoveIndex::M0), MoveChoice::MoveTera(PokemonMoveIndex::M0)];
    let s2 = vec![MoveChoice::Move(PokemonMoveIndex::M0)];
    assert_eq!(pick(&mut state, s1, s2), MoveChoice::MoveTera(PokemonMoveIndex::M0));
}

// Nothing at stake: a healthy ace keeps its Tera (the 75 still stands while it can be used later).
#[test]
fn test_a_healthy_ace_keeps_its_tera() {
    let mut state = leader_state();
    state.side_one.get_active().replace_move(PokemonMoveIndex::M0, Choices::SPLASH);
    state.side_two.get_active().replace_move(PokemonMoveIndex::M0, Choices::SPLASH);
    let s1 = vec![MoveChoice::Move(PokemonMoveIndex::M0), MoveChoice::MoveTera(PokemonMoveIndex::M0)];
    let s2 = vec![MoveChoice::Move(PokemonMoveIndex::M0)];
    assert_eq!(pick(&mut state, s1, s2), MoveChoice::Move(PokemonMoveIndex::M0));
}
