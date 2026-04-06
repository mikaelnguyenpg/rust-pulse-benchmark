sudo apt-get update -qq
sudo apt-get install -y \
  vim nano curl wget git zsh \
  build-essential pkg-config \
  ca-certificates unzip libssl-dev \
  lldb gdb
# postgresql-client
sudo apt-get install -y \
  libglib2.0-dev \
  libgtk-3-dev \
  libwebkit2gtk-4.1-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev \
  patchelf \
  libxdo-dev

# fix: Gtk-WARNING Locale
sudo apt-get install -y locales
sudo locale-gen en_US.UTF-8

# mise list installed
mise current

rustup target add wasm32-unknown-unknown

cargo install cargo-watch
# cargo install sqlx-cli --no-default-features --features postgres
# Cài đặt Trunk (để build Leptos sang WASM)
# Cài đặt Dioxus CLI (để build Dioxus sang WASM)
# Cài đặt Tauri CLI (để gen project Tauri)
cargo install trunk dioxus-cli
cargo install tauri-cli --version "^2.0.0"
cargo install create-tauri-app --locked

# list system installed tools(lldb postgresql-client)??
dpkg -l | grep -E "postgresql-client|lldb"

# rustup list installed
rustup component list | grep installed

# cargo list installed
cargo install --list
