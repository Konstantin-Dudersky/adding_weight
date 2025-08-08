use rsiot::{components::cmp_linux_spi_master::*, executor::Component};

use pm_cnv::pmcnv_ai4w_v000002::Device;

use crate::messages::*;

pub fn cmp() -> Component<Config<Msg>, Msg> {
    let adc1_comm = ConfigDevicesCommSettings {
        linux_device: LinuxDevice::SpiWithCs {
            dev_spi: "/dev/spidev0.0".into(),
            dev_gpio: "/dev/gpiochip0".into(),
            gpio_line: 4,
        },
        baudrate: 100_000,
        spi_mode: ConfigDeviceSpiMode::Mode3,
    };

    let adc1 = Device {
        fn_input: |_msg, _buffer| {},
        fn_output: |buffer| {
            let mut msgs = vec![];
            let mut debug_msg = String::new();

            if let Some(value) = buffer.read_registers.data_registers.ain5_ain6 {
                let msg = MSpiMaster::AdcCh0(value);
                let value = value.v();
                debug_msg += &format!("ch0={value:.7} ");
                msgs.push(msg);
            }

            if let Some(value) = buffer.read_registers.data_registers.ain7_ain8 {
                let msg = MSpiMaster::AdcCh1(value);
                let value = value.v();
                debug_msg += &format!("ch1={value:.7} ");
                msgs.push(msg);
            }

            if let Some(value) = buffer.read_registers.data_registers.ain1_ain2 {
                let msg = MSpiMaster::AdcCh2(value);
                let value = value.v();
                debug_msg += &format!("ch2={value:.7} ");
                msgs.push(msg);
            }

            if let Some(value) = buffer.read_registers.data_registers.ain3_ain4 {
                let msg = MSpiMaster::AdcCh3(value);
                let value = value.v();
                debug_msg += &format!("ch3={value:.7} ");
                msgs.push(msg);
            }

            if let Some(value) = buffer.read_registers.data_registers.temperature {
                let msg = MSpiMaster::AdcTemp(value);
                let value = value.C();
                debug_msg += &format!("temp={value:.2} ");
                msgs.push(msg)
            }

            println!("{debug_msg}");
            msgs.into_iter().map(Msg::MSpiMaster).collect()
        },
    };

    let config = Config {
        devices_comm_settings: vec![adc1_comm],
        devices: vec![Box::new(adc1)],
    };

    Cmp::new(config)
}
