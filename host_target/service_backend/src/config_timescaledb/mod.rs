use std::time::Duration;

use rsiot::{components::cmp_timescaledb::*, executor::Component};

use crate::messages::*;

#[allow(clippy::collapsible_match)]
pub fn cmp() -> Component<Config<Msg>, Msg> {
    let config = Config {
        connection_string: String::from("postgres://postgres:postgres@dev:5432/db_data"),
        max_connections: 10,
        send_period: Duration::from_millis(1000),
        fn_input: |msg| {
            let rows = match msg {
                Msg::MInjectPeriodic(msg) => match msg {
                    MInjectPeriodic::Counter(v) => {
                        vec![Row::new_simple("target", "counter", *v as f64)]
                    }
                },
                Msg::MSpiMaster(msg) => match msg {
                    MSpiMaster::AdcCh0(v) => {
                        vec![Row::new_simple("spi", "ch0", v.v())]
                    }
                    MSpiMaster::AdcCh1(v) => {
                        vec![Row::new_simple("spi", "ch1", v.v())]
                    }
                    MSpiMaster::AdcCh2(v) => {
                        vec![Row::new_simple("spi", "ch2", v.v())]
                    }
                    MSpiMaster::AdcCh3(v) => {
                        vec![Row::new_simple("spi", "ch3", v.v())]
                    }
                    MSpiMaster::AdcTemp(v) => {
                        vec![Row::new_simple("spi", "temp", v.C())]
                    }
                },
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
                        vec![
                            Row::new_simple("weight", "ch0", *ch0_calibrated),
                            Row::new_simple("weight", "ch1", *ch1_calibrated),
                            Row::new_simple("weight", "ch2", *ch2_calibrated),
                            Row::new_simple("weight", "ch3", *ch3_calibrated),
                            Row::new_simple("weight", "full_weight", *full_weight),
                            Row::new_simple("weight", "tare", *tare),
                            Row::new_simple("weight", "weight_without_tare", *weight_without_tare),
                            Row::new_simple("weight", "torque", *torque),
                        ]
                    }
                    _ => return None,
                },
                _ => return None,
            };

            Some(rows)
        },
    };

    Cmp::new(config)
}
