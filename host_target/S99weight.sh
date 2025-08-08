#!/bin/bash

#
# Provides:          weight
### END INIT INFO


cd /root

case "$1" in
	start)
		./service_rpi &
	;;
	stop)
		killall -q service_rpi
	;;
	*)
		echo "Usage: <servicename> {start|stop|status|reload|restart[|probe]"
		exit 1
	;;
esac