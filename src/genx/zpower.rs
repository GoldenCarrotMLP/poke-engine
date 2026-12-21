// Z-Moves (Gen 7), added in this fork for PokeSim: a held type Z-Crystal turns a move of its type into a Z-Move once a
// battle per side. Attacks get their Z power (zmoves.rs, from Showdown's data) and none of their side effects, always hit
// and hit through protection for a quarter; status moves keep their effect and add their Z-Power (boosts, a full heal,
// negative boosts cleared) first. Exclusive Z-Crystals (Pikanium Z...) aren't covered.
use super::zmoves::{z_base_power, z_status};
use crate::choices::{Choice, Choices, MoveCategory};
use crate::state::PokemonType;

// Whether `choice` becomes a Z-Move for a holder of a `crystal` type Z-Crystal (TYPELESS: none).
pub fn can_z_move(crystal: PokemonType, choice: &Choice) -> bool {
    match crystal {
        t if t != PokemonType::TYPELESS && t == choice.move_type => {
            if choice.category == MoveCategory::Status {
                z_status(choice.move_id).is_some()
            } else {
                z_base_power(choice.move_id).is_some()
            }
        }
        _ => false,
    }
}

// The move a choice was picked as (a Z-Move attack's own move, not the TACKLE it plays as): what the side's Pokemon
// knows, so a move saved for after a switch (the foe's U-turn) is found among its moves again.
pub fn side_move(choice: &Choice) -> Choices {
    if choice.z_move && choice.z_from != Choices::NONE { choice.z_from } else { choice.move_id }
}

// Turns an attack into its Z-Move: the Z power, no side effects, never misses, no priority, no contact.
pub fn to_z_attack(choice: &mut Choice) {
    if let Some(bp) = z_base_power(choice.move_id) {
        choice.base_power = bp;
    }
    choice.z_from = choice.move_id; // (the move it came from: the side's own, SideMove)
    choice.move_id = Choices::TACKLE; // (a plain move: no move-specific hooks run for the Z-Move)
    choice.accuracy = 100.0;
    choice.priority = 0;
    choice.flags.contact = false;
    choice.flags.drag = false;
    choice.flags.pivot = false;
    // (a Z-Move never charges or recharges, and has none of its move's kinds that abilities or items read: Showdown's
    // Z-Moves carry no such flags. Z-Fly kept Fly's charge and the engine stopped: "Invalid choice for charge: TACKLE")
    choice.flags.charge = false;
    choice.flags.recharge = false;
    choice.flags.bite = false;
    choice.flags.bullet = false;
    choice.flags.pulse = false;
    choice.flags.punch = false;
    choice.flags.slicing = false;
    choice.flags.sound = false;
    choice.flags.wind = false;
    choice.flags.powder = false;
    choice.flags.heal = false;
    choice.flags.reflectable = false;
    choice.drain = None;
    choice.recoil = None;
    choice.crash = None;
    choice.heal = None;
    choice.boost = None;
    choice.status = None;
    choice.volatile_status = None;
    choice.side_condition = None;
    choice.secondaries = None;
    choice.z_move = true;
}
