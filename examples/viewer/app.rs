use sable::core::math::Deg;
use sable::resources::Camera;
use zgui::prelude::*;
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};
use zgui_ui_tokens::prelude::*;

use super::{DEFAULT_HEIGHT, DEFAULT_WIDTH};

#[component]
pub fn ViewerApp() -> impl IntoView {
    let viewer = Viewer::new();

    view! {
        ThemeProvider(scheme = ColorScheme::System) {
            column(class="bg-amber-600 w-screen h-screen") {
                Titlebar()
                Viewport()
                box(class="bg-red-300 h-10") { "Footer" }
            }
        }
    }
}

pub struct Viewer {
    camera: RwSignal<Camera, LocalStorage>,
}

impl Viewer {
    pub fn new() -> Self {
        let camera =
            Camera::new_perspective(Deg::new(45.0), DEFAULT_WIDTH / DEFAULT_HEIGHT, 0.01, 100.0);

        Self {
            camera: RwSignal::new_local(camera),
        }
    }
}

#[component]
fn Titlebar() -> impl IntoView {
    view! {
        row(class="h-12 bg-stone-900 text-stone-200 border-b border-stone-500 items-center") {
            MainMenu()
            box(class="bg-transparent flex flex-1 justify-center") { "title "}
        }
    }
}

#[component]
fn MainMenu() -> impl IntoView {
    const START: Placement = Placement::new(Side::Bottom, Align::Start);
    install_stylesheet(
        "hack",
        css!(
            "
/* The bar sits flush in the title bar instead of drawing its own frame. */
.menubar-editor__bar.menubar-editor__bar {
    border-color: transparent;
    background-color: transparent;
    box-shadow: none;
}
    "
        ),
    );

    view! {
        Menubar(class="menubar-editor__bar") {
                MenubarMenu(value = "file") {
                    MenubarTrigger() {"File"}
                    MenubarContent(placement = START) {
                        MenubarItem(shortcut = "Ctrl+N") {
                            "New File"
                        }
                        MenubarItem(shortcut = "Ctrl+O") {
                            "Open…"
                        }
                        MenubarSeparator()
                        MenubarItem(shortcut = "Ctrl+S") {
                            "Save"
                        }
                        MenubarItem(shortcut = "Ctrl+Shift+S") {
                            "Save As…"
                        }
                        MenubarSeparator()
                        MenubarItem(shortcut = "Ctrl+Q") {"Quit"}
                    }
                }
                MenubarMenu(value = "edit") {
                    MenubarTrigger {"Edit"}
                    MenubarContent(placement = START) {
                        MenubarLabel {"History"}
                        MenubarItem(shortcut = "Ctrl+Z") {
                            "Undo"
                        }
                        MenubarItem(shortcut = "Ctrl+Y", disabled = true) {
                            "Redo"
                        }
                        MenubarSeparator()
                        MenubarItem(shortcut = "Ctrl+X") {"Cut"}
                        MenubarItem(shortcut = "Ctrl+C") {"Copy"}
                        MenubarItem(shortcut = "Ctrl+V") {"Paste"}
                    }
                }
                MenubarMenu(value = "view") {
                    MenubarTrigger() {"View"}
                    MenubarContent(placement = START) {
                        // MenubarCheckboxItem(checked = word_wrap) {"Word Wrap"}
                        // MenubarCheckboxItem(checked = minimap) {"Minimap"}
                        MenubarSeparator()
                        MenubarGroup(label = "Layout") {
                            MenubarLabel {"Layout"}
                            // MenubarRadioGroup(value = layout, label = "Layout") {
                            //     MenubarRadioItem(value = "single") {"Single"}
                            //     MenubarRadioItem(value = "split") {"Two Columns"}
                            //     MenubarRadioItem(value = "grid") {"Grid (2×2)"}
                            // }
                        }
                        MenubarSeparator()
                        MenubarItem(shortcut = "Ctrl+=") {"Zoom In"}
                        MenubarItem(shortcut = "Ctrl+-") {"Zoom Out"}
                    }
                }
                MenubarMenu(value = "help") {
                    MenubarTrigger {"Help"}
                    MenubarContent(placement = START) {
                        MenubarItem() {"Documentation"}
                        MenubarItem(shortcut = "Ctrl+K Ctrl+S") {"Keyboard Shortcuts"}
                        MenubarSeparator()
                        MenubarItem() {"About"}
                    }
                }
        }
    }
}

#[component]
fn Viewport() -> impl IntoView {
    view! {
        column(class="flex flex-1") {
            ViewportHeader()
            Stage()
        }
    }
}

#[component]
fn ViewportHeader() -> impl IntoView {
    view! {
        row(class="h-12 bg-red-500 text-gray-100") {"Viewport Header"}
    }
}

#[component]
fn Stage() -> impl IntoView {
    view! {
        box(class="flex flex-1 bg-blue-600 text-gray-100") {"Stage"}
    }
}
