use zgui::prelude::*;
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

#[component]
pub fn MainMenu() -> impl IntoView {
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
