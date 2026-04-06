use dioxus::prelude::*;
use pulse_core::{MetricsCollector, Simulation, SysStats};
use std::time::{Duration, Instant};

static CSS: Asset = asset!("/assets/styles.css");

fn main() {
    println!("Hello, world!");
    dioxus::launch(app);
}

#[component]
fn app() -> Element {
    // 1. Khởi tạo State: Simulation Core
    // Chúng ta chạy 1000 hạt trước để test độ mượt (sau đó nâng lên 10,000)
    let mut sim = use_signal(|| Simulation::new(2000, 800.0, 600.0));
    let mut stats = use_signal(SysStats::default);
    let mut fps = use_signal(|| 0);
    let mut latency = use_signal(|| 0.0);

    // 2. Game Loop: Cập nhật tọa độ hạt liên tục
    use_future(move || async move {
        let mut collector = MetricsCollector::new();
        let mut last_tick = Instant::now();
        let mut second_tick = Instant::now();
        let mut frame_count = 0;

        loop {
            let start = Instant::now();

            // Chờ 16ms (~60 FPS)
            tokio::time::sleep(Duration::from_millis(16)).await;
            // Bảo Core cập nhật vị trí các hạt
            sim.with_mut(|s| s.update());

            latency.set(start.elapsed().as_secs_f64() * 1000.0);

            frame_count += 1;
            if second_tick.elapsed().as_secs() >= 1 {
                fps.set(frame_count);
                stats.set(collector.collect());
                frame_count = 0;
                second_tick = Instant::now();
            }
        }
    });

    let s_val = stats.read();
    let sim_read = sim.read();

    rsx! {
        link { rel: "stylesheet", href: CSS }

        main { class: "container",
            h1 { "Welcome to Dioxus Native" }
            div { class: "stats",
                p { "FPS: {fps} | Latency: {latency:.2}ms" }
                p { "CPU: {s_val.cpu_usage:.1}% | RAM: {s_val.memory_mb:.1}MB" }
            }

            svg {
                width: "800",
                height: "600",
                class: "canvas",
                view_box: "0 0 800 600",

                for p in sim_read.particles.iter() {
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
