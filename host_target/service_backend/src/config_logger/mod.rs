use rsiot::components::cmp_logger::*;

use crate::messages::*;

pub fn cmp() -> rsiot::executor::Component<Config<Msg>, Msg> {
    let config = Config {
        level: Level::INFO,
        fn_input: |msg| {
            let Some(msg) = msg.get_custom_data() else {
                return Ok(None);
            };
            let text = match msg {
                Msg::MUartMaster(msg) => match msg {
                    _ => return Ok(None),
                },
                _ => return Ok(None),
            };
            Ok(Some(text))
        },
    };

    Cmp::new(config)
}
