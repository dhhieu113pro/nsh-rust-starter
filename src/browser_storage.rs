// A single local browser demo uses the same SQLite schema as the native app.
// No legacy keys, service-worker caches or server records are cleared here.
use crate::{auth::{Role, Session}, orders::Orders};
use base64::{Engine, engine::general_purpose::STANDARD};
use js_sys::{Function, Object, Promise, Reflect};
use nsh_core::prelude::*;
use rusqlite::{MAIN_DB, ffi, serialize::OwnedData};
use std::{cell::Cell, ptr::NonNull};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};

const KEY: &str = "vie-pos:nsh:sqlite:v1";
const MAX_IMAGE: usize = 2 * 1024 * 1024;
const UNAVAILABLE: &str = "Không lưu được trên trình duyệt. Bản đã lưu trước đó không bị ghi đè. Tải lại để mở lại bản đã lưu.";
const BUSY: &str = "Vie POS đang mở ở thẻ khác. Hãy đóng thẻ đó rồi tải lại.";
const CORRUPT: &str = "Không đọc được dữ liệu Vie POS đã lưu. Dữ liệu cũ chưa bị thay thế.";

thread_local! { static FAULT: Cell<Option<Signal<Option<String>>>> = const { Cell::new(None) }; }

fn prop(object: &JsValue, key: &str) -> Result<JsValue, JsValue> {
    Reflect::get(object, &JsValue::from_str(key))
}
fn method(object: &JsValue, key: &str) -> Result<Function, JsValue> {
    prop(object, key)?.dyn_into()
}

fn storage() -> Result<JsValue, String> {
    prop(&js_sys::global(), "localStorage").ok().filter(|o| o.is_object())
        .ok_or_else(|| UNAVAILABLE.into())
}

pub fn open() -> Result<(Orders, Session), String> {
    let storage = storage()?;
    let value = method(&storage, "getItem").and_then(|f| f.call1(&storage, &KEY.into()))
        .map_err(|_| UNAVAILABLE)?;
    if value.is_null() {
        let (db, session) = crate::personal::demo("Mây Coffee", 0)?;
        checkpoint(&db)?;
        return Ok((db, session));
    }
    let encoded = value.as_string().ok_or(CORRUPT)?;
    if encoded.len() > MAX_IMAGE.div_ceil(3) * 4 { return Err(CORRUPT.into()); }
    let image = STANDARD.decode(encoded).map_err(|_| CORRUPT)?;
    if image.len() > MAX_IMAGE || !image.starts_with(b"SQLite format 3\0") {
        return Err(CORRUPT.into());
    }
    let mut db = Orders::open(None)?;
    db.0.deserialize_read_exact(MAIN_DB, image.as_slice(), image.len(), false)
        .map_err(|_| CORRUPT)?;
    let check: String = db.0.query_row("PRAGMA quick_check(1)", [], |r|r.get(0)).map_err(|_| CORRUPT)?;
    if check != "ok" { return Err(CORRUPT.into()); }
    let session = db.login(1, Role::Manager, "000000").map_err(|_| CORRUPT)?;
    Ok((db, session))
}

pub fn checkpoint(db: &Orders) -> Result<(), String> {
    if !db.0.is_autocommit() { return Err(UNAVAILABLE.into()); }
    let mut len = 0i64;
    // Flags=0 asks SQLite for its own allocated copy; OwnedData frees it.
    let ptr = unsafe { ffi::sqlite3_serialize(db.0.handle(), c"main".as_ptr(), &mut len, 0) };
    let ptr = NonNull::new(ptr).ok_or(UNAVAILABLE)?;
    let size = usize::try_from(len).unwrap_or_default();
    let image = unsafe { OwnedData::from_raw_nonnull(ptr, size) };
    if size == 0 || size > MAX_IMAGE { return Err(UNAVAILABLE.into()); }
    let storage = storage()?;
    // Keep the previous checkpoint if this single atomic setItem throws.
    method(&storage, "setItem").and_then(|f| f.call2(&storage, &KEY.into(), &STANDARD.encode(&*image).into()))
        .map_err(|_| UNAVAILABLE)?;
    Ok(())
}

pub fn write<T>(db: &mut Orders, operation: impl FnOnce(&mut Orders) -> Result<T, String>) -> Result<T, String> {
    if FAULT.with(|f| f.get().is_some_and(|s|s.get_untracked().is_some())) {
        return Err(UNAVAILABLE.into());
    }
    let value = operation(db)?;
    if let Err(error) = checkpoint(db) {
        // A failed checkpoint invalidates this in-memory session. Don't show
        // a successful receipt or let another operation build on it.
        FAULT.with(|f| { if let Some(state) = f.get() { state.set(Some(error.clone())); } });
        return Err(error);
    }
    Ok(value)
}

#[derive(Clone, PartialEq)]
enum State { Waiting, Ready, Blocked(String) }

pub fn mount() -> AnyElement {
    let status = signal(State::Waiting);
    let fault = signal(None::<String>);
    FAULT.with(|f| f.set(Some(fault)));
    // The browser holds an exclusive lock until this tab closes. Never fall
    // back to an uncoordinated localStorage writer.
    let lock = (|| {
        let navigator = prop(&js_sys::global(), "navigator")?;
        let locks = prop(&navigator, "locks")?;
        let request = method(&locks, "request")?;
        let options = Object::new();
        Reflect::set(&options, &"ifAvailable".into(), &true.into())?;
        let callback = Closure::once_into_js(move |lock: JsValue| -> JsValue {
            if lock.is_null() {
                status.set(State::Blocked(BUSY.into()));
                return JsValue::UNDEFINED;
            }
            status.set(State::Ready);
            Promise::new(&mut |_, _| {}).into()
        });
        let result: Promise = request.call3(&locks, &KEY.into(), &options, &callback)?.dyn_into()?;
        let on_error = Closure::once(move |_: JsValue| { status.set(State::Blocked(UNAVAILABLE.into())); });
        let _ = result.catch(&on_error);
        on_error.forget();
        Ok::<(), JsValue>(())
    })();
    if lock.is_err() { status.set(State::Blocked(UNAVAILABLE.into())); }
    dynamic(move || if let Some(message) = fault.get() {
        banner(message)
    } else { match status.get() {
        State::Waiting => banner("Đang mở dữ liệu Vie POS…".into()),
        State::Blocked(message) => banner(message),
        State::Ready => crate::portal::browser_demo(),
    } }).into_element()
}

fn banner(message: String) -> AnyElement {
    view().p(px(18.)).child(text(message)).into_element()
}
