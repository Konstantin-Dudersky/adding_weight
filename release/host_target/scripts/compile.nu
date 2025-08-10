cd machine_rpi

const target_dir = "../release/machine_rpi"
mkdir $target_dir

cp influxdb3.service $target_dir
cp prepare.sh $target_dir
cp start.sh $target_dir
cp stop.sh $target_dir
cp weight-scale.service $target_dir
