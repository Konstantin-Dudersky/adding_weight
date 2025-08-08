use std::time::Duration;

use rsiot::{components::cmp_math::*, executor::Component};

use crate::messages::*;

pub fn cmp() -> Component<Config<Msg, IntMsg>, Msg> {
    let config = Config {
        fn_input: |msg| match msg {
            Msg::MDerive(MDerive::WeightValues { full_weight, .. }) => {
                Some(IntMsg::InputValue(full_weight))
            }
            _ => None,
        },
        fn_output: |int_msg| match int_msg {
            IntMsg::InputValue(_) => None,
            IntMsg::AfterWindow(v) => Some(vec![Msg::MMath(MMath::AfterWindow(v))]),
            IntMsg::AfterMovingAverage(v) => Some(vec![Msg::MMath(MMath::AfterMovingAverage(v))]),
        },
        algs: vec![
            Algs::LastOverTimeWindow {
                fn_input_value: |int_msg| match int_msg {
                    IntMsg::InputValue(v) => Some(v),
                    _ => None,
                },
                fn_input_window: |_| Some(Duration::from_millis(200)),
                fn_output: |v| IntMsg::AfterWindow(v),
            },
            Algs::SimpleMovingAverage {
                fn_input_value: |int_msg| match int_msg {
                    IntMsg::AfterWindow(v) => Some(v),
                    _ => None,
                },
                fn_input_count: |_| Some(15),
                fn_output: |v| IntMsg::AfterMovingAverage(v),
            },
        ],
    };

    Cmp::new(config)
}

#[derive(Clone, Copy, Debug)]
pub enum IntMsg {
    InputValue(f64),
    AfterWindow(f64),
    AfterMovingAverage(f64),
}

impl IntMsgBound for IntMsg {}
