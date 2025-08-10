use std::time::Duration;

use rsiot::{components::cmp_slint::*, executor::Component};
use slint::{ComponentHandle, SharedString, Weak, platform::WindowEvent};

use crate::{Input, MainWindow, Output, messages::*};

#[allow(clippy::single_match)]
#[allow(clippy::collapsible_match)]
pub fn cmp(slint_window: Weak<MainWindow>) -> Component<Config<Msg, MainWindow>, Msg> {
    let config = Config {
        slint_window,
        fn_input: |msg, w| {
            let input = w.global::<Input>();

            match msg {
                Msg::MDerive(msg) => match msg {
                    MDerive::WeightValues {
                        ch0_calibrated,
                        ch1_calibrated,
                        ch2_calibrated,
                        ch3_calibrated,
                        full_weight,
                        tare,
                        weight_without_tare,
                    } => {
                        input.set_ch0_weight(ch0_calibrated as f32);
                        input.set_ch1_weight(ch1_calibrated as f32);
                        input.set_ch2_weight(ch2_calibrated as f32);
                        input.set_ch3_weight(ch3_calibrated as f32);

                        input.set_weight_with_tare(full_weight as f32);
                        input.set_tare(tare as f32);
                        input.set_weight_without_tare(weight_without_tare as f32);
                    }
                    _ => (),
                },

                Msg::MFilesystem(msg) => match msg {
                    MFilesystem::SavedValues {
                        ch0_coef_saved,
                        ch1_coef_saved,
                        ch2_coef_saved,
                        ch3_coef_saved,
                        weight_for_calc_coef_saved,
                        recipe_comp0_mass,
                        recipe_comp0_tol,
                        recipe_comp1_mass,
                        recipe_comp1_tol,
                        recipe_comp2_mass,
                        recipe_comp2_tol,
                        ..
                    } => {
                        input.set_ch0_coef(ch0_coef_saved as f32);
                        input.set_ch1_coef(ch1_coef_saved as f32);
                        input.set_ch2_coef(ch2_coef_saved as f32);
                        input.set_ch3_coef(ch3_coef_saved as f32);
                        input.set_weight_for_calc_coef(weight_for_calc_coef_saved as f32);
                        input.set_recipe_comp0_mass(recipe_comp0_mass as f32);
                        input.set_recipe_comp0_tol(recipe_comp0_tol as f32);
                        input.set_recipe_comp1_mass(recipe_comp1_mass as f32);
                        input.set_recipe_comp1_tol(recipe_comp1_tol as f32);
                        input.set_recipe_comp2_mass(recipe_comp2_mass as f32);
                        input.set_recipe_comp2_tol(recipe_comp2_tol as f32);
                    }
                },

                Msg::MSpiMaster(msg) => match msg {
                    MSpiMaster::AdcCh0(value) => {
                        input.set_ch0_adc(value.v() as f32);
                    }
                    MSpiMaster::AdcCh1(value) => {
                        input.set_ch1_adc(value.v() as f32);
                    }
                    MSpiMaster::AdcCh2(value) => {
                        input.set_ch2_adc(value.v() as f32);
                    }
                    MSpiMaster::AdcCh3(value) => {
                        input.set_ch3_adc(value.v() as f32);
                    }
                    _ => (),
                },

                Msg::MMath(msg) => match msg {
                    MMath::AfterWindow(v) => {
                        input.set_weight_after_window(SharedString::from(format!("{v:.1}")));
                    }
                    MMath::AfterMovingAverage(v) => {
                        input
                            .set_weight_after_moving_average(SharedString::from(format!("{v:.1}")));
                        // input.set_weight_without_tare(v as f32);
                    }
                },

                Msg::MPlc(msg) => match msg {
                    MPlc::Run(v) => input.set_auto_run(v),
                    MPlc::CurrentStep(v) => input.set_current_step(v as i32),
                    MPlc::AllSteps(v) => input.set_amount_step(v as i32),
                    MPlc::WeightInTolerance(v) => input.set_weight_in_tolerance(v),
                    MPlc::WeightDeviation(v) => input.set_weight_deviation(v as f32),
                },

                Msg::MUartMaster(msg) => match msg {
                    MUartMaster::KeyboardButtonPressed(button) => {
                        let Some(button) = button else { return };
                        let key: Option<SharedString> = match button {
                            (0, 0) => Some("1".into()),
                            (0, 1) => Some("2".into()),
                            (0, 2) => Some("3".into()),
                            (1, 0) => Some("4".into()),
                            (1, 1) => Some("5".into()),
                            (1, 2) => Some("6".into()),
                            (2, 0) => Some("7".into()),
                            (2, 1) => Some("8".into()),
                            (2, 2) => Some("9".into()),
                            (3, 0) => Some(slint::platform::Key::Backspace.into()),
                            (3, 1) => Some("0".into()),
                            (3, 2) => Some(slint::platform::Key::Return.into()),
                            _ => None,
                        };
                        let Some(key) = key else { return };
                        let event = WindowEvent::KeyPressed { text: key.clone() };
                        w.window().dispatch_event(event);
                        let event = WindowEvent::KeyReleased { text: key };
                        w.window().dispatch_event(event);
                    }

                    _ => (),
                },

                _ => (),
            }
        },
        fn_output: |w, tx| {
            let output_data = w.global::<Output>();

            let tx_clone = tx.clone();
            output_data.on_zeroing(move || {
                let msg = Msg::MSlint(MSlint::Zeroing);
                tx_clone.blocking_send(msg).unwrap();
            });

            let tx_clone = tx.clone();
            output_data.on_weight_for_calibration(move |weight| {
                let weight: f64 = weight.parse().unwrap();
                let msg = Msg::MSlint(MSlint::WeightForCalcCoef { weight });
                tx_clone.blocking_send(msg).unwrap();
            });

            let tx_clone = tx.clone();
            output_data.on_ch0_calibrate(move || {
                let msg = Msg::MSlint(MSlint::Ch0Calibrate);
                tx_clone.blocking_send(msg).unwrap();
            });

            let tx_clone = tx.clone();
            output_data.on_ch1_calibrate(move || {
                let msg = Msg::MSlint(MSlint::Ch1Calibrate);
                tx_clone.blocking_send(msg).unwrap();
            });

            let tx_clone = tx.clone();
            output_data.on_ch2_calibrate(move || {
                let msg = Msg::MSlint(MSlint::Ch2Calibrate);
                tx_clone.blocking_send(msg).unwrap();
            });

            let tx_clone = tx.clone();
            output_data.on_ch3_calibrate(move || {
                let msg = Msg::MSlint(MSlint::Ch3Calibrate);
                tx_clone.blocking_send(msg).unwrap();
            });

            let tx_clone = tx.clone();
            output_data.on_set_tare(move || {
                let msg = Msg::MSlint(MSlint::SetTare);
                tx_clone.blocking_send(msg).unwrap();
            });

            let tx_clone = tx.clone();
            output_data.on_reset_tare(move || {
                let msg = Msg::MSlint(MSlint::ResetTare);
                tx_clone.blocking_send(msg).unwrap();
            });

            let tx_clone = tx.clone();
            output_data.on_start(move || {
                let msg = Msg::MSlint(MSlint::Start);
                tx_clone.blocking_send(msg).unwrap();
            });

            let tx_clone = tx.clone();
            output_data.on_stop(move || {
                let msg = Msg::MSlint(MSlint::Stop);
                tx_clone.blocking_send(msg).unwrap();
            });

            let tx_clone = tx.clone();
            output_data.on_next_step(move || {
                let msg = Msg::MSlint(MSlint::NextStep);
                tx_clone.blocking_send(msg).unwrap();
            });

            let tx_clone = tx.clone();
            output_data.on_recipe_comp0_mass(move |value| {
                let msg = Msg::MSlint(MSlint::RecipeComp0Mass(value as f64));
                tx_clone.blocking_send(msg).unwrap();
            });

            let tx_clone = tx.clone();
            output_data.on_recipe_comp0_tol(move |value| {
                let msg = Msg::MSlint(MSlint::RecipeComp0Tol(value as f64));
                tx_clone.blocking_send(msg).unwrap();
            });

            let tx_clone = tx.clone();
            output_data.on_recipe_comp1_mass(move |value| {
                let msg = Msg::MSlint(MSlint::RecipeComp1Mass(value as f64));
                tx_clone.blocking_send(msg).unwrap();
            });

            let tx_clone = tx.clone();
            output_data.on_recipe_comp1_tol(move |value| {
                let msg = Msg::MSlint(MSlint::RecipeComp1Tol(value as f64));
                tx_clone.blocking_send(msg).unwrap();
            });

            let tx_clone = tx.clone();
            output_data.on_recipe_comp2_mass(move |value| {
                let msg = Msg::MSlint(MSlint::RecipeComp2Mass(value as f64));
                tx_clone.blocking_send(msg).unwrap();
            });

            let tx_clone = tx.clone();
            output_data.on_recipe_comp2_tol(move |value| {
                let msg = Msg::MSlint(MSlint::RecipeComp2Tol(value as f64));
                tx_clone.blocking_send(msg).unwrap();
            });
        },
        output_period: Duration::from_millis(100),
    };

    Cmp::new(config)
}
