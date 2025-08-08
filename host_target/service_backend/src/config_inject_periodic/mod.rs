use std::time::Duration;

use rsiot::{components::cmp_inject_periodic::*, executor::Component};

use crate::messages::*;

pub fn cmp() -> Component<Config<Msg, impl FnMut() -> Vec<Msg>>, Msg> {
    let mut counter = 0;

    let config = Config {
        period: Duration::from_millis(2000),
        fn_periodic: move || {
            let msg = Msg::MInjectPeriodic(MInjectPeriodic::Counter(counter));
            counter += 1;
            if counter >= 100 {
                counter = 0;
            }
            vec![msg]
        },
    };

    Cmp::new(config)
}
