use dioxus::{document::eval, prelude::*};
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
    let mut sim = use_signal(|| Simulation::new(10000, 800.0, 600.0));
    let mut stats = use_signal(SysStats::default);
    let mut fps = use_signal(|| 0);
    let mut latency = use_signal(|| 0.0);

    // FLAG: Switch giữa SVG và Canvas
    let mut is_canvas = use_signal(|| false);

    // Hook để chạy JavaScript vẽ lên Canvas
    // let mut js_runtime = eval();

    // 2. Game Loop: Cập nhật tọa độ hạt liên tục
    use_future(move || async move {
        let mut collector = MetricsCollector::new();
        let mut second_tick = Instant::now();
        let mut frame_count = 0;

        loop {
            let start = Instant::now();

            // Chờ 16ms (~60 FPS)
            tokio::time::sleep(Duration::from_millis(16)).await;
            // Bảo Core cập nhật vị trí các hạt
            sim.with_mut(|s| s.update());

            latency.set(start.elapsed().as_secs_f64() * 1000.0);

            // CANVAS RENDERING LOGIC
            if *is_canvas.read() {
                let particles = sim.read().particles.clone();
                // Chuyển data sang JSON string
                if let Ok(json_data) = serde_json::to_string(&particles) {
                    let js_code = format!(
                        r#"
                        var canvas = document.getElementById('sim-canvas');
                        if (canvas) {{
                            var ctx = canvas.getContext('2d');
                            var particles = {json_data};
                            ctx.clearRect(0, 0, 800, 600);
                            ctx.fillStyle = '#e74c3c';
                            for (var i = 0; i < particles.length; i++) {{
                                var p = particles[i];
                                ctx.beginPath();
                                ctx.arc(p.x, p.y, 2, 0, Math.PI * 2);
                                ctx.fill();
                            }}
                        }}
                    "#
                    );
                    // Gọi eval trực tiếp trong Dioxus 0.6
                    eval(&js_code);
                }
            }

            frame_count += 1;
            if second_tick.elapsed().as_secs() >= 1 {
                fps.set(frame_count);
                stats.set(collector.collect());
                frame_count = 0;
                second_tick = Instant::now();
            }
        }
    });

    let mode_text = if *is_canvas.read() {
        "Canvas (Immediate Mode)"
    } else {
        "SVG (Retained Mode)"
    };
    let button_text = if *is_canvas.read() {
        "🚀 Switch to SVG (Slow)"
    } else {
        "⚡ Switch to Canvas (Fast)"
    };
    let s_val = stats.read();
    let sim_read = sim.read();

    rsx! {
        link { rel: "stylesheet", href: CSS }

        main { class: "container",
            h1 { "Welcome to Dioxus Native" }
            button {
                onclick: move |_| is_canvas.toggle(),
                "{button_text}"
            }
            div { class: "stats",
                p { "Mode: {mode_text}" }
                p { "FPS: {fps} | Latency: {latency:.2}ms" }
                p { "CPU: {s_val.cpu_usage:.1}% | RAM: {s_val.memory_mb:.1}MB" }
            }

            if *is_canvas.read() {
                // RENDER CANVAS
                canvas {
                    id: "sim-canvas",
                    width: "800",
                    height: "600",
                    class: "canvas"
                }
            } else {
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
}
