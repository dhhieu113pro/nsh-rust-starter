use crate::{
    auth::Session,
    dashboard::{Cart, Dashboard, Sale},
    icons::Icon,
    orders::{Orders, dong},
    portal::Page,
};
use nsh_base::button;
use nsh_core::prelude::*;

const INK: u32 = 0x122840;
const MUTED: u32 = 0x536c82;
const GREEN: u32 = 0x097756;
const MINT: u32 = 0x56e1b4;
const WHITE: u32 = 0xffffff;
const PALE: u32 = 0xeaf2f8;
const BLUE: u32 = 0x2667cc;
const ALERT: u32 = 0xb34332;

fn txt(value: impl Into<SharedString>, size: f32, color: u32) -> impl IntoElement {
    text(value.into())
        .text_size(px(size))
        .text_color(crate::theme::foreground(color))
}
fn bold(value: impl Into<SharedString>, size: f32, color: u32) -> impl IntoElement {
    text(value.into())
        .text_size(px(size))
        .text_color(crate::theme::foreground(color))
        .font_weight(FontWeight::BOLD)
}
fn row() -> View {
    view().flex_row().items_center().gap(px(8.))
}
fn panel() -> View {
    view()
        .bg(crate::theme::surface(WHITE))
        .p(px(14.))
        .gap(px(11.))
        .rounded(px(18.))
        .shadow_xs()
        .min_w(px(0.))
}
fn badge(t: impl Into<SharedString>, fg: u32, bg: u32) -> View {
    view()
        .bg(crate::theme::surface(bg))
        .rounded(px(9.))
        .px(px(8.))
        .py(px(4.))
        .child(bold(t, 11., fg))
}
fn heading(icon: Icon, title: &'static str, count: usize) -> View {
    row()
        .child(icon.draw(GREEN, 19.))
        .child(view().flex_1().child(bold(title, 16., INK)))
        .child(badge(count.to_string(), MUTED, PALE))
}
fn tool(id: &str, title: &'static str, icon: Icon, go: impl Fn() + 'static) -> impl IntoElement {
    button()
        .test_id(id)
        .accessibility_label(Some(title.into()))
        .w(px(42.))
        .h(px(42.))
        .rounded(px(13.))
        .items_center()
        .justify_center()
        .bg(crate::theme::surface(WHITE))
        .active(|s| s.opacity(0.65))
        .on_press(go)
        .child(icon.draw(INK, 20.))
}

pub(crate) fn manager_page(page: Signal<Page>, content: impl IntoElement) -> AnyElement {
    let content=if page.get()==Page::Catalog {
        view().flex_1().min_h(px(0.)).w_full().max_w(px(1240.)).self_center().px(px(10.)).pt(px(8.)).child(content).into_element()
    }else{
        scroll().test_id("manager-content").flex_1().min_h(px(0.)).child(content).into_element()
    };
    view()
        .flex_1()
        .p_safe_area()
        .bg(crate::theme::surface(PALE))
        .text_color(crate::theme::foreground(INK))
        .child(content)
        .child(
            view()
                .w_full()
                .max_w(px(1060.))
                .self_center()
                .px(px(10.))
                .py(px(8.))
                .child(bottom_tabs(page)),
        )
        .into_element()
}

fn bottom_tabs(page: Signal<Page>) -> View {
    let current = page.get();
    view()
        .grid()
        .grid_cols(5)
        .gap(px(3.))
        .p(px(5.))
        .bg(crate::theme::surface(WHITE))
        .rounded(px(17.))
        .shadow_sm()
        .child(
            [
                ("manager-home", "Tổng Quan", "Tổng Quan", Icon::Home, Page::Home, GREEN),
                (
                    "manager-pos",
                    "Bán hàng",
                    "Mở quầy bán hàng",
                    Icon::Cart,
                    Page::Pos,
                    GREEN,
                ),
                (
                    "manager-report",
                    "Báo cáo",
                    "Báo cáo doanh thu",
                    Icon::Report,
                    Page::Reports,
                    BLUE,
                ),
                (
                    "manager-catalog",
                    "Sản phẩm",
                    "Quản lý sản phẩm",
                    Icon::Menu,
                    Page::Catalog,
                    0xc05e17,
                ),
                ("manager-settings","Cài đặt","Cài đặt",Icon::Settings,Page::Settings,0x7053b7),
            ]
            .into_iter()
            .map(move |(id, label, name, icon, target, color)| {
                let primary = target == current ||
                    (target==Page::Settings && matches!(current,Page::Printer|Page::Wifi));
                button()
                    .test_id(id)
                    .accessibility_label(Some(name.into()))
                    .min_h(px(55.))
                    .rounded(px(12.))
                    .bg(crate::theme::surface(if primary { GREEN } else { WHITE }))
                    .items_center()
                    .justify_center()
                    .active(|s| s.opacity(0.72))
                    .on_press(move || page.set(target))
                    .child(
                        view()
                            .items_center()
                            .gap(px(5.))
                            .child(icon.draw(if primary { WHITE } else { color }, 21.))
                            .child(bold(
                                label,
                                if window().width.0 < 380. { 10. } else if window().width.0 < 560. { 11. } else { 13. },
                                if primary { WHITE } else { INK },
                            )),
                    )
            }),
        )
}

fn income(data: &Dashboard, selection: Signal<Option<usize>>) -> View {
    let values = data.net;
    let selected = selection.get().unwrap_or(data.hour / 3);
    let high = values.iter().copied().max().unwrap_or(0).max(0) as f32;
    let low = values.iter().copied().min().unwrap_or(0).min(0).abs() as f32;
    let scale = 76. / (high + low).max(1.);
    let above = if low == 0. { 76. } else { high * scale };
    let below = 76. - above;
    let hint = if data.sales == 0 && data.refunds == 0 && data.orders.is_empty() {
        "Chưa có giao dịch".to_owned()
    } else {
        format!(
            "{:02}–{:02}h   {}",
            selected * 3,
            selected * 3 + 3,
            dong(values[selected])
        )
    };
    view()
        .rounded(px(20.))
        .p(px(16.))
        .bg(crate::theme::surface(INK))
        .gap(px(9.))
        .child(
            row()
                .justify_between()
                .child(bold("Thực thu hôm nay", 14., MINT))
                .child(txt(data.date.clone(), 12., 0xc5d7ea)),
        )
        .child(bold(dong(data.sales - data.refunds), 30., WHITE))
        .child(
            row()
                .justify_between()
                .child(txt("Theo khung giờ", 12., 0xb8cde0))
                .child(bold(hint, 12., WHITE)),
        )
        .child(
            view()
                .grid()
                .grid_cols(8)
                .gap(px(4.))
                .child(values.into_iter().enumerate().map(move |(i, net)| {
                    let height = (net.unsigned_abs() as f32 * scale).min(76.);
                    let on = i == selected;
                    let color = if net < 0 { 0xff937f } else { MINT };
                    let track = if on { 0x355570 } else { 0x203c56 };
                    button()
                        .test_id(&format!("income-{i}"))
                        .accessibility_label(Some(
                            format!("{:02}–{:02} giờ · {}", i * 3, i * 3 + 3, dong(net)).into(),
                        ))
                        .on_press(move || selection.set(Some(i)))
                        .items_center()
                        .child(
                            view()
                                .w_full()
                                .items_center()
                                .gap(px(5.))
                                .child(
                                    view()
                                        .w_full()
                                        .rounded(px(6.))
                                        .bg(crate::theme::surface(track))
                                        .child(view().h(px(above)).justify_end().child(
                                            (net > 0).then(|| {
                                                view()
                                                    .rounded(px(5.))
                                                    .bg(crate::theme::surface(color))
                                                    .h(px(height.max(2.)))
                                            }),
                                        ))
                                        .child(view().h(px(2.)).bg(crate::theme::surface(if on {
                                            WHITE
                                        } else {
                                            0x58748d
                                        })))
                                        .child(view().h(px(below)).child((net < 0).then(|| {
                                            view()
                                                .rounded(px(5.))
                                                .bg(crate::theme::surface(color))
                                                .h(px(height.max(2.)))
                                        }))),
                                )
                                .child(bold(
                                    format!("{:02}h", 3 * i),
                                    11.,
                                    if on { WHITE } else { 0xb8cde0 },
                                )),
                        )
                })),
        )
        .child(view().h(px(1.)).bg(crate::theme::surface(0x31516a)))
        .child(
            view().grid().grid_cols(3).gap(px(5.)).child(
                [
                    ("Tiền bán", dong(data.sales)),
                    ("Đã hoàn", dong(data.refunds)),
                    ("Đơn hàng", data.orders.len().to_string()),
                ]
                .into_iter()
                .map(|(label, amount)| {
                    view()
                        .gap(px(4.))
                        .child(txt(label, 12., 0xb8cde0))
                        .child(bold(amount, 14., WHITE))
                }),
            ),
        )
}

fn carts(rows: Vec<Cart>) -> View {
    panel()
        .child(heading(Icon::Cart, "Giỏ đang bán", rows.len()))
        .child(
            rows.is_empty()
                .then(|| txt("Chưa có giỏ hàng đang bán.", 13., MUTED)),
        )
        .child(rows.into_iter().map(|c| {
            view()
                .gap(px(6.))
                .rounded(px(12.))
                .p(px(10.))
                .bg(crate::theme::surface(0xf1f7fb))
                .child(
                    row()
                        .justify_between()
                        .child(bold(format!("{} · {} món", c.seller, c.quantity), 14., INK))
                        .child(badge("Chỉ xem", BLUE, 0xe0edff)),
                )
                .child(txt(c.items, 13., MUTED))
                .child(bold(
                    c.due.map(dong).unwrap_or_else(|| "Cần sửa mức giảm".into()),
                    15.,
                    GREEN,
                ))
        }))
}

fn orders(rows: Vec<Sale>, limit: Signal<usize>) -> View {
    let n = rows.len();
    let shown = limit.get();
    panel()
        .child(heading(Icon::Report, "Đơn hôm nay", n))
        .child(
            rows.is_empty()
                .then(|| txt("Đơn đã thanh toán sẽ xuất hiện ở đây.", 13., MUTED)),
        )
        .child(rows.into_iter().take(shown).map(|o| {
            let icon = Icon::payment(o.payment);
            let payment = o.payment.label();
            view()
                .gap(px(5.))
                .child(
                    row()
                        .child(icon.draw(if o.payment==crate::orders::Payment::Cash { GREEN } else { BLUE }, 18.))
                        .child(view().flex_1().child(bold(
                            format!("#{:04}  ·  {}", o.id, o.time),
                            14.,
                            INK,
                        )))
                        .child(bold(
                            dong(o.amount),
                            14.,
                            if o.refunded { ALERT } else { GREEN },
                        )),
                )
                .child(txt(o.items, 13., INK))
                .child(
                    row()
                        .child(view().flex_1().child(txt(
                            format!("{} · {payment}", o.seller),
                            12.,
                            MUTED,
                        )))
                        .child(o.refunded.then(|| badge("Đã hoàn", ALERT, 0xffebe6))),
                )
                .child(view().h(px(1.)).bg(crate::theme::surface(PALE)))
        }))
        .child((n > shown).then(|| {
            button()
                .test_id("more-orders")
                .min_h(px(44.))
                .bg(crate::theme::surface(PALE))
                .rounded(px(10.))
                .items_center()
                .justify_center()
                .on_press(move || limit.update(|n| *n += 10))
                .flex_row().gap(px(5.)).child(Icon::Down.draw(BLUE,16.)).child(bold("Xem thêm đơn", 13., BLUE))
        }))
}

pub fn home(
    db: Stored<Orders>,
    session: Stored<Session>,
    page: Signal<Page>,
    logout: impl Fn() + Copy + 'static,
    can_switch: bool,
) -> AnyElement {
    let read = move || db.with(|d| d.dashboard(&session.get()));
    let data = signal(read());
    let selected = signal(None::<usize>);
    let limit = signal(10usize);
    let refresh = move || {
        let next = read();
        if data.get_untracked() != next {
            data.set(next);
        }
    };
    set_interval(std::time::Duration::from_secs(10), refresh);
    manager_page(
        page,
        view()
            .w_full()
            .max_w(px(1060.))
            .self_center()
            .p(px(12.))
            .gap(px(12.))
            .child(
                row()
                    .child(
                        view()
                            .flex_1()
                            .min_w(px(0.))
                            .gap(px(2.))
                            .child(bold("Tổng Quan", 21., INK))
                            .child(txt(
                                db.with(|d|d.shop(&session.get())).map(|s|s.name).unwrap_or_default(),
                                13.,
                                MUTED,
                            )),
                    )
                    .child(can_switch.then(||tool("switch-shop","Cửa hàng của tôi",Icon::Store,move||page.set(Page::Shops))))
                    .child(tool(
                        "dashboard-refresh",
                        "Làm mới",
                        Icon::Refresh,
                        move || {
                            selected.set(None);
                            refresh();
                        },
                    ))
                    .child(tool("logout", "Đăng xuất", Icon::Logout, logout)),
            )
            .child(dynamic(move || {
                let d = match data.get() {
                    Ok(d) => d,
                    Err(e) => return panel().child(txt(e, 14., ALERT)).into_element(),
                };
                let chart = income(&d, selected);
                let left = view()
                    .gap(px(12.))
                    .min_w(px(0.))
                    .child(chart)

                    .child(carts(d.carts));
                let right = orders(d.orders, limit);
                if window().width.0 >= 810. {
                    view()
                        .grid()
                        .grid_cols(2)
                        .gap(px(12.))
                        .child(left)
                        .child(right)
                        .into_element()
                } else {
                    view().gap(px(12.)).child(left).child(right).into_element()
                }
            })),
    )
}
