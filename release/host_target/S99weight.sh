#!/bin/bash

#
# Provides:          weight
### END INIT INFO


cd /root/host_target/service_backend

case "$1" in
	start)
		./service_backend &
	;;
	stop)
		killall -q service_backend
	;;
	*)
		echo "Usage: <servicename> {start|stop|status|reload|restart[|probe]"
		exit 1
	;;
esac
