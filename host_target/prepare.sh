sudo cp ~/machine_rpi/weight-scale.service /etc/systemd/system
sudo cp ~/machine_rpi/influxdb3.service /etc/systemd/system

sudo systemctl daemon-reload

sudo systemctl enable weight-scale
sudo systemctl enable influxdb3
