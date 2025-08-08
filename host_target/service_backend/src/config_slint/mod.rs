use std::time::Duration;

use rsiot::{components::cmp_slint::*, executor::Component};
use slint::{ComponentHandle, SharedString, Weak, platform::WindowEvent};
use tracing::info;

use crate::{MainWindow, SlintInput, SlintOutput, messages::*};

#[allow(clippy::single_match)]
#[allow(clippy::collapsible_match)]
pub fn cmp(slint_window: Weak<MainWindow>) -> Component<Config<Msg, MainWindow>, Msg> {
    let config = Config {
        slint_window,
        fn_input: |msg, w| {
            let input_data = w.global::<SlintInput>();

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
                        torque,
                    } => {
                        input_data.set_ch0_weight(ch0_calibrated as f32);
                        input_data.set_ch1_weight(ch1_calibrated as f32);
                        input_data.set_ch2_weight(ch2_calibrated as f32);
                        input_data.set_ch3_weight(ch3_calibrated as f32);

                        input_data.set_weight_with_tare(full_weight as f32);
                        input_data.set_tare(tare as f32);
                        input_data.set_weight_without_tare(weight_without_tare as f32);
                        input_data.set_torque(torque as f32);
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
                        length_torque_saved,
                        ..
                    } => {
                        input_data.set_ch0_coef(ch0_coef_saved as f32);
                        input_data.set_ch1_coef(ch1_coef_saved as f32);
                        input_data.set_ch2_coef(ch2_coef_saved as f32);
                        input_data.set_ch3_coef(ch3_coef_saved as f32);
                        input_data.set_weight_for_calc_coef(weight_for_calc_coef_saved as f32);
                        input_data.set_length_torque(length_torque_saved as f32);
                    }
                },

                Msg::MSpiMaster(msg) => match msg {
                    MSpiMaster::AdcCh0(value) => {
                        input_data.set_ch0_adc(value.v() as f32);
                    }
                    MSpiMaster::AdcCh1(value) => {
                        input_data.set_ch1_adc(value.v() as f32);
                    }
                    MSpiMaster::AdcCh2(value) => {
                        input_data.set_ch2_adc(value.v() as f32);
                    }
                    MSpiMaster::AdcCh3(value) => {
                        input_data.set_ch3_adc(value.v() as f32);
                    }
                    _ => (),
                },

                Msg::MMath(msg) => match msg {
                    MMath::AfterWindow(v) => {
                        input_data.set_weight_after_window(SharedString::from(format!("{v:.1}")));
                    }
                    MMath::AfterMovingAverage(v) => {
                        input_data
                            .set_weight_after_moving_average(SharedString::from(format!("{v:.1}")));
                    }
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
            let output_data = w.global::<SlintOutput>();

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
            output_data.on_set_length_torque(move |value| {
                let msg = Msg::MSlint(MSlint::SetLengthTorque(value as f64));
                tx_clone.blocking_send(msg).unwrap();
            });
        },
        output_period: Duration::from_millis(100),
    };

    Cmp::new(config)
}
