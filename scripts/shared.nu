# Выполнить многострочную команду
export def execute []: string -> nothing {
    let command = $in | str replace -a "\n" ' '
    nu -c $command
}

# Чтение переменных окружения из файла .env
export def --env read_env [] {
    open .env | from toml | load-env
}
