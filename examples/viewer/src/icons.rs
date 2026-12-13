use zgui::{prelude::*, reactive::LocalStorage};
use zgui_ui_icons::{IconSize, IconStyle, IconVariants};

#[component]
pub fn Lucide(
    #[prop(into)] icon: Signal<&'static str, LocalStorage>,

    #[prop(default = IconSize::Md)] size: IconSize,

    #[prop(into, optional)] label: Option<String>,

    #[prop(into, optional)] class: Classes,

    #[prop(attrs)] attrs: Attrs,
) -> impl IntoView {
    install_stylesheet("zui-icon", IconStyle::CSS);
    install_stylesheet("lucide", LUCIDE_CSS);

    let variants = IconVariants { size };
    let semantics = Attrs::new().a11y_from(match label {
        Some(text) => A11yBinding::new(Role::Image).label(text),
        None => A11yBinding::new(Role::Image).hidden(true),
    });

    view! {
        vector(
            class = variants.classes(),
            class = IconStyle::CLASS,
            class = "lucide",
            attr:data-size = variants.data_attributes()[0].1,
            prop:svg = move || PropValue::from(icon.get()),
            {..semantics},
            {..attrs},
            class = class
        )
    }
}

const LUCIDE_CSS: &str = css!(
    "
    .lucide {
        --zgui-fill: none;
        --zgui-stroke: currentColor;
        --zgui-stroke-width: var(--icon-stroke, 2px);
    }    
    "
);

pub mod lucide {
    include!(concat!(env!("OUT_DIR"), "/lucide.rs"));
}
