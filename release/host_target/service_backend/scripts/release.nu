use ../../../scripts/shared.nu *
use const.nu *

read_env

$"mkdir (release_folder)" | execute

# Копируем скрипты
$"cp -ru ($SCRIPTS_FOLDER) (release_folder)" | execute

# Сборка проекта Rust
do {
    cd $SERVICE_ID
    $"cross build
        --target=($env.HOST_RUST_TARGER)
        --release
        --offline" | execute
}

# Rust - копирование собранного файла
$"cp -u (release_binary) (release_folder )" | execute
