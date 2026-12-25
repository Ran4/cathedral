//! What a save from before a bake of the streets needs before it goes on.
//!
//! The bake leaves every place, home and post where it was, and nobody walks through a stone that
//! has come since: each step is tried against the ground ([`World::step_movement`]), and whoever
//! is stopped decides anew. So a save goes on with the walks that it has. What does not fit is
//! where somebody stands in the stone itself, and what the save counts by the rows of the bake.
use super::*;

/// Nobody is moved farther than this. A new solid is a few metres broad.
const ASIDE_M: f64 = 20.0;

impl Round {
    pub(crate) fn stand_on_new_ground(&mut self, world: &mut World, nav: &NavData) {
        residents::find_again(self, world, nav);
        // Whoever waits for the rain to end where nobody can stand now looks for another roof.
        let open = |at: Vec3| nav.on_layer(at).is_some() || nav.segment_walkable_exact(at, at);
        self.weather_shelter_intents
            .retain(|_, claim| open(claim.target));
        // Those who never walk keep the place that somebody wrote down for them, as in `seed`.
        for (id, person) in &self.people {
            let who = &world.characters[id];
            let at = who.position_m();
            let walks = !person.legs.is_empty() || who.is_walking();
            if open(at) || !walks || !world.is_present(id) || world.custody.holds(id) {
                continue;
            }
            let others = world.characters.keys().filter(|other| *other != id);
            let others = others.filter(|other| world.is_present(other));
            let others: Vec<_> = others.map(|o| world.characters[o].position_m()).collect();
            if let Some(aside) = nav.initial_surface_position(at, ASIDE_M, &others) {
                world.characters.get_mut(id).unwrap().state.position_m = aside;
            }
        }
        // A door that has come since hangs as it does in a new city.
        for (id, state) in nav.rooms().initial_states() {
            world.door_states.entry(id).or_insert(state);
        }
        crate::dogs::step_aside(&mut world.dogs, nav);
    }
}
