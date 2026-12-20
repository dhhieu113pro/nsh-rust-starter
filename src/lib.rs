mod auth;
mod catalog;
mod catalog_ui;
mod customize;
mod dashboard;
mod dashboard_ui;
mod discount;
mod held;
mod icons;
mod menu;
mod money;
mod orders;
mod operations;
mod portal;
mod theme;
mod shops;
mod personal;
mod pos;
mod printing;
mod print_ui;

use nsh_core::{element::desktop::window as app_window, prelude::*};
use orders::Orders;

#[native_module("vie-pos/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

fn open_local() -> Result<Orders, String> {
    let Some(dir) = data_dir() else { return Orders::open(None); };
    std::fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
    Orders::open(Some(&dir.join("orders.sqlite3")))
}

/// The native Vie POS window.
#[component]
pub fn App() -> impl IntoElement {
    app_window().id("main").title("Vie POS".to_owned()).content(|| match open_local() {
        Ok(db) => portal::root(stored(db)),
        Err(e) => view().p_safe_area().p(px(18.)).child(text(format!("Không mở được SQLite: {e}"))).into_element(),
    })
}
