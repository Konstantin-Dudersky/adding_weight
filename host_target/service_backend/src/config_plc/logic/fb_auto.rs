use rsiot::components::cmp_plc::plc::{
    FbSystemData, FunctionBlockBase, IFunctionBlock, library::state_machine,
};
use serde::{Deserialize, Serialize};

use crate::messages::*;

/// Входная структура
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct I {
    pub start: bool,
    pub stop: bool,
    pub next_step: bool,
    pub full_weight: f64,
    pub recipe_comp0_mass: f64,
    pub recipe_comp0_tol: f64,
    pub recipe_comp1_mass: f64,
    pub recipe_comp1_tol: f64,
    pub recipe_comp2_mass: f64,
    pub recipe_comp2_tol: f64,
}

/// Область памяти output
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Q {
    pub running: bool,
    pub weight_deviation: f64,
    pub msgs: Vec<MPlc>,
}

/// Область памяти stat
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct S {
    pub state: state_machine::FB<State>,
    pub weight_start_step: f64,
    pub current_step: usize,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub enum State {
    #[default]
    Stop,
    Start,
    StepStart,
    StepRun,
    StepEnd,
    End,
}

fn logic(input: &mut I, stat: &mut S) -> Q {
    let recipe_mass = [
        input.recipe_comp0_mass,
        input.recipe_comp1_mass,
        input.recipe_comp2_mass,
    ];
    let recipe_tol = [
        input.recipe_comp0_tol,
        input.recipe_comp1_tol,
        input.recipe_comp2_tol,
    ];

    let current_state = stat.state.q.current_state;
    let new_state = match current_state {
        State::Stop => {
            if input.start {
                State::Start
            } else {
                current_state
            }
        }
        State::Start => {
            if input.stop {
                State::End
            } else {
                stat.current_step = 0;
                State::StepStart
            }
        }
        State::StepStart => {
            stat.weight_start_step = input.full_weight;
            State::StepRun
        }
        State::StepRun => {
            if input.stop {
                State::End
            } else if input.next_step {
                State::StepEnd
            } else {
                current_state
            }
        }
        State::StepEnd => {
            stat.current_step += 1;
            if stat.current_step > 2 {
                State::End
            } else {
                State::StepStart
            }
        }
        State::End => State::Stop,
    };

    stat.state.call(&mut state_machine::I { new_state });

    let weight_deviation = match current_state {
        State::StepRun => {
            input.full_weight - (stat.weight_start_step + recipe_mass[stat.current_step])
        }
        _ => 0.0,
    };

    let weight_in_tolerance = match current_state {
        State::StepRun => weight_deviation.abs() <= recipe_tol[stat.current_step],
        _ => false,
    };

    let running = stat.state.q.current_state != State::Stop;
    Q {
        running,
        weight_deviation,
        msgs: vec![
            MPlc::Run(running),
            MPlc::CurrentStep(stat.current_step + 1),
            MPlc::AllSteps(3),
            MPlc::WeightInTolerance(weight_in_tolerance),
            MPlc::WeightDeviation(weight_deviation),
        ],
    }
}

pub type FB = FunctionBlockBase<I, Q, S>;

impl IFunctionBlock<I, Q, S> for FunctionBlockBase<I, Q, S> {
    fn logic(input: &mut I, stat: &mut S, _system_data: &FbSystemData) -> Q {
        logic(input, stat)
    }
}
