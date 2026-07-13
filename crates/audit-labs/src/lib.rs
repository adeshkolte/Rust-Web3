#![forbid(unsafe_code)]

//! Pure-Rust security models for the bootcamp.
//!
//! These are deliberately small models, not production chain SDK code. Each
//! numbered test proves a vulnerable behavior and then checks a fixed design.

pub mod arithmetic;
pub mod authorization;
pub mod platform_models;
pub mod resource_and_serialization;
pub mod state_machines;
