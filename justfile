# Подготовка среды разработки
dev-prepare:
    nu service_rpi/scripts/dev-prepare.nu

compile_service_rpi:
    nu service_rpi/scripts/compile.nu

# Компиляция rpi
compile_machine_rpi: compile_service_rpi
    nu machine_rpi/scripts/compile.nu

# Загрузка на rpi
upload_machine_rpi:
    nu machine_rpi/scripts/upload.nu


dev-grafana:
    cd dev; docker compose up -d
