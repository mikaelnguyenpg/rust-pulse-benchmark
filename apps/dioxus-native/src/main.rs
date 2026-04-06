use dioxus::prelude::*;
use pulse_core::Simulation;
use std::time::Duration;

static CSS: Asset = asset!("/assets/styles.css");

fn main() {
    println!("Hello, world!");
    dioxus::launch(app);
}

#[component]
fn app() -> Element {
    // 1. Khởi tạo State: Simulation Core
    // Chúng ta chạy 1000 hạt trước để test độ mượt (sau đó nâng lên 10,000)
    let mut sim = use_signal(|| Simulation::new(10000, 800.0, 600.0));

    // 2. Game Loop: Cập nhật tọa độ hạt liên tục
    use_future(move || async move {
        loop {
            // Chờ 16ms (~60 FPS)
            tokio::time::sleep(Duration::from_millis(16)).await;

            // Bảo Core cập nhật vị trí các hạt
            sim.with_mut(|s| s.update());
        }
    });

    let current_sim = sim.read();

    rsx! {
        link { rel: "stylesheet", href: CSS }

        main { class: "container",
            h1 { "Welcome to Dioxus Native" }
            p { "Rendering directly via Rust Logic" }
            svg {
                width: "800",
                height: "600",
                class: "simulation-canvas",
                view_box: "0 0 800 600",

                for p in current_sim.particles.iter() {
                    circle {
                                cx: "{p.x}",
                                cy: "{p.y}",
                                r: "2",
                                fill: "#3498db"
                    }
                }
            }
        }
    }
}
