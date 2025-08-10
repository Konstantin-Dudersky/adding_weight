use super::{super::fb_auto, I, Q, S};

pub fn logic(input: &mut I, stat: &mut S) -> Q {
    let mut msgs = vec![];

    stat.fb_auto.call(&mut fb_auto::I {
        start: input.start.get(),
        stop: input.stop.get(),
        next_step: input.next_step.get(),
        full_weight: input.full_weight,
        recipe_comp0_mass: input.recipe_comp0_mass,
        recipe_comp0_tol: input.recipe_comp0_tol,
        recipe_comp1_mass: input.recipe_comp1_mass,
        recipe_comp1_tol: input.recipe_comp1_tol,
        recipe_comp2_mass: input.recipe_comp2_mass,
        recipe_comp2_tol: input.recipe_comp2_tol,
    });
    msgs.extend(stat.fb_auto.q.msgs.clone());

    Q { msgs }
}
