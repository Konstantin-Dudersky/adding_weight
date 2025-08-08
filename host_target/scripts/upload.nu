scp -r release/machine_rpi user@target:/home/user/
ssh user@target 'sudo chmod +x /home/user/machine_rpi/start.sh'
ssh user@target 'sudo chmod +x /home/user/machine_rpi/stop.sh'
ssh user@target 'sudo chmod +x /home/user/machine_rpi/prepare.sh'
