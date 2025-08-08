use rsiot::{components::cmp_derive::*, executor::Component};

use crate::messages::*;

#[allow(clippy::collapsible_match)]
pub fn cmp() -> Component<Config<Msg>, Msg> {
    let item = DeriveItem::<Msg, Buffer> {
        store: Buffer {
            weight_for_calc_coef_saved: 100.0,
            ..Default::default()
        },
        fn_input: |msg, buffer| match msg {
            Msg::MFilesystem(msg) => match msg {
                MFilesystem::SavedValues {
                    ch0_zero_saved,
                    ch1_zero_saved,
                    ch2_zero_saved,
                    ch3_zero_saved,
                    ch0_coef_saved,
                    ch1_coef_saved,
                    ch2_coef_saved,
                    ch3_coef_saved,
                    weight_for_calc_coef_saved,
                    length_torque_saved,
                } => {
                    buffer.ch0_zero_saved = *ch0_zero_saved;
                    buffer.ch1_zero_saved = *ch1_zero_saved;
                    buffer.ch2_zero_saved = *ch2_zero_saved;
                    buffer.ch3_zero_saved = *ch3_zero_saved;
                    buffer.ch0_coef_saved = *ch0_coef_saved;
                    buffer.ch1_coef_saved = *ch1_coef_saved;
                    buffer.ch2_coef_saved = *ch2_coef_saved;
                    buffer.ch3_coef_saved = *ch3_coef_saved;
                    buffer.weight_for_calc_coef_saved = *weight_for_calc_coef_saved;
                    buffer.length_torque_saved = *length_torque_saved;
                }
            },

            Msg::MSpiMaster(msg) => match msg {
                MSpiMaster::AdcCh0(value) => buffer.ch0_adc = value.v(),
                MSpiMaster::AdcCh1(value) => buffer.ch1_adc = value.v(),
                MSpiMaster::AdcCh2(value) => buffer.ch2_adc = value.v(),
                MSpiMaster::AdcCh3(value) => buffer.ch3_adc = value.v(),
                MSpiMaster::AdcTemp(value) => buffer.temp_adc = value.C(),
            },

            Msg::MSlint(msg) => match msg {
                MSlint::Zeroing => {
                    buffer.ch0_zero = buffer.ch0_adc;
                    buffer.ch1_zero = buffer.ch1_adc;
                    buffer.ch2_zero = buffer.ch2_adc;
                    buffer.ch3_zero = buffer.ch3_adc;
                    buffer.zeroing_executed = true;
                }
                MSlint::Ch0Calibrate => {
                    buffer.ch0_coef = buffer.weight_for_calc_coef_saved
                        / (buffer.ch0_adc - buffer.ch0_zero_saved);
                    buffer.ch0_coef_changed = true;
                }
                MSlint::Ch1Calibrate => {
                    buffer.ch1_coef = buffer.weight_for_calc_coef_saved
                        / (buffer.ch1_adc - buffer.ch1_zero_saved);
                    buffer.ch1_coef_changed = true;
                }
                MSlint::Ch2Calibrate => {
                    buffer.ch2_coef = buffer.weight_for_calc_coef_saved
                        / (buffer.ch2_adc - buffer.ch2_zero_saved);
                    buffer.ch2_coef_changed = true;
                }
                MSlint::Ch3Calibrate => {
                    buffer.ch3_coef = buffer.weight_for_calc_coef_saved
                        / (buffer.ch3_adc - buffer.ch3_zero_saved);
                    buffer.ch3_coef_changed = true;
                }
                MSlint::SetTare => buffer.tare = buffer.calc_full_weight(),
                MSlint::ResetTare => buffer.tare = 0.0,
                _ => (),
            },

            _ => (),
        },
        fn_output: |buffer| {
            let mut msgs = vec![];

            if buffer.zeroing_executed {
                buffer.zeroing_executed = false;
                let msg_zeroing = MDerive::ZeroingExecuted {
                    ch0_zero: buffer.ch0_zero,
                    ch1_zero: buffer.ch1_zero,
                    ch2_zero: buffer.ch2_zero,
                    ch3_zero: buffer.ch3_zero,
                };
                msgs.push(msg_zeroing);
            }

            if buffer.ch0_coef_changed {
                buffer.ch0_coef_changed = false;
                msgs.push(MDerive::Ch0CoefChanged(buffer.ch0_coef));
            }

            if buffer.ch1_coef_changed {
                buffer.ch1_coef_changed = false;
                msgs.push(MDerive::Ch1CoefChanged(buffer.ch1_coef));
            }

            if buffer.ch2_coef_changed {
                buffer.ch2_coef_changed = false;
                msgs.push(MDerive::Ch2CoefChanged(buffer.ch2_coef));
            }

            if buffer.ch3_coef_changed {
                buffer.ch3_coef_changed = false;
                msgs.push(MDerive::Ch3CoefChanged(buffer.ch3_coef));
            }

            let ch0 = (buffer.ch0_adc - buffer.ch0_zero_saved) * buffer.ch0_coef_saved;
            let ch1 = (buffer.ch1_adc - buffer.ch1_zero_saved) * buffer.ch1_coef_saved;
            let ch2 = (buffer.ch2_adc - buffer.ch2_zero_saved) * buffer.ch2_coef_saved;
            let ch3 = (buffer.ch3_adc - buffer.ch3_zero_saved) * buffer.ch3_coef_saved;
            let full_weight = buffer.calc_full_weight();

            let torque = full_weight / 1000.0 * buffer.length_torque_saved * 9.81;

            let msg = MDerive::WeightValues {
                ch0_calibrated: ch0,
                ch1_calibrated: ch1,
                ch2_calibrated: ch2,
                ch3_calibrated: ch3,
                full_weight,
                tare: buffer.tare,
                weight_without_tare: full_weight - buffer.tare,
                torque,
            };
            msgs.push(msg);

            Some(msgs.into_iter().map(Msg::MDerive).collect())
        },
    };

    let config = Config {
        derive_items: vec![Box::new(item)],
    };

    Cmp::new(config)
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Buffer {
    pub ch0_adc: f64,
    pub ch1_adc: f64,
    pub ch2_adc: f64,
    pub ch3_adc: f64,
    pub temp_adc: f64,
    pub ch0_zero: f64,
    pub ch0_zero_saved: f64,
    pub ch1_zero: f64,
    pub ch1_zero_saved: f64,
    pub ch2_zero: f64,
    pub ch2_zero_saved: f64,
    pub ch3_zero: f64,
    pub ch3_zero_saved: f64,
    pub zeroing_executed: bool,
    pub ch0_coef: f64,
    pub ch0_coef_changed: bool,
    pub ch0_coef_saved: f64,
    pub ch1_coef: f64,
    pub ch1_coef_changed: bool,
    pub ch1_coef_saved: f64,
    pub ch2_coef: f64,
    pub ch2_coef_changed: bool,
    pub ch2_coef_saved: f64,
    pub ch3_coef: f64,
    pub ch3_coef_changed: bool,
    pub ch3_coef_saved: f64,
    pub weight_for_calc_coef_saved: f64,
    pub tare: f64,
    pub length_torque_saved: f64,
}
impl Buffer {
    pub fn calc_full_weight(&self) -> f64 {
        let ch0 = (self.ch0_adc - self.ch0_zero_saved) * self.ch0_coef_saved;
        let ch1 = (self.ch1_adc - self.ch1_zero_saved) * self.ch1_coef_saved;
        let ch2 = (self.ch2_adc - self.ch2_zero_saved) * self.ch2_coef_saved;
        let ch3 = (self.ch3_adc - self.ch3_zero_saved) * self.ch3_coef_saved;
        ch0 + ch1 + ch2 + ch3
    }
}
