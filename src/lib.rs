mod orders;
mod menu;
mod pos;

use nsh_base::{button, input, theme};
use nsh_core::{element::desktop::window as app_window, prelude::*};
use orders::{dong, Draft, Order, Orders, Status};

#[native_module("nsh-rust-starter/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen { List, Edit(Option<i64>) }

fn open_local() -> Result<Orders, String> {
    let Some(dir) = data_dir() else { return Orders::open(None); };
    std::fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
    Orders::open(Some(&dir.join("orders.sqlite3")))
}

fn action(label: impl Into<SharedString>, primary: bool, on_press: impl Fn() + 'static) -> impl IntoElement {
    button().min_h(px(44.)).px(px(14.)).py(px(8.)).rounded(px(9.))
        .bg(move || if primary { theme().primary } else { theme().muted })
        .active(|s| s.opacity(0.7)).on_press(on_press)
        .child(text(label.into()).text_color(move || if primary { theme().primary_foreground } else { theme().foreground }))
}

fn field(id: &'static str, label: &'static str, value: Signal<String>) -> impl IntoElement {
    view().gap(px(5.)).child(text(label).text_size(px(14.)))
        .child(input().test_id(id).value(move || value.get()).placeholder(label).on_change(move |s: &str| value.set(s.to_owned()))
             .text_size(px(16.)).min_h(px(44.)).px(px(10.)).rounded(px(8.)).bg(move || theme().muted))
}

fn load(db: Stored<Orders>, rows: Signal<Vec<Order>>, error: Signal<String>) {
    match db.with(|db| db.list()) {
        Ok(items) => rows.set(items),
        Err(e) => error.set(format!("Không đọc được đơn: {e}")),
    }
}

#[component]
pub fn App() -> impl IntoElement {
    app_window().id("main").content(|| match open_local() {
        Ok(db) => pos::front(stored(db)),
        Err(e) => view().p_safe_area().p(px(18.)).child(text(format!("Không mở được SQLite: {e}"))).into_element(),
    })
}

fn workspace(db: Stored<Orders>) -> AnyElement {
    let rows = signal(Vec::<Order>::new());
    let screen = signal(Screen::List);
    let filter = signal(None::<Status>);
    let error = signal(String::new());
    let customer = signal(String::new());
    let item = signal(String::new());
    let quantity = signal(String::from("1"));
    let price = signal(String::new());
    let selected_status = signal(Status::New);
    let is_temporary = data_dir().is_none();
    load(db, rows, error);

    let open_form = move |order: Option<Order>| {
        let d = order.as_ref().map(Draft::from).unwrap_or_else(|| Draft { quantity: "1".into(), ..Draft::default() });
        customer.set(d.customer); item.set(d.item); quantity.set(d.quantity); price.set(d.unit_price);
        selected_status.set(order.as_ref().map(|o| o.status).unwrap_or(Status::New));
        error.set(String::new());
        screen.set(Screen::Edit(order.map(|o| o.id)));
    };

    view().flex_1().p_safe_area().bg(move || theme().background).text_color(move || theme().foreground)
        .child(scroll().flex_1().child(
            view().w_full().max_w(px(760.)).self_center().p(px(18.)).gap(px(14.))
                .child(text("QUẢN LÝ BÁN HÀNG").text_size(px(12.)).text_color(move || theme().muted_foreground))
                .child(text("Đơn hàng").text_size(px(30.)))
                .child(text(if is_temporary { "SQLite tạm thời · bản kiểm thử" } else { "SQLite · Lưu trên thiết bị này" }).text_size(px(13.)))
                .child(when(move || !error.get().is_empty(), move || text(move || error.get()).text_size(px(14.))))
                .child(dynamic(move || match screen.get() {
                    Screen::List => view().gap(px(12.))
                        .child(action("Tạo đơn", true, move || open_form(None)))
                        .child(view().flex_row().flex_wrap().gap(px(6.))
                            .child(action("Tất cả", filter.get().is_none(), move || filter.set(None)))
                            .child(Status::ALL.into_iter().map(|status| {
                                action(status.label(), filter.get() == Some(status), move || filter.set(Some(status)))
                            })))
                        .child(dynamic(move || {
                            let orders = rows.get().into_iter().filter(|o| filter.get().is_none_or(|s| s == o.status)).collect::<Vec<_>>();
                            if orders.is_empty() { return view().py(px(20.)).child(text("Không có đơn hàng.")).into_element(); }
                            view().gap(px(8.)).child(orders.into_iter().map(|o| {
                                let summary = if o.payment.is_some() { format!("{}  ·  {}", o.item, dong(o.unit_price)) } else { format!("{} × {}  ·  {}", o.item, o.quantity, dong(o.unit_price * o.quantity)) };
                                let number = format!("#{:04}  {}", o.id, o.customer);
                                view().rounded(px(12.)).p(px(14.)).gap(px(6.)).bg(move || theme().muted)
                                    .child(text(number).text_size(px(18.)))
                                    .child(text(summary))
                                    .child(text(format!("Trạng thái: {}", o.status.label())))
                                    .child(o.payment.map(|p| text(p.label())))
                                    .child((o.payment.is_none()).then(|| action("Sửa đơn", true, move || open_form(Some(o.clone())))))
                            })).into_element()
                        })).into_element(),
                    Screen::Edit(id) => view().gap(px(12.))
                        .child(text(if id.is_some() { "Sửa đơn hàng" } else { "Đơn hàng mới" }).text_size(px(21.)))
                        .child(field("customer", "Tên khách hàng", customer))
                        .child(field("item", "Mặt hàng", item))
                        .child(field("quantity", "Số lượng", quantity))
                        .child(field("price", "Đơn giá (VND)", price))
                        .child(id.map(|_| view().gap(px(6.)).child(text("Trạng thái"))
                            .child(dynamic(move || view().flex_row().flex_wrap().gap(px(6.)).child(
                                Status::ALL.into_iter().map(|s| action(s.label(), selected_status.get() == s, move || selected_status.set(s)))
                            )))))
                        .child(action("Lưu đơn", true, move || {
                            let d = Draft { customer: customer.get(), item: item.get(), quantity: quantity.get(), unit_price: price.get() };
                            let result = db.with(|db| db.save_with_status(id, &d, selected_status.get()));
                            match result {
                                Ok(_) => { error.set(String::new()); load(db, rows, error); filter.set(None); screen.set(Screen::List); },
                                Err(e) => error.set(e),
                            }
                        }))
                        .child(action("Quay lại", false, move || { error.set(String::new()); screen.set(Screen::List); })).into_element(),
                })),
        )).into_element()
}
