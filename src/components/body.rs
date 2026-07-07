use crate::components::Hero;
use dioxus::prelude::*;

#[component]
pub fn Body() -> Element {
    rsx! {
        div {
            class: "antialiased text-gray-800 dark:text-white min-h-screen",
            Hero {},
        }
    }
}
