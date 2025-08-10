export const SERVICE_ID = "service_backend"

# Для Rust - другая архитектура
export def release_binary [] { $"($SERVICE_ID)/target/($env.HOST_RUST_TARGER)/release/($SERVICE_ID)" }

# Выходная папка
export def release_folder [] { $"../release/($env.HOST_ID)/($SERVICE_ID)" }

# Папка со скриптами
export const SCRIPTS_FOLDER = $"($SERVICE_ID)/scripts"
