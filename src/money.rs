use crate::orders::dong;
use nsh_base::{button, input};
use nsh_core::prelude::*;

// All signals and database fields store whole đồng. Only the editor changes units.
fn display(raw: &str, thousands: bool) -> String {
    let Ok(n) = raw.parse::<i64>() else { return String::new() };
    dong(if thousands { n / 1000 } else { n }).trim_end_matches(" ₫").into()
}

fn parse_edit(s: &str, thousands: bool, previous: &str) -> Option<String> {
    if s.is_empty() { return Some(String::new()); }
    if !s.bytes().all(|c| c.is_ascii_digit() || c == b'.') { return None; }
    let digits = s.replace('.', "");
    let n = digits.parse::<i64>().ok()?;
    // An existing grouping dot may move as the user adds or removes a digit.
    if s.contains('.') && s != display(&digits, false)
        && (s.matches('.').count() > previous.matches('.').count() || s.len().abs_diff(previous.len()) != 1)
    { return None; }
    let full = n.checked_mul(if thousands { 1000 } else { 1 })?;
    (full <= 100_000_000_000).then(||full.to_string())
}

pub fn field(id: &str, value: Signal<String>, hint: &'static str) -> View {
    let thousands = signal(value.get_untracked().parse::<i64>().map_or(true, |n| n % 1000 == 0));
    let warning = signal(false);
    view().min_w(px(0.)).gap(px(2.)).child(
        view().flex_row().items_center().rounded(px(10.)).bg(crate::theme::surface(0xeaf3fa))
            .child(input().text_color(crate::theme::foreground(0x13253c)).placeholder_color(crate::theme::hint(0x52677d)).test_id(id).keyboard_type(KeyboardType::Number)
                .flex_1().min_w(px(0.)).min_h(px(44.)).px(px(7.)).text_size(px(15.))
                .text_color(crate::theme::foreground(0x13253c)).bg(crate::theme::surface(0xeaf3fa)).placeholder(hint)
                .value(move||display(&value.get(),thousands.get()))
                .on_change(move|s:&str|{
                    let raw=value.get();
                    let unit=thousands.get();
                    let next=parse_edit(s,unit,&display(&raw,unit));
                    warning.set(next.is_none());
                    value.set(next.unwrap_or(raw));
                }))
            .child(button().test_id(&format!("{id}-unit")).min_h(px(44.)).min_w(px(44.))
                .rounded(px(9.)).px(px(5.)).bg(crate::theme::surface(0xdceaff)).items_center().justify_center()
                .accessibility_label(Some("Đổi giữa nghìn đồng và đồng".into()))
                .on_press(move||{
                    if !thousands.get() && value.get().parse::<i64>().is_ok_and(|v|v%1000!=0) {
                        return;
                    }
                    warning.set(false);
                    thousands.update(|v|*v=!*v);
                })
                .child(text(move||if thousands.get(){".000 ₫"}else{"₫"})
                    .font_weight(FontWeight::BOLD).text_size(px(12.)).text_color(crate::theme::foreground(0x1955ac)))))
        .child(when(move||warning.get(),||text("Chỉ nhập số trong giới hạn.").text_size(px(11.)).text_color(crate::theme::foreground(0xb42a29))))
}

pub fn labeled(id:&str, title:&'static str, value:Signal<String>) -> View {
    view().min_w(px(0.)).gap(px(3.))
        .child(text(title).text_size(px(12.)).text_color(crate::theme::foreground(0x52677d)))
        .child(field(id,value,"0"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_and_thousand_entry_preserve_whole_dong() {
        assert_eq!(parse_edit("12",true,"").as_deref(),Some("12000"));
        assert_eq!(display("1234000",true),"1.234");
        assert_eq!(parse_edit("1.2345",true,"1.234").as_deref(),Some("12345000"));
        assert_eq!(display("31200",false),"31.200");
        assert_eq!(parse_edit("31.200",false,"").as_deref(),Some("31200"));
        for bad in ["-5","12abc","1.5","5,2"," 4","100000001","999999999999999999999"] {
            assert_eq!(parse_edit(bad,true,""),None);
        }
    }
}
