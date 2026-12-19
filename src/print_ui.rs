use nsh_base::{button, input};
use nsh_core::{element::ImageSrc, prelude::*};

use crate::{auth::Session, orders::Orders, printing::{self,Slip}};

const BLUE:u32=0x246bdf;
const NAVY:u32=0x13253c;
const BG:u32=0xeaf3fa;
const WHITE:u32=0xffffff;

fn label(value:impl Into<SharedString>, size:f32)->impl IntoElement {
    text(value.into()).text_size(px(size)).text_color(rgb(NAVY))
}
fn choice(id:&str,t:&str,primary:bool,action:impl Fn()+'static)->impl IntoElement {
    button().test_id(id).min_h(px(44.)).rounded(px(12.)).px(px(12.)).py(px(6.))
        .bg(rgb(if primary{BLUE}else{WHITE})).on_press(action)
        .child(text(t.to_string()).text_size(px(14.)).font_weight(FontWeight::BOLD).text_color(rgb(if primary{WHITE}else{NAVY})))
}

pub fn settings(db:Stored<Orders>,s:Stored<Session>)->AnyElement{
    let existing=db.with(|d|d.printer(&s.get()));
    let (initial,msg) = match existing { Ok(value) => (value,String::new()), Err(e)=>(None,e) };
    let ip=signal(initial.map(|a|a.ip().to_string()).unwrap_or_default());
    let port=signal(initial.map(|a|a.port().to_string()).unwrap_or("9100".into()));
    let status=signal(msg);
    let field=|id:&str, hint:&str,value:Signal<String>|
        input().test_id(id).placeholder(hint.to_string()).value(move||value.get())
            .on_change(move|v:&str|value.set(v.to_string())).min_h(px(44.)).px(px(10.)).rounded(px(10.))
            .bg(rgb(WHITE)).text_color(rgb(NAVY));
    view().gap(px(9.)).child(label("Máy in hóa đơn · 58 mm",20.))
        .child(label("Mặc định mô phỏng. Chỉ gửi khi nhân viên mở phiếu và bấm in. Không tự in lúc thanh toán.",13.))
        .child(label("Tùy chọn: máy in nhiệt ESC/POS trên cùng mạng Wi-Fi hoặc LAN.",13.))
        .child(field("printer-ip","Địa chỉ IP, ví dụ 192.168.1.100",ip))
        .child(field("printer-port","Cổng TCP (thường là 9100)",port))
        .child(choice("printer-save","Lưu máy in LAN",true,move||{
            status.set(match printing::endpoint(&ip.get(),&port.get()).and_then(|a|db.with(|d|d.set_printer(&s.get(),Some(a)))){
                Ok(())=>"Đã bật máy in LAN.".into(),Err(e)=>e});
        }))
        .child(choice("printer-reset","Dùng mô phỏng",false,move||{
            status.set(match db.with(|d|d.set_printer(&s.get(),None)){
                Ok(())=>{ip.set(String::new());port.set("9100".into());"Đang dùng mô phỏng.".into()},Err(e)=>e});
        }))
        .child(text(move||status.get()).text_size(px(13.))).into_element()
}

/// Separate preview/confirmation means opening a slip never causes output.
pub fn preview(db:Stored<Orders>,s:Stored<Session>,selected:Signal<Option<Slip>>,slip:Slip)->AnyElement {
    let printer=db.with(|d|d.printer(&s.get()));
    let status=signal(String::new());let busy=signal(false);let simulated=signal(false);
    let title=slip.title;
    let printed=stored(slip.clone());
    let paper=stored(slip.lines.clone());
    let print_btn=match printer {
        Ok(target)=>choice("confirm-print",if target.is_some(){"Gửi máy in LAN"}else{"In mô phỏng"},true,move||{
            if busy.get(){return;}
            if target.is_none(){
                // Exercise exactly the same serializer as the LAN path.
                let _bytes=slip.escpos();
                simulated.set(true);
                status.set("Đã in mô phỏng · không gửi máy in thật.".into());
                return;
            }
            busy.set(true);
            status.set("Đang gửi tới máy in…".into());
            let content=slip.clone();
            let target=target.unwrap();
            let _job=spawn(async move {
                let result=blocking(move||printing::transmit(target,&content.escpos())).await;
                status.set(match result {Ok(Ok(()))=>"Đã gửi lệnh. Kiểm tra bản in tại máy.".into(),Ok(Err(e))=>e,
                    Err(_)=>"Không thể gửi lệnh in.".into()});
                busy.set(false);
            });
        }).into_element(),
        Err(e)=>label(e,13.).into_element(),
    };
    view().flex_1().min_h(px(0.)).gap(px(8.)).bg(rgb(BG)).p(px(9.))
        .child(view().flex_row().justify_between().items_center().child(label(title,18.))
            .child(button().test_id("close-print-preview").min_h(px(44.)).px(px(10.)).disabled(move||busy.get())
                .child(label("Đóng",14.)).on_press(move||{selected.set(None);})))
        .child(text(move||if simulated.get(){"Bản in mô phỏng · 58 mm"}else{"Xem trước · 58 mm"}).text_size(px(13.)))
         .child(scroll().flex_1().child(dynamic(move||{
            if simulated.get(){
                view().w(px(240.)).self_center().bg(rgb(WHITE)).shadow_sm().child(
                    printed.with(|p|p.simulated_strips()).into_iter().map(|(markup,h)|
                        svg(ImageSrc::svg_markup(&markup)).w(px(240.)).h(px(h as f32*0.625)).object_fit(ResizeMode::Contain)
                    )).into_element()
            } else {
                view().w_full().max_w(px(250.)).self_center().p(px(12.)).gap(px(2.)).bg(rgb(WHITE)).shadow_sm().child(
                    paper.get().into_iter().map(|line|text(if line.is_empty(){" ".into()}else{line})
                        .font_family("monospace").text_size(px(12.)).text_color(rgb(NAVY)))).into_element()
            }
        })))
        .child(text(move||status.get()).text_size(px(13.)))
        .child(print_btn).into_element()
}
