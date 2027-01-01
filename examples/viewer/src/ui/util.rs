use zgui::prelude::*;

use crate::icons::{LucideProps, lucide};

variants! {
    pub ChevronVariants {
        base: "chevron",
        direction: { Left => "left", Right => "right" } = Right,
    }
}

impl ChevronVariants {
    #[allow(dead_code)]
    pub fn left() -> Self {
        Self {
            direction: ChevronDirection::Left,
        }
    }

    #[allow(dead_code)]
    pub fn right() -> Self {
        Self {
            direction: ChevronDirection::Right,
        }
    }
}

#[component]
pub fn RotatingChevron(
    open: RwSignal<bool, LocalStorage>,
    #[prop(optional)] direction: ChevronVariants,
) -> impl IntoView {
    install_stylesheet("chevron_trigger", CHEVRON_CSS);

    let icon = match direction.direction {
        ChevronDirection::Left => lucide::CHEVRON_LEFT,
        ChevronDirection::Right => lucide::CHEVRON_RIGHT,
    };
    let [(_, dir)] = direction.data_attributes();

    view! {
        Lucide(
            class = direction.classes(),
            icon,
            attr:data-direction = dir,
            attr:data-open = move || open.get().then(|| "true".to_owned()),
        )
    }
}

const CHEVRON_CSS: &str = css!(
    "
    .chevron {
        margin-left: auto;
        transition: var(--zui-motion-duration-normal) var(--zui-motion-ease-standard);
    }

    .chevron[data-direction=right][data-open=true] {
        transform: rotate(90deg);
    }   

    .chevron[data-direction=left][data-open=true] {
        transform: rotate(-90deg);
    }   
"
);
