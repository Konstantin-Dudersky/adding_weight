use rsiot::components::cmp_plc::plc::types::Resettable;
use serde::{Deserialize, Serialize};

/// Входная структура
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct I {
    pub start: Resettable<bool>,
    pub stop: Resettable<bool>,
    pub next_step: Resettable<bool>,
    pub full_weight: f64,
    pub recipe_comp0_mass: f64,
    pub recipe_comp0_tol: f64,
    pub recipe_comp1_mass: f64,
    pub recipe_comp1_tol: f64,
    pub recipe_comp2_mass: f64,
    pub recipe_comp2_tol: f64,
}
