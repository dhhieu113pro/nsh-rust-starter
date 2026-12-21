use crate::{icons::Icon, orders::Orders};
use nsh_base::button;
use nsh_core::prelude::*;

#[derive(Clone, Copy)]
struct Theme {
    db: Stored<Orders>,
    dark: Signal<bool>,
    error: Signal<bool>,
}
pub fn install(db: Stored<Orders>) {
    let dark=db.with(|d|{
        d.0.execute_batch("CREATE TABLE IF NOT EXISTS appearance(id INTEGER PRIMARY KEY CHECK(id=1),dark INTEGER NOT NULL);
            INSERT OR IGNORE INTO appearance VALUES(1,0);")?;
        d.0.query_row("SELECT dark FROM appearance WHERE id=1",[],|r|r.get::<_,bool>(0))
    });
    provide_context(Theme {
        db,
        dark: signal(dark.unwrap_or(false)),
        error: signal(false),
    });
}
fn current() -> Option<Signal<bool>> {
    use_context::<Theme>().map(|t| t.dark)
}

fn ink(c: u32) -> u32 {
    match c {
        0x112337 | 0x122840 | 0x13253c | 0x172536 => 0xf0f5fc,
        0x526172 | 0x52677d | 0x536c82 | 0x58748d => 0xb2c4d9,
        0x097756 | 0x128458 | 0x33a878 => 0x63e4b7,
        0x1955ac | 0x2269de | 0x246bdf | 0x2667cc => 0x8ec0ff,
        0xa92222 | 0xb42a29 | 0xb34332 | 0xb34223 => 0xff9b9b,
        0xb04425 | 0x963b17 | 0xc05e17 => 0xffb785,
        0x7053b7 | 0x744acf => 0xc2abff,
        0x176e83 => 0x65d8df,
        0xe1ebf4 | 0xcad6e3 => 0x35475f,
        _ => c,
    }
}
fn fill(c: u32) -> u32 {
    match c {
        0xfdfefe => 0x292f38,
        0xe0f4ec => 0x48505a,
        0xe1ebf4 => 0x424b57,
        0xeaf2f8 | 0xeaf3fa => 0x0e1929,
        0xf8fcff => 0x121f32,
        0xffffff => 0x1c2c41,
        0xe9faf2 | 0xe3f7ef => 0x103f36,
        0xf1f7fb | 0xf5f8fc => 0x24364c,
        0xdceaff | 0xe0edff => 0x203f65,
        0xffebe6 | 0xffeded => 0x52252d,
        0xffd467 => 0x815300,
        0x122840 | 0x13253c => 0x182f4b,
        0xcad6e3 => 0x496078,
        _ => c,
    }
}
pub fn surface(c: u32) -> impl Fn() -> AdaptiveColor {
    let mode = current();
    move || {
        rgb(if mode.is_some_and(|m| m.get()) {
            fill(c)
        } else {
            c
        })
        .into()
    }
}
pub fn foreground(c: u32) -> impl Fn() -> AdaptiveColor {
    let mode = current();
    move || {
        rgb(if mode.is_some_and(|m| m.get()) {
            ink(c)
        } else {
            c
        })
        .into()
    }
}
pub fn hint(c: u32) -> impl Fn() -> Hsla {
    let mode = current();
    move || {
        rgb(if mode.is_some_and(|m| m.get()) {
            0x9baec5
        } else {
            c
        })
        .into()
    }
}
pub fn icon(c: u32) -> impl Fn() -> u32 {
    let mode = current();
    move || {
        if mode.is_some_and(|m| m.get()) {
            ink(c)
        } else {
            c
        }
    }
}

pub fn toggle(compact: bool) -> AnyElement {
    let t = use_context::<Theme>().expect("app theme");
    dynamic(move || {
        let dark = t.dark.get();
        let title = if dark {
            "Chuyển sang giao diện sáng"
        } else {
            "Chuyển sang giao diện tối"
        };
        let fg = 0x13253c;
        let content =
            view()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(px(9.))
                .child(if dark { Icon::Sun } else { Icon::Moon }.draw(fg, 21.))
                .child((!compact).then(|| {
                    view().flex_1().child(
                        text("Giao diện")
                            .text_size(px(15.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(foreground(fg)),
                    )
                }))
                .child((!compact).then(|| {
                    text(if dark { "Tối" } else { "Sáng" }).text_color(foreground(0x128458))
                }))
                .child(
                    t.error
                        .get()
                        .then(|| text("Không lưu được").text_color(foreground(0xb42a29))),
                );
        let b = button()
            .test_id("theme-toggle")
            .accessibility_label(Some(title.into()))
            .min_h(px(44.))
            .rounded(px(13.))
            .bg(surface(0xffffff))
            .justify_center()
            .on_press(move || {
                let saved = t.db.with(|d| {
                    crate::durable_write(d, |d| d.0.execute("UPDATE appearance SET dark=?1 WHERE id=1", [!dark]).map_err(|e|e.to_string()))
                });
                t.error.set(!matches!(saved, Ok(1)));
                if matches!(saved, Ok(1)) { t.dark.set(!dark); }
            });
        let b = if compact {
            b.w(px(44.)).items_center()
        } else {
            b.p(px(14.))
        };
        b.child(content)
    })
}
