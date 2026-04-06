
# Pulse Benchmark

## 🎯 I. Vision: Core-Lib Driven Architecture

The primary goal of this project is to demonstrate a **"Write Once, Performance Anywhere"** approach. Instead of coupling business logic with UI frameworks, we centralize all heavy lifting into a shared Rust core.

- **Shared Core (`pulse-core`):** A pure Rust library handling data simulation and telemetry.
- **Interface Layer:** Utilizing Tauri's IPC for Webview variants and direct memory access for the Native variant.
- **UI Shells:** Four distinct technological stacks to validate performance boundaries.

## II. The 4 Competitors

Đây là những gì quan sát khi thực hiện benchmark:

1.Tauri 2 + React:

- Đặc điểm: Dùng Webview của OS + JavaScript.
- Key Benchmark: Độ trễ khi gửi dữ liệu qua Bridge (Serialization JSON).

2.Tauri 2 + Leptos:

- Đặc điểm: Dùng Webview nhưng chạy bằng Rust (WASM).
- Key Benchmark: Hiệu năng render DOM so với React. Khả năng "Type-safe" từ Backend xuống Frontend.

3.Tauri 2 + Dioxus:

- Đặc điểm: Tương tự Leptos nhưng Dioxus có cơ chế Virtual DOM khác.
- Key Benchmark: So sánh Developer Experience (DX) và tốc độ compile so với Leptos.

4.Dioxus Native:

- Đặc điểm: Loại bỏ hoàn toàn Webview. Vẽ trực tiếp lên GPU bằng WGPU hoặc Skia.
- Key Benchmark: RAM & CPU cực thấp. Đây sẽ là "vô địch" về hiệu năng nhưng khó làm UI đẹp nhanh như Webview.

### Ý tưởng "Core" để Benchmark

**Data Simulator**: Chạy một thuật toán tính toán tài chính hoặc mô phỏng vật lý với 10,000 thực thể.

### Tóm tắt chiến lược thực thi

1. **Giai đoạn 1 (Core)**: Viết pulse-core có một struct Simulator với hàm next_frame() trả về Vec<Particle>.
2. **Giai đoạn 2 (Native)**: Triển khai dioxus-native trước. Vẽ các hạt này bằng Canvas/WGPU. Đây sẽ là "Performance Ceiling" (Cột mốc cao nhất) để các thằng khác nhìn vào.
3. **Giai đoạn 3 (Tauri Bridge)**: Thiết lập tauri-react. Bạn sẽ thấy ngay sự tụt giảm FPS khi truyền 10,000 hạt qua JSON.
4. **Giai đoạn 4 (Optimized Bridge)**: Triển khai tauri-leptos sử dụng Binary format để truyền dữ liệu.

## III. Technical Architecture (Kiến trúc)

```mermaid
graph TD
    subgraph OS [Operating System]
        SYS[Kernel / sysinfo crate]
    end

    subgraph Core [Shared Core Engine: pulse-core]
        Data[System Data Structs]
        Collector[Async Polling Loop]
        SYS --> Collector
        Collector --> Data
    end

    subgraph Bridge [The High-Speed Links]
        direction LR
        T_CHAN[Tauri v2 Channel - Binary/JSON]
        MPSC[Rust Internal MPSC - Zero-copy]
    end

    Data --> Bridge

    %% Variant: React
    subgraph V_React [Variant: pulse-tauri-react]
        T_CHAN --> R_IPC[JS Bridge / TextDecoder]
        R_IPC --> R_State[React State]
        R_State --> R_DOM[Browser DOM]
        style V_React fill:#f0f9ff,stroke:#0369a1
    end

    %% Variant: Dioxus Native (The Performance Ceiling)
    subgraph V_Native [Variant: pulse-dioxus-native]
        MPSC --> E_State[Native State]
        E_State --> E_GPU[WGPU / Direct GPU Render]
        style V_Native fill:#fff7ed,stroke:#ea580c
    end

    %% Variant: Leptos (Signals)
    subgraph V_Leptos [Variant: pulse-tauri-leptos]
        T_CHAN --> L_WASM[WASM / Bincode Decode]
        L_WASM --> L_Sig[Fine-grained Signals]
        L_Sig --> L_DOM[Surgical DOM Patch]
        style V_Leptos fill:#d1fae5,stroke:#059669
    end

    %% Variant: Dioxus (VDOM)
    subgraph V_Dioxus [Variant: pulse-tauri-dioxus]
        T_CHAN --> D_WASM[WASM / Bincode Decode]
        D_WASM --> D_VDOM[Rust VDOM Diffing]
        D_VDOM --> D_WRY[WRY Render]
    end
```

## IV. Benchmark Methodology (Phương pháp đo đạc)

3 chỉ số vàng:

- **Metric 1: Cold Start Time**: Dùng script đo từ lúc nhấn Enter đến khi cửa sổ UI render xong frame đầu tiên.
- **Metric 2: Memory Footprint**: Đo RAM lúc Idle (nghỉ) và lúc đang xử lý 1,000,000 dòng dữ liệu từ core-lib.
- **Metric 3: Interop Latency**: Đo thời gian cần thiết để truyền một mảng dữ liệu lớn (ví dụ 10MB ảnh) từ Rust Core lên UI.

## V. Project Structure (Cấu trúc)

```plaintext
pulse-benchmark/
├── Cargo.toml                   # Trái tim của hệ thống (Workspace Root)
├── crates/
│   └── pulse-core/              # Nơi chứa logic lấy metrics, dùng chung cho cả 4
├── apps/
│   ├── dioxus-native/           # 1. Dioxus Desktop thuần (1 Cargo.toml)
│   ├── tauri-react/             # 2. Tauri + Vite + React (Chỉ có src-tauri là Rust)
│   │   ├── package.json
│   │   └── src-tauri/Cargo.toml
│   ├── tauri-leptos/            # 3. Tauri + Leptos WASM
│   │   ├── Cargo.toml           # -> Crate 1: Frontend Leptos (WASM)
│   │   └── src-tauri/Cargo.toml # -> Crate 2: Backend Tauri
│   └── tauri-dioxus/            # 4. Tauri + Dioxus WASM
│       ├── Cargo.toml           # -> Crate 1: Frontend Dioxus (WASM)
│       └── src-tauri/Cargo.toml # -> Crate 2: Backend Tauri
├── benchmark-tool/              # Script (Python hoặc Rust) để đo RAM, CPU, Startup time
└── README.md                    # Nơi trình bày kết quả benchmark và phân tích
```

## VI. Getting Started (Hướng dẫn cài đặt)

### Setup dev env

```bash
# Cài đặt Trunk (để build Leptos sang WASM)
cargo install trunk

# Cài đặt Dioxus CLI (để build Dioxus sang WASM)
cargo install dioxus-cli

# Cài đặt Tauri CLI (để gen project Tauri)
cargo install tauri-cli --version "^2.0.0"
```

### Initialize Project

#### Bước 1: Khởi tạo Root và Core

```bash
# Tạo thư mục gốc
mkdir pulse-benchmark && cd pulse-benchmark

# Tạo thư mục chứa các projects
mkdir crates apps

# Khởi tạo pulse-core
cargo new crates/pulse-core --lib
```

#### Bước 2: Tạo Dioxus Native (Không Tauri)

```bash
cd apps
cargo new dioxus-native
cd dioxus-native
# Thêm dioxus với feature desktop
cargo add dioxus --features desktop
cd ../..
```

#### Bước 3: Tauri React

```bash
cd apps
# Chạy lệnh này và CHỌN theo hướng dẫn bên dưới
npm create tauri-app@latest
# 1. Project name: tauri-react
# 2. Identifier: com.benchmark.react
# 3. Choose flavor: TypeScript / JavaScript
# 4. Choose package manager: npm
# 5. Choose UI template: React
# 6. Choose UI flavor: TypeScript
cd ../..
```

##### Troubleshooting: conflict tauri-cli & npm-tauri

```bash
npm install @tauri-apps/api@2.9 @tauri-apps/cli@2.9
# or
npm install @tauri-apps/api@~2.9 @tauri-apps/cli@~2.9
```

#### Bước 4: Tạo Tauri Leptos (WASM)

```bash
cd apps
# Chạy lệnh này và CHỌN theo hướng dẫn:
cargo create-tauri-app
# 1. Project name: tauri-leptos
# 2. Identifier: com.benchmark.leptos
# 3. Choose flavor: Rust
# 4. Choose UI template: Leptos
cd ../..
```

#### Bước 5: Tạo Tauri Dioxus (WASM)

```bash
cd apps
# Chạy lệnh này và CHỌN theo hướng dẫn:
cargo create-tauri-app
# 1. Project name: tauri-dioxus
# 2. Identifier: com.benchmark.dioxus
# 3. Choose flavor: Rust
# 4. Choose UI template: Dioxus
cd ../..
```

#### Bước 6: Kết nối Workspace

```bash
# portfolio-benchmark/Cargo.toml
[workspace]
resolver = "2"
members =[
    "crates/pulse-core",
    
    # Dioxus Native
    "apps/dioxus-native",
    
    # Tauri Host Crates (Backend)
    "apps/tauri-react/src-tauri",
    "apps/tauri-leptos/src-tauri",
    "apps/tauri-dioxus/src-tauri",
    
    # WASM Frontend Crates (Chỉ Leptos & Dioxus mới có)
    "apps/tauri-leptos",
    "apps/tauri-dioxus"
]

[profile.release]
opt-level = 3
lto = true
codegen-units = 1
panic = "abort"
strip = true
```

#### Bước 7: Xử lý Port Conflict (Dev mode)

Khi code, có thể muốn chạy 2-3 app cùng lúc để so sánh. Nhưng mặc định các tool (Vite, Trunk, dx) có thể tranh giành cổng (port) 1420 hoặc 8080 -> Cần đổi port cho chúng:

1. tauri-react: Mở apps/tauri-react/vite.config.ts, đảm bảo nó đang dùng port 1421, hms-port 1425.
2. tauri-leptos: Mở apps/tauri-leptos/Trunk.toml, sửa dòng này (nếu chưa có thì thêm vào):

```Toml
[serve]
port = 1423
```

Sau đó mở apps/tauri-leptos/src-tauri/tauri.conf.json, sửa port trong devUrl thành <http://localhost:1423>.
3. tauri-dioxus: Mở apps/tauri-dioxus/Dioxus.toml, thêm/sửa:

```Toml
[web.app]
port = 1424
```

Sau đó mở apps/tauri-dioxus/src-tauri/tauri.conf.json, sửa devUrl thành <http://localhost:1424>.

#### Bước 8: Test thử nghiệm (Check Init-State)

Bây giờ đứng ở thư mục gốc pulse-benchmark. Test xem Workspace đã hoạt động hoàn hảo chưa:

1. Test 1: Build toàn bộ mã Rust (Core + Native + Tauri Backend + WASM Frontend)

```bash
cargo check
# Nếu nó chạy một lèo tải các crates về và "Finished `dev` profile" mà không báo lỗi "workspace conflict" --> kiến trúc đã thành công!
```

1. Test 2: Chạy thử từng biến thể

```bash
# Chạy Dioxus Native
cargo run -p dioxus-native

# Chạy Tauri React (Nhớ install npm trước)
cd apps/tauri-react && npm install && npm run tauri dev

# Chạy Tauri Leptos
cd apps/tauri-leptos && cargo tauri dev

# Chạy Tauri Dioxus
cd apps/tauri-dioxus && cargo tauri dev
```

## VII. Benchmark Results

|Framework | Startup (ms) | Idle RAM (MB) | 10k Particles (FPS) | Payload Latency|
|--|--|--|-|--|
|Tauri-React|...|...|...|...|
|Tauri-Leptos|...|...|...|...|
|Tauri-Dioxus|...|...|...|...|
|Dioxus-Native|...|...|...|...|

---

### 🟢 Giai đoạn 1: The Engine (pulse-core)

**Mục tiêu:** Tạo ra một "nhà máy" sản xuất dữ liệu hạt (particles) độc lập với mọi framework.

- **Nhiệm vụ chi tiết:**
    1. **Định nghĩa Data Model:** Tạo struct `Particle` với các thuộc tính (x, y, vận tốc, màu sắc).
    2. **Xây dựng Simulator:** Viết logic toán học để các hạt di chuyển và va chạm vào "tường" (border) của cửa sổ.
    3. **Hỗ trợ Serialization:** Sử dụng thư viện `serde` để biến danh sách 10,000 hạt thành định dạng mà UI có thể hiểu (JSON cho React, Binary cho Leptos).
- **Tại sao làm bước này trước?** Để đảm bảo logic tính toán là duy nhất. Khi benchmark, sự khác biệt về tốc độ **chỉ do framework UI gây ra**, không phải do logic thuật toán khác nhau.

### 🔵 Giai đoạn 2: The Performance Ceiling (Dioxus Native)

**Mục tiêu:** Thiết lập "mức trần" hiệu năng cao nhất có thể đạt được.

- **Nhiệm vụ chi tiết:**
    1. **Kết nối trực tiếp:** Import `pulse-core` vào `dioxus-native`.
    2. **Vòng lặp vô hạn (Game Loop):** Dùng `tokio` hoặc `dioxus_desktop::use_window` để tạo một vòng lặp cập nhật vị trí hạt liên tục (ví dụ 60 lần/giây).
    3. **Render:** Vẽ 10,000 hạt này lên màn hình.
- **Tại sao làm bước này?** Vì Dioxus Native chạy chung vùng nhớ với Core, không tốn phí chuyển đổi dữ liệu. Đây là con số "Lý tưởng" để các framework khác nhìn vào và so sánh xem mình bị chậm đi bao nhiêu %.

### 🟡 Giai đoạn 3: The Standard Bridge (Tauri + React)

**Mục tiêu:** Đo lường sự sụt giảm hiệu năng khi đi qua "Cầu nối" (IPC Bridge) truyền thống.

- **Nhiệm vụ chi tiết:**
    1. **Tauri Command:** Viết một hàm `get_particles` trong Rust backend của Tauri. Hàm này sẽ lấy dữ liệu từ Core và trả về một `Vec<Particle>`.
    2. **JSON Serialization:** Đây là nút thắt cổ chai. Tauri sẽ tự động chuyển 10,000 hạt thành một chuỗi JSON khổng lồ.
    3. **Frontend Polling:** React dùng `setInterval` hoặc `requestAnimationFrame` để gọi hàm `invoke("get_particles")` liên tục.
- **Tại sao làm bước này?** Để minh họa nhược điểm lớn nhất của các Webview-based app (như Electron hay Tauri): **Chi phí chuyển đổi dữ liệu từ Rust sang JS là rất đắt đỏ.**

### 🟣 Giai đoạn 4: The Optimization (Tauri + WASM: Leptos/Dioxus)

**Mục tiêu:** Chứng minh sức mạnh của Rust-to-Rust communication trong môi trường Web.

- **Nhiệm vụ chi tiết:**
    1. **Binary Transfer:** Thay vì gửi JSON (Text), chúng ta cấu hình Tauri để gửi dữ liệu dưới dạng **ArrayBuffer (Binary)**.
    2. **WASM Decoding:** Ở phía Frontend (Leptos/Dioxus), chúng ta dùng Rust (WASM) để giải mã binary này cực nhanh.
    3. **Surgical DOM Updates:** Tận dụng hệ thống *Signal* của Leptos để chỉ cập nhật đúng tọa độ các hạt trên màn hình mà không re-render toàn bộ giao diện.
- **Tại sao làm bước này?** Để cho thấy nếu bạn dùng toàn bộ Stack là Rust (từ Core đến UI), bạn có thể tối ưu hóa hiệu năng ngay cả khi đang chạy trong Webview.
