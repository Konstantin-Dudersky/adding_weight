use ../../scripts/shared.nu *
use const.nu *

read_env

$"mkdir (release_folder)" | execute

# Копируем скрипты
$"cp -ru (scripts_folder) (release_folder)" | execute

$"cp -u .env (release_folder)" | execute
$"cp -u .env (release_folder)/env" | execute
$"cp -u justfile (release_folder)" | execute
$"cp -u S99weight.sh (release_folder)" | execute
