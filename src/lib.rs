//! ONEIRIC's deterministic artificial-life research engine.
//! The simulation is a computational model; its programmed offline replay is not evidence of consciousness.

mod aetherium;
pub mod chorus;
pub mod chorus_observatory;
pub mod chorus_ridge;
pub mod chorus_sensitivity;
pub mod cognitive_study;
pub mod collective;
pub mod counterfactual;
mod creature;
pub mod dream;
pub mod experiment;
pub mod gui;
mod gui_worker;
pub mod hippocampus;
pub mod memory;
pub mod model;
pub mod nested;
pub mod noctilucent;
pub mod observatory;
pub mod observe_profile;
pub mod persistence;
pub mod ridge_desk;
mod ridge_ledger;
mod ridge_observatory;
pub mod rng;
pub mod shared_dream;
pub mod sim;
pub mod study;
pub mod world;

pub const MODEL_VERSION: &str = "oneiric-model-ouroboros-1";
pub const RNG_VERSION: &str = "oneiric-splitmix64-v1";
