use dioxus::prelude::*;

static CSS: Asset = asset!("/assets/styles.css");
static DIOXUS_ICON: Asset = asset!("/assets/dioxus.png");

fn main() {
    println!("Hello, world!");
    dioxus::launch(app);
}

#[component]
fn app() -> Element {
    let mut name = use_signal(|| String::new());
    let mut greet_msg = use_signal(|| String::new());

    rsx! {
        // style { {include_str!("../assets/styles.css")} }
        link { rel: "stylesheet", href: CSS }

        main { class: "container",
            h1 { "Welcome to Dioxus Native" }
            div { class: "row",
                a {
                    href: "https://dioxuslabs.com",
                    target: "_blank",
                    img {
                        src: DIOXUS_ICON,
                        class: "logo dioxus",
                        alt: "Dioxus logo"
                    }
                }
            }
            p { "Logic này chạy trực tiếp trên OS, không qua IPC bridge." }
            form {
                class: "row",
                onsubmit: move |_| {
                    greet_msg.set(format!("Hello {}! This is Native Rust.", name.read()));
                },
                input {
                    id: "greet-input",
                    placeholder: "Enter a name...",
                    oninput: move |evt| name.set(evt.value())
                },
                button { r#type: "submit", "Greet" }
            }
            p { "{greet_msg}" }
        }
    }
}
