use dioxus::prelude::*;

#[component]
pub fn Hero() -> Element {
    rsx! {
        div {
            class: "max-w-5xl mb-40 flex flex-col md:flex-row mx-4 mt-8 md:mt-20 lg:mt-32 lg:mx-auto",

            // We can create elements inside the rsx macro with the element name followed by a block of attributes and children.
            aside {
                class: "md:w-[200px] md:shrink-0 -mx-4 md:mx-0 md:px-0",

                div {
                    class: "lg:sticky lg:top-20",
                    div {
                        class: "mb-2 px-4 md:px-0 md:mb-20 flex flex-col md:flex-row items-start",
                        h1 {
                            class: "nimbus uppercase tracking-wide mt-10 md:hidden",
                            a { href: "/", "David Mellors"}
                        }

                    }
                }
            }

            main {
                class: "flex-auto min-w-0 mt-6 md:mt-0 flex flex-col",
                h1 {
                    class: "mb-20 nimbus uppercase tracking-wide mt-[9px] hidden md:block",
                    a { href: "/", "David Mellors"}
                }

                div {
                    class: "flex-auto",
                    div {
                        class: "flex flex-1 items-start space-x-4",
                        div {
                            class: "w-full md:w-9/12",
                            div {
                                class: "-mt-[5px] prose dark:prose-dark md:prose-base prose-lg prose-h1:text-[17px] prose-h2:text-[17px] prose-h3:text-[17px] md:prose-h1:text-[15px] md:prose-h2:text-[15px] md:prose-h3:text-[15px] prose-p:font-serif prose-ul:font-serif prose-ol:font-serif prose-a:text-primary-600 prose-code:text-pink-500 prose-a:underline-offset-2 dark:prose-p:text-gray-300 dark:prose-a:text-secondary-400 dark:prose-code:text-pink-500 dark:prose-headings:text-white dark:prose-invert prose-pre:bg-[#fafafa] dark:prose-pre:bg-[#0E121A] prose-pre:border prose-pre:border-gray-200 dark:prose-pre:border-gray-800",
                                p {
                                    "I'm a developer living in Cape Town, South Africa. Working at ",
                                    a { target: "_blank", rel: "nopener noreferrer", href: "https://takealot.com", "takealot.com"}
                                }
                            }
                        }

                    }
                }
            }
        }
    }
}
