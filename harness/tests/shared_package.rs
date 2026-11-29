//! Proves the shared package `create-math` resolves inside the harness app.
//!
//! `create_math` is a facade: its `Fx` must be the very same type as the
//! engine's, not a copy. The function below only compiles if the two names
//! are one type, so this test fails at build time if the alias ever breaks.

use create_math::{Fx, SIM_MATH_VERSION};

fn as_engine_fx(value: create_engine::Fx) -> Fx {
    value
}

#[test]
fn create_math_resolves_to_the_engine_types_in_the_harness() {
    let via_facade = as_engine_fx(create_engine::Fx::from_i32(32));
    assert_eq!(via_facade, Fx::from_i32(32));
    assert_eq!(SIM_MATH_VERSION, create_engine::SIM_MATH_VERSION);
}
