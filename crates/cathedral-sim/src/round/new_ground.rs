//! What a save from before a bake of the streets needs before it goes on.
//!
//! The bake leaves every place, home and post where it was, and nobody walks through a stone that
//! has come since: each step is tried against the ground ([`World::step_movement`]), and whoever
//! is stopped decides anew. So a save goes on with the walks that it has. What does not fit is
//! where somebody stands in the stone itself, and what the save counts by the rows of the bake.
use super::*;

/// Nobody is put beside a stone farther off than this. A new solid is a few metres broad. Whoever
/// has no way to the streets from there begins at home.
const ASIDE_M: f64 = 20.0;

impl Round {
    pub(crate) fn stand_on_new_ground(&mut self, world: &mut World, nav: &NavData) {
        residents::find_again(self, world, nav);
        // Whoever waits for the rain to end where nobody can stand now looks for another roof.
        let open = |at: Vec3| nav.on_layer(at).is_some() || nav.segment_walkable_exact(at, at);
        self.weather_shelter_intents
            .retain(|_, claim| open(claim.target));
        // From inside a stone there is no way anywhere, so everybody who walks is put beside it.
        let stuck = |id: &&ActorId| {
            let who = &world.characters[*id];
            let walks = match self.people.get(*id) {
                // The anchoress has her cell, and neither a day's round nor a leash.
                Some(person) => {
                    person.leash_m > 0.0
                        || !person.legs.is_empty()
                        || who.is_walking()
                        || self.residents.people.contains_key(*id)
                }
                None => self.is_road_member(id),
            };
            walks && !open(who.position_m()) && world.is_present(id) && !world.custody.holds(id)
        };
        let stuck: Vec<ActorId> = world.characters.keys().filter(stuck).cloned().collect();
        for id in &stuck {
            let others = world.characters.iter().filter(|(other, _)| *other != id);
            let others = others.filter(|(other, _)| world.is_present(other));
            let others: Vec<_> = others.map(|(_, who)| who.position_m()).collect();
            let at = world.characters[id].position_m();
            let beside = nav.initial_surface_position(at, ASIDE_M, &others);
            let beside = beside.filter(|beside| nav.street_connector(*beside).is_some());
            let base = || self.people.get(id).map(|person| person.base);
            if let Some(to) = beside.or_else(|| base().filter(|base| open(*base))) {
                world.characters.get_mut(id).unwrap().state.position_m = to;
            }
        }
        // A door that has come since hangs as it does in a new city.
        for (id, state) in nav.rooms().initial_states() {
            world.door_states.entry(id).or_insert(state);
        }
        crate::dogs::step_aside(&mut world.dogs, nav);
    }
}
