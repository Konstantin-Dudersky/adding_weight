use rsiot::{
    components::cmp_linux_spi_master::{ConfigDevicesCommSettings, *},
    components_config::spi_master::ConfigDeviceSpiMode,
    executor::Component,
};

use crate::messages::*;

pub fn new() -> Component<Config<Msg>, Msg> {
    let pm_ai4 = pm_cnv::pm_cnv__ai4_w__v0_0_1::Device {
        address: 0,
        fn_input: |_, _| (),
        fn_output: |buffer| {
            println!("Conf reg: {:?}", buffer.read_registers.conf_register);
            vec![]
        },
    };

    let config = Config {
        devices_comm_settings: vec![ConfigDevicesCommSettings {
            spi_adapter_path: "/dev/spidev1.1",
            baudrate: 1_000_000,
            spi_mode: ConfigDeviceSpiMode::Mode2,
        }],

        devices: vec![Box::new(pm_ai4)],
    };

    Cmp::new(config)
}
