use rsiot::{components::cmp_filesystem::*, executor::Component, serde_utils::SerdeAlgKind};
use serde::{Deserialize, Serialize};

use crate::messages::*;

#[allow(clippy::collapsible_match)]
pub fn cmp() -> Component<Config<Msg, Buffer>, Msg> {
    let config = Config {
        serde_alg: SerdeAlgKind::Toml,
        filename: "settings.toml".into(),
        call_fn_output_kind: CallFnOutputKind::Always,
        fn_input: |msg, buffer: &Buffer| {
            let new_buffer = match msg {
                Msg::MDerive(msg) => match msg {
                    MDerive::ZeroingExecuted {
                        ch0_zero,
                        ch1_zero,
                        ch2_zero,
                        ch3_zero,
                    } => {
                        let mut buffer = buffer.clone();
                        buffer.ch0_zero_saved = *ch0_zero;
                        buffer.ch1_zero_saved = *ch1_zero;
                        buffer.ch2_zero_saved = *ch2_zero;
                        buffer.ch3_zero_saved = *ch3_zero;
                        buffer
                    }
                    MDerive::Ch0CoefChanged(v) => {
                        let mut buffer = buffer.clone();
                        buffer.ch0_coef_saved = *v;
                        buffer
                    }
                    MDerive::Ch1CoefChanged(v) => {
                        let mut buffer = buffer.clone();
                        buffer.ch1_coef_saved = *v;
                        buffer
                    }
                    MDerive::Ch2CoefChanged(v) => {
                        let mut buffer = buffer.clone();
                        buffer.ch2_coef_saved = *v;
                        buffer
                    }
                    MDerive::Ch3CoefChanged(v) => {
                        let mut buffer = buffer.clone();
                        buffer.ch3_coef_saved = *v;
                        buffer
                    }
                    _ => return None,
                },
                Msg::MSlint(msg) => match msg {
                    MSlint::WeightForCalcCoef { weight } => {
                        let mut buffer = buffer.clone();
                        buffer.weight_for_calc_coef_saved = *weight;
                        buffer
                    }
                    MSlint::SetLengthTorque(value) => {
                        let mut buffer = buffer.clone();
                        buffer.length_torque_saved = *value;
                        buffer
                    }
                    _ => return None,
                },
                _ => return None,
            };
            Some(new_buffer)
        },
        fn_output: |buffer| {
            vec![Msg::MFilesystem(MFilesystem::SavedValues {
                ch0_zero_saved: buffer.ch0_zero_saved,
                ch1_zero_saved: buffer.ch1_zero_saved,
                ch2_zero_saved: buffer.ch2_zero_saved,
                ch3_zero_saved: buffer.ch3_zero_saved,
                ch0_coef_saved: buffer.ch0_coef_saved,
                ch1_coef_saved: buffer.ch1_coef_saved,
                ch2_coef_saved: buffer.ch2_coef_saved,
                ch3_coef_saved: buffer.ch3_coef_saved,
                weight_for_calc_coef_saved: buffer.weight_for_calc_coef_saved,
                length_torque_saved: buffer.length_torque_saved,
            })]
        },
    };

    Cmp::new(config)
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Buffer {
    pub ch0_zero_saved: f64,
    pub ch1_zero_saved: f64,
    pub ch2_zero_saved: f64,
    pub ch3_zero_saved: f64,
    pub ch0_coef_saved: f64,
    pub ch1_coef_saved: f64,
    pub ch2_coef_saved: f64,
    pub ch3_coef_saved: f64,
    pub weight_for_calc_coef_saved: f64,
    pub length_torque_saved: f64,
}
impl BufferBound for Buffer {}
