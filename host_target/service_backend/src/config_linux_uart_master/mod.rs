use std::time::Duration;

use rsiot::{components::cmp_linux_uart_master::*, executor::Component, message::Message};

use pm_uart_integration::{pm_mod__ai4_w__v_0_0_1, pm_mod__keyboard__v0_0_2};

use crate::messages::*;

pub fn cmp() -> Component<Config<MRoot>, MRoot> {
    let module_ai4w = pm_mod__ai4_w__v_0_0_1::Device {
        address: 2,
        periodic_request: Duration::from_millis(100),
        fn_input: |_, _| (),
        fn_output: |buffer| {
            let msg1 = MUartMaster::WeightValues {
                ch0: buffer.read.value_ch0,
                ch1: buffer.read.value_ch1,
                ch2: buffer.read.value_ch2,
                ch3: buffer.read.value_ch3,
            };

            vec![Message::new_custom(MRoot::MUartMaster(msg1))]
        },
    };

    let module_hmi = pm_mod__keyboard__v0_0_2::Device {
        address: 1,
        periodic_request: Duration::from_millis(50),
        fn_output: |buffer| {
            let mut msgs = vec![];

            let msg1 = MUartMaster::KeyboardButtonPressed(buffer.read.pressed_button);
            msgs.push(Message::new_custom(MRoot::MUartMaster(msg1)));

            let msg3 = MUartMaster::TouchPressed(buffer.read.pressed_touch);
            msgs.push(Message::new_custom(MRoot::MUartMaster(msg3)));

            msgs
        },
    };

    let config = Config::<MRoot> {
        port: "/dev/ttyAMA0",
        baudrate: Baudrate::_115_200,
        data_bits: DataBits::_8,
        parity: Parity::None,
        stop_bits: StopBits::_2,
        timeout: Duration::from_millis(20),
        gpio_chip: "/dev/gpiochip0",
        pin_rts: Some(23),
        devices: vec![Box::new(module_ai4w), Box::new(module_hmi)],
    };

    Cmp::new(config)
}
