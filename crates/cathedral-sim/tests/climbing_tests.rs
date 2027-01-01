//! The tests whose people walk in the streets, once more in the city that climbs: the one
//! that the game opens in. Their own files run them on level ground. `streets/mod.rs` chooses,
//! so a new test in one of these files is in both cities by itself. The tests within the crate
//! do the same, see `NavData::for_tests`.

// Each of them has the prompts and the streets for itself.
#![allow(clippy::duplicate_mod)]

#[path = "agreements_tests.rs"]
mod agreements;
#[path = "city_map_tests.rs"]
mod city_map;
#[path = "dogs_tests.rs"]
mod dogs;
#[path = "engine_tests.rs"]
mod engine;
#[path = "marks_tests.rs"]
mod marks;
#[path = "orders_tests.rs"]
mod orders;
#[path = "rooms_tests.rs"]
mod rooms;
#[path = "tenancy_tests.rs"]
mod tenancy;
#[path = "things_tests.rs"]
mod things;
