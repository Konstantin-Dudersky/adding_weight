use std::{collections::HashMap, time::Duration};

use rsiot::{components::cmp_influxdb3::*, message::Timestamp};

use crate::messages::*;

pub fn cmp() -> rsiot::executor::Component<Config<MRoot>, MRoot> {
    let config = Config {
        host: "0.0.0.0".into(),
        port: 8181,
        database: "mydb".into(),
        fn_input: |msg| {
            let msg = msg.get_custom_data()?;

            let mut items = vec![];

            match msg {
                MRoot::MDerive(msg) => match msg {
                    MDerive::WeightValues {
                        weight,
                        ch0_adc,
                        ch1_adc,
                        ch2_adc,
                        ch3_adc,
                        ch0_adc_zero,
                        ch1_adc_zero,
                        ch2_adc_zero,
                        ch3_adc_zero,
                        ..
                    } => {
                        let item = LineProtocolItem::new_simple("math_weight_raw", weight);
                        items.push(item);

                        let item = LineProtocolItem {
                            table: "weight_sensors".into(),
                            tags: HashMap::new(),
                            fields: HashMap::from([
                                ("CH0_ADC".into(), ch0_adc.into()),
                                ("CH1_ADC".into(), ch1_adc.into()),
                                ("CH2_ADC".into(), ch2_adc.into()),
                                ("CH3_ADC".into(), ch3_adc.into()),
                                ("CH0_with_offset".into(), (ch0_adc - ch0_adc_zero).into()),
                                ("CH1_with_offset".into(), (ch1_adc - ch1_adc_zero).into()),
                                ("CH2_with_offset".into(), (ch2_adc - ch2_adc_zero).into()),
                                ("CH3_with_offset".into(), (ch3_adc - ch3_adc_zero).into()),
                            ]),
                            ts: Some(Timestamp::default()),
                        };
                        items.push(item);
                    }
                },

                MRoot::MMath(msg) => match msg {
                    MMath::AfterWindow(v) => {
                        let item = LineProtocolItem::new_simple("math_weight_after_window", v);
                        items.push(item);
                    }
                    MMath::AfterMovingAverage(v) => {
                        let item =
                            LineProtocolItem::new_simple("math_weight_after_moving_average", v);
                        items.push(item);
                    }
                },

                MRoot::MInjectPeriodic(MInjectPeriodic::Counter(v)) => {
                    items.push(LineProtocolItem::new_simple("counter", v))
                }
                _ => return None,
            }

            Some(items)
        },
        send_period: Duration::from_millis(5000),
    };

    Cmp::new(config)
}
