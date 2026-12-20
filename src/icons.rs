use nsh_core::{element::ImageSrc, prelude::*};

pub fn categories(filter: Signal<Option<i64>>, total: Option<usize>, groups: &[crate::catalog::Group]) -> AnyElement {
    let choices = std::iter::once((None, None, "Tất cả")).chain(groups.iter().map(|g| (Some(g.id),Some(g),g.name.as_str())));
    let wide=groups.len()>4 || groups.iter().any(|g|g.name.chars().count()>12);
    let bar=if wide {view().flex_row()}else{view().grid().grid_cols(groups.len() as u16+1)};
    let bar=bar
        .gap(px(5.))
        .child(choices.map(move |(category, group, title)| {
            let caption = match (category, total) {
                (None, Some(n)) => format!("{title} · {n}"),
                _ => title.to_owned(),
            };
            let id = category
                .map(|c| format!("catalog-group-{c}"))
                .unwrap_or_else(|| "catalog-all".into());
            let selected = category == filter.get();
            let (bg, fg) = match (selected, total.is_some()) {
                (true, true) => (0xffd467, 0x13253c),
                (true, false) => (0x246bdf, 0xffffff),
                (false, true) => (0xffffff, 0x13253c),
                (false, false) => (0xeaf3fa, 0x13253c),
            };
            nsh_base::button()
                .test_id(&id)
                .accessibility_label(Some(caption.clone().into()))
                .min_h(px(50.))
                .min_w(px(if wide{78.}else{0.})).px(px(if wide{9.}else{0.}))
                .rounded(px(11.))
                .bg(crate::theme::surface(bg))
                .items_center()
                .justify_center()
                .on_press(move || filter.set(category))
                .child(
                    view()
                        .items_center()
                        .gap(px(3.))
                        .child(match group {
                            Some(g)=>crate::catalog_ui::group_art(g.kind,g.photo.clone(),fg,if g.photo.is_some(){27.}else{19.}),
                            None=>Icon::Menu.draw(fg,19.),
                        })
                        .child(
                            text(caption)
                                .text_size(px(if window().width.0 < 550. { 10. } else { 12. }))
                                .font_weight(FontWeight::BOLD)
                                .text_color(crate::theme::foreground(fg)),
                        ),
                )
        }));
    if wide {scroll().horizontal().h(px(54.)).child(bar).into_element()}else{bar.into_element()}
}

#[derive(Clone, Copy)]
pub enum Icon {
    Moon,
    Sun,
    Store,
    Receipt,
    Calendar,
    History,
    Package,
    Tag,
    Wifi,
    Down,
    Cup,
    Topping,
    Split,
    Search,
    Leaf,
    Blend,
    Food,
    Shield,
    User,
    Report,
    Cart,
    Menu,
    Logout,
    Back,
    Close,
    Backspace,
    Add,
    Minus,
    Edit,
    Options,
    Save,
    Eye,
    Print,
    Pause,
    Percent,
    Check,
    Cash,
    Card,
    Qr,
    Refund,
    Trash,
    Clock,
    Refresh,
    Home,
    Settings,
    Chevron,
    Camera,
}

impl Icon {
    pub fn payment(method:crate::orders::Payment)->Self {
        use crate::orders::Payment;
        match method {
            Payment::Cash=>Self::Cash, Payment::Transfer=>Self::Qr,
            Payment::Card=>Self::Card, Payment::Mixed=>Self::Split,
        }
    }
    pub fn draw(self, color: u32, size: f32) -> AnyElement {
        use Icon::*;
        let path = match self {
            Camera => "M3 7h4l2-3h6l2 3h4v13H3ZM16 13a4 4 0 1 1-8 0 4 4 0 1 1 8 0Z",
            Settings => "M9 3h6l.6 2.4 2.2 1.3 2.4-.7 2.4 4.2-1.9 1.8v2l1.9 1.8-2.4 4.2-2.4-.7-2.2 1.3L15 23H9l-.6-2.4-2.2-1.3-2.4.7-2.4-4.2L3.3 14v-2l-1.9-1.8L3.8 6l2.4.7 2.2-1.3ZM16 13a4 4 0 1 1-8 0 4 4 0 1 1 8 0Z",
            Chevron => "M9 5l7 7-7 7",
            Split => "M12 21v-5c0-5-7-4-7-10V3M2 6l3-3 3 3M12 16c0-5 7-4 7-10V3M16 6l3-3 3 3",
            Topping => "M3 12h18a9 9 0 0 1-18 0ZM6 9a2 2 0 1 0 0-4 2 2 0 1 0 0 4ZM12 7a2 2 0 1 0 0-4 2 2 0 1 0 0 4ZM18 9a2 2 0 1 0 0-4 2 2 0 1 0 0 4Z",
            Leaf => "M4 19C-1 7 12 6 21 3c0 14-5 19-15 16M3 21l12-11",
            Blend => "M5 8h14l-2 13H7ZM4 8h16M8 8a4 4 0 0 1 8 0M15 5l2-3h3M9 13h6",
            Food => {
                "M3 12h18M4 12a8 8 0 0 1 16 0M3 16h18M4 16v1q0 4 4 4h8q4 0 4-4v-1M10 8h.5m4-1h.5"
            }
            Search => "M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0ZM15 15l6 6",
            Cup => {
                "M4 9h13v6a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5ZM17 10h1a3 3 0 0 1 0 6h-1M7 3v2m4-2v2m4-2v2"
            }
            Shield => "M12 2 4 5v6q0 7 8 11 8-4 8-11V5ZM8.5 12l2.5 2.5 5-5",
            User => "M16 7a4 4 0 1 1-8 0 4 4 0 1 1 8 0ZM4 21v-2q0-5 8-5t8 5v2",
            Report => "M3 3v18h18M8 16v-4m5 4V5m5 11V9",
            Cart => {
                "M2 3h3l3 12h11l3-9H6M10 20a1 1 0 1 1-2 0 1 1 0 1 1 2 0Zm9 0a1 1 0 1 1-2 0 1 1 0 1 1 2 0Z"
            }
            Menu => "M3 4h7v7H3ZM14 4h7v7h-7ZM3 15h7v6H3ZM14 15h7v6h-7Z",
            Logout => "M10 3H4v18h6M9 12h12m-5-5 5 5-5 5",
            Back => "M21 12H3m8-8-8 8 8 8",
            Close => "M5 5l14 14M5 19 19 5",
            Backspace => "M9 5h13v14H9l-7-7ZM12 9l6 6m0-6-6 6",
            Add => "M4 12h16M12 4v16",
            Minus => "M4 12h16",
            Edit => "M4 16 17 3l4 4-13 13-5 1ZM14 6l4 4",
            Options => {
                "M3 7h4m4 0h10M3 17h10m4 0h4M11 7a2 2 0 1 1-4 0 2 2 0 1 1 4 0ZM17 17a2 2 0 1 1-4 0 2 2 0 1 1 4 0Z"
            }
            Save => "M4 3h12l5 5v13H4ZM8 3v6h7V3M8 21v-7h9v7",
            Eye => "M2 12Q12-3 22 12 12 27 2 12ZM15 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0Z",
            Print => "M6 8V3h12v5M6 17H3V8h18v9h-3M6 14h12v7H6ZM17 11h1",
            Pause => "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0ZM9 9v6m6-6v6",
            Percent => {
                "M4 20 20 4M9 6a3 3 0 1 1-6 0 3 3 0 1 1 6 0ZM21 18a3 3 0 1 1-6 0 3 3 0 1 1 6 0Z"
            }
            Check => "M4 12l5 5L20 6",
            Card => "M4 4h16q2 0 2 2v12q0 2-2 2H4q-2 0-2-2V6q0-2 2-2ZM2 9h20M6 15h4",
            Cash => "M2 5h20v14H2ZM15 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0ZM5 12h1m12 0h1",
            Qr => "M3 3h6v6H3ZM15 3h6v6h-6ZM3 15h6v6H3ZM14 14h3v3h4m-7 4h3m4 0v-1",
            Refund => "M4 10h11a5 5 0 0 1 0 10H9M9 5l-5 5 5 5",
            Trash => "M3 6h18M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7m4-7v7",
            Clock => "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0ZM12 6v6l4 2",
            Refresh => "M21 4v6h-6M3 20v-6h6M4 9a8.5 8.5 0 0 1 16-1l1 2M3 14l1 2a8.5 8.5 0 0 0 16-1",
            Calendar => "M5 5h14a2 2 0 0 1 2 2v13a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2ZM7 2v6M17 2v6M3 11h18M9 16l2 2 4-4",
            History => "M3 4v6h6M3 10a9 9 0 1 1 2 9M12 7v5l3 2",
            Package => "M3 7l9-5 9 5v10l-9 5-9-5ZM3 7l9 5 9-5M12 12v10M7.5 4.5l9 5",
            Tag => "M3 3h9l10 10-9 9L3 12ZM8 8h.5",
            Wifi => "M2 8a16 16 0 0 1 20 0M5 12a11 11 0 0 1 14 0M8 16a6 6 0 0 1 8 0M12 20h.1",
            Down => "M6 9l6 6 6-6",
            Receipt => "M5 3l3 2 4-2 4 2 3-2v18l-3-2-4 2-4-2-3 2ZM9 9h6M9 13h6",
            Moon => "M21 14A9 9 0 0 1 10 3a9 9 0 1 0 11 11Z",
            Sun => "M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5M17.5 17.5 19 19M5 19l1.5-1.5M17.5 6.5 19 5",
            Store => "M3 10l2-7h14l2 7M3 10a3 3 0 0 0 6 0 3 3 0 0 0 6 0 3 3 0 0 0 6 0M5 14v7h14v-7M10 21v-5h4v5",
            Home => "M2 11 12 3l10 8M5 9v12h5v-7h4v7h5V9",
        };
        let ink=crate::theme::icon(color);
        dynamic(move||{
        let color=ink();
        let markup = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path d="{path}" fill="none" stroke="#{color:06x}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>"##
        );
        svg(ImageSrc::svg_markup(&markup))
            .w(px(size))
            .h(px(size))
            .into_element()
        })
    }
}

// Icon-only controls keep their full accessible name on the parent button.
pub fn content(id: &str, title: SharedString, color: u32, size: f32) -> AnyElement {
    use Icon::*;
    let compact = match id {
        "logout" => Some(Logout),
        "pin-Xóa" => Some(Trash),
        "pin-⌫" => Some(Backspace),
        "manager-home" | "back-discount" | "back-hold" | "back-void" | "cancel-end-shift"
        | "cancel-refund" | "back-menu" => Some(Back),
        "close-split" | "item-cancel" | "topping-cancel" | "cancel-options" => Some(Close),
        _ if id.starts_with("split-line-") => Some(Split),
        "quantity-add" => Some(Add),
        "quantity-minus" => Some(Minus),
        _ if id.starts_with("edit-line-")
            || id.starts_with("item-edit-")
            || id.starts_with("topping-edit-") =>
        {
            Some(Edit)
        }
        _ if id.starts_with("reprint-") => Some(Print),
        _ if id.starts_with("receipt-preview-") => Some(Eye),
        _ => None,
    };
    if let Some(icon) = compact {
        return icon.draw(color, 21.);
    }
    let icon = match id {
        "report-today" => Some(Calendar),
        "report-all" => Some(History),
        "catalog-items" => Some(Package),
        "catalog-groups" => Some(Menu),
        "catalog-toppings" => Some(Topping),
        "printer-reset" => Some(Refresh),
        "item-preview-back" => Some(Edit),
        "welcome-next" => Some(Chevron),
        "welcome-back" | "setup-back" | "cancel-shop" | "back-shops" | "wifi-back" => Some(Back),
        "wifi-save" => Some(Save),
        "start-demo" => Some(Eye),
        "start-empty" => Some(Add),
        "create-shop" => Some(Store),
        "save-options" => Some(Check),
        "split-quantity" | "split-all" => Some(Split),
        "discount-percent" => Some(Percent),
        "discount-amount" => Some(Cash),
        "clear-discount" => Some(Close),
        _ if id.starts_with("account-") => Some(User),
        _ if id.starts_with("resume-held-") => Some(History),
        _ if id.starts_with("void-reason-") => Some(Tag),
        "manager-pos" | "sales-tab" | "checkout" => Some(Cart),
        "manager-report" | "report-tab" => Some(Report),
        "manager-printer" | "open-prebill" => Some(Print),
        "manager-catalog" => Some(Menu),
        "admin-accounts" | "create-account" => Some(User),
        "setup-submit" => Some(Check),
        "item-new" | "topping-new" => Some(Add),
        "item-preview" => Some(Eye),
        "item-save" | "topping-save" | "printer-save" | "shop-save" | "confirm-hold" => Some(Save),
        "hold-cart" | "held-list" => Some(Pause),
        "open-discount" => Some(Percent),
        "void-cart" | "confirm-void" => Some(Trash),
        "apply-discount" | "apply-payment" | "confirm-payment" | "confirm-end-shift" => Some(Check),
        "my-shops" => Some(Store),
        "add-shop" => Some(Add),
        "end-shift" => Some(Clock),
        "pay-cash" => Some(Cash),
        "pay-card" => Some(Card),
        "pay-mixed" => Some(Split),
        "pay-transfer" => Some(Qr),
        _ if id.starts_with("refund-") || id == "confirm-refund" => Some(Refund),
        _ => None,
    };
    let color = if id == "void-cart" { 0xb42a29 } else { color };
    let label = text(title)
        .text_size(px(size))
        .font_weight(FontWeight::BOLD)
        .text_color(crate::theme::foreground(color));
    let Some(icon) = icon else {
        return label.into_element();
    };
    if (window().width.0 < 455. && matches!(id,"catalog-items"|"catalog-groups"|"catalog-toppings")) || matches!(
        id,
        "sales-tab"
            | "held-list"
            | "report-tab"
            | "open-discount"
            | "open-prebill"
            | "hold-cart"
            | "void-cart"
    ) {
        return view()
            .items_center()
            .gap(px(2.))
            .child(icon.draw(color, 20.))
            .child(label.text_size(px(
                if (380.0..440.0).contains(&window().width.0)
                    && !matches!(id, "sales-tab" | "held-list" | "report-tab")
                {
                    10.
                } else {
                    11.
                },
            )))
            .into_element();
    }
    view()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .child(icon.draw(color, 18.))
        .child(label)
        .into_element()
}
