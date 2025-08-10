use std::net::{Ipv4Addr, SocketAddrV4};

mod config_derive;
// mod config_influxdb;
mod config_inject_periodic;
// mod config_linux_uart_master;
mod config_filesystem;
mod config_logger;
mod config_math;
mod config_plc;
mod config_slint;
mod config_spi;
mod config_timescaledb;
mod messages;

use std::time::Duration;

use messages::Msg;
use rsiot::{
    executor::{ComponentExecutor, ComponentExecutorConfig},
    logging::{LogConfig, LogConfigFilter},
};
use slint::Weak;
use tokio::main;

slint::include_modules!();

fn main() {
    let main_window = MainWindow::new().unwrap();
    let main_window_link = main_window.as_weak();

    std::thread::spawn(move || main_executor(main_window_link));

    main_window.run().unwrap();
}

#[main]
async fn main_executor(slint_window: Weak<MainWindow>) {
    // async fn main() {
    LogConfig {
        filter: LogConfigFilter::String("info"),
        tokio_console_addr: SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 6669),
    }
    .run()
    .unwrap();

    let executor_config = ComponentExecutorConfig {
        buffer_size: 1000,
        fn_auth: |msg, _| Some(msg),
        delay_publish: Duration::from_millis(1000),
        fn_tokio_metrics: |_| None,
    };

    ComponentExecutor::<Msg>::new(executor_config)
        .add_cmp(config_derive::cmp())
        .add_cmp(config_inject_periodic::cmp())
        // .add_cmp(config_linux_uart_master::cmp())
        .add_cmp(config_slint::cmp(slint_window))
        .add_cmp(config_logger::cmp())
        .add_cmp(config_math::cmp())
        .add_cmp(config_plc::cmp())
        .add_cmp(config_spi::cmp())
        // .add_cmp(config_timescaledb::cmp())
        .add_cmp(config_filesystem::cmp())
        .wait_result()
        .await
        .unwrap();
}
