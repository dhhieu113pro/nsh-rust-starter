use crate::{icons::Icon, theme};
use nsh_base::button;
use nsh_core::prelude::*;

const INK: u32 = 0x13253c;
const GREEN: u32 = 0x097756;
const BAR: u32 = 0xfdfefe;
const SELECTED: u32 = 0xe0f4ec;

pub fn bar(count: u16) -> View {
    view()
        .w_full()
        .max_w(px(124. * count as f32))
        .self_center()
        .grid()
        .grid_cols(count)
        .p(px(4.))
        .rounded(px(34.))
        .border(px(1.))
        .border_color(theme::surface(0xe1ebf4))
        .bg(theme::surface(BAR))
        .shadow_md()
}

pub fn tab(
    id: &str,
    label: &'static str,
    name: &'static str,
    icon: Icon,
    selected: bool,
    go: impl Fn() + 'static,
) -> AnyElement {
    let sale = id == "manager-pos";
    let color = if selected || sale { GREEN } else { INK };
    let size = if window().width.0 < 355. {
        9.
    } else if window().width.0 < 420. {
        10.
    } else {
        11.
    };
    let symbol = if sale {
        view()
            .w(px(40.))
            .h(px(25.))
            .rounded(px(10.))
            .items_center()
            .justify_center()
            .bg(theme::surface(GREEN))
            .child(Icon::Add.draw(0xffffff, 21.))
            .into_element()
    } else {
        icon.draw(color, 23.)
    };
    button()
        .test_id(id)
        .accessibility_label(Some(name.into()))
        .min_w(px(0.))
        .h(px(52.))
        .rounded(px(26.))
        .bg(theme::surface(if selected { SELECTED } else { BAR }))
        .items_center()
        .justify_center()
        .active(|s| s.opacity(0.65))
        .on_press(go)
        .child(
            view().items_center().gap(px(2.)).child(symbol).child(
                text(label)
                    .text_size(px(size))
                    .font_weight(if selected || sale {
                        FontWeight::BOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(theme::foreground(color)),
            ),
        )
        .into_element()
}
