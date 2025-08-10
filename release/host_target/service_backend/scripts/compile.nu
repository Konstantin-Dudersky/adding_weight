cd service_rpi

const target_dir = "../release/machine_rpi"
mkdir $target_dir

cross build --target="aarch64-unknown-linux-gnu" --release

cp target/aarch64-unknown-linux-gnu/release/service_rpi $target_dir
