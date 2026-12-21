mod auth;
#[cfg(target_arch = "wasm32")]
mod browser_storage;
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
mod tab_bar;
mod shops;
mod personal;
mod pos;
mod printing;
mod print_ui;

use nsh_core::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use {nsh_core::element::desktop::window as app_window, orders::Orders};

#[native_module("vie-pos/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[cfg(not(target_arch = "wasm32"))]
fn open_local() -> Result<Orders, String> {
    let Some(dir) = data_dir() else { return Orders::open(None); };
    std::fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
    Orders::open(Some(&dir.join("orders.sqlite3")))
}

#[cfg(any(target_os = "windows", test))]
fn launch_size(width: f32, height: f32) -> (f32, f32) {
    // NSH reports work-area points, already adjusted for display scaling.
    ((width * 0.90).min(1280.).round(), (height * 0.90).min(900.).round())
}

#[cfg(test)]
#[test]
fn windows_launch_size_fits_portrait_laptop_and_large_displays() {
    assert_eq!(launch_size(768., 1024.), (691., 900.));
    assert_eq!(launch_size(1366., 728.), (1229., 655.));
    assert_eq!(launch_size(2560., 1400.), (1280., 900.));
}

/// The native Vie POS window.
#[cfg(not(target_arch = "wasm32"))]
#[component]
pub fn App() -> impl IntoElement {
    let window = app_window().id("main").title("Vie POS".to_owned());
    #[cfg(target_os = "windows")]
    let window = {
        let screens = nsh_core::element::desktop::displays();
        let (width, height) = screens.iter().find(|d| d.primary).or(screens.first())
            .map(|d| d.visible_bounds.size)
            .filter(|s| s.width.0 > 0. && s.height.0 > 0.)
            .map(|s| launch_size(s.width.0, s.height.0))
            .unwrap_or((1100., 740.));
        use nsh_core::desktop::{TitleBarControls, TitleBarOptions, TitleBarStyle, WindowAttributes};
        let mut bar = TitleBarOptions::default();
        bar.style = TitleBarStyle::Hidden;
        bar.controls = TitleBarControls::App;
        let mut attrs = WindowAttributes::default();
        attrs.title_bar = Some(bar);
        window.attributes(attrs).default_size(size(px(width), px(height)))
            .default_position(nsh_core::desktop::WindowPosition::Center)
    };
    window.content(|| {
        let content = match open_local() {
            Ok(db) => portal::root(stored(db)),
            Err(e) => view().p_safe_area().p(px(18.))
                .child(text(format!("Không mở được SQLite: {e}"))).into_element(),
        };
        #[cfg(target_os = "windows")]
        let content = portal::windows_frame(content);
        content
    })
}

// The browser mounts the same Native Shell register without a desktop window.
#[cfg(target_arch = "wasm32")]
#[component]
pub fn App() -> impl IntoElement {
    browser_storage::mount()
}


// SQLite integers are always signed 64-bit, whereas usize follows the target.
fn sql_usize(row: &rusqlite::Row<'_>, column: usize) -> rusqlite::Result<usize> {
    let value: i64 = row.get(column)?;
    usize::try_from(value).map_err(|_| rusqlite::Error::IntegralValueOutOfRange(column, value))
}

// Native SQLite already commits writes to disk. The browser acknowledges an
// operation only after it checkpoints the same SQLite database locally.
fn durable_write<T>(db: &mut orders::Orders, operation: impl FnOnce(&mut orders::Orders) -> Result<T,String>) -> Result<T,String> {
    #[cfg(target_arch = "wasm32")]
    { browser_storage::write(db, operation) }
    #[cfg(not(target_arch = "wasm32"))]
    { operation(db) }
}
