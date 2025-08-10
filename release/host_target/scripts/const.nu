export def release_folder []  { $"../release/($env.HOST_ID)" }

# Если распространяются бинарники
export const BIN_DIR = "bin"

# Папка со скриптами
export def scripts_folder [] { "scripts" }
