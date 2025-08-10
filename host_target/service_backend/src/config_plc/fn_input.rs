use rsiot::components::cmp_plc::plc::types::Resettable;

use super::{logic::fb_main, messages::*};

#[allow(clippy::collapsible_match)]
#[allow(clippy::single_match)]
pub fn fn_input(input: &mut fb_main::I, msg: &Msg) {
    match msg {
        Msg::MSlint(msg) => match msg {
            MSlint::Start => input.start = Resettable::new(true),
            MSlint::Stop => input.stop = Resettable::new(true),
            MSlint::NextStep => input.next_step = Resettable::new(true),
            _ => (),
        },
        Msg::MMath(msg) => match msg {
            MMath::AfterMovingAverage(v) => input.full_weight = *v,
            _ => (),
        },
        Msg::MFilesystem(msg) => match msg {
            MFilesystem::SavedValues {
                recipe_comp0_mass,
                recipe_comp0_tol,
                recipe_comp1_mass,
                recipe_comp1_tol,
                recipe_comp2_mass,
                recipe_comp2_tol,
                ..
            } => {
                input.recipe_comp0_mass = *recipe_comp0_mass;
                input.recipe_comp0_tol = *recipe_comp0_tol;
                input.recipe_comp1_mass = *recipe_comp1_mass;
                input.recipe_comp1_tol = *recipe_comp1_tol;
                input.recipe_comp2_mass = *recipe_comp2_mass;
                input.recipe_comp2_tol = *recipe_comp2_tol;
            }
        },
        _ => (),
    }
}
