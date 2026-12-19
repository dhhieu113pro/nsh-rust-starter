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
    let shop=db.with(|d|d.shop(&s.get())).unwrap_or_default();
    let store_name=signal(shop.name);let phone=signal(shop.phone);
    let field=|id:&str, hint:&str,value:Signal<String>|
        input().test_id(id).placeholder(hint.to_string()).value(move||value.get())
            .on_change(move|v:&str|value.set(v.to_string())).min_h(px(44.)).px(px(10.)).rounded(px(10.))
            .bg(rgb(WHITE)).text_color(rgb(NAVY));
    view().gap(px(9.)).child(label("Thông tin trên phiếu",20.))
        .child(field("shop-name","Tên cửa hàng",store_name))
        .child(field("shop-phone","Số điện thoại cửa hàng",phone))
        .child(choice("shop-save","Lưu thông tin cửa hàng",true,move||{
            status.set(match db.with(|d|d.set_shop(&s.get(),&store_name.get(),&phone.get())){
                Ok(())=>"Đã lưu thông tin cửa hàng.".into(),Err(e)=>e});
        }))
        .child(text(move||status.get()).text_size(px(13.)))
        .child(label("Máy in hóa đơn · 58 mm",20.))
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
        .into_element()
}

#[derive(Clone, Copy)]
pub struct PrintState { pub busy:Signal<bool>, pub message:Signal<String>, feedback:Stored<Option<Spawned<()>>>, owner:Owner }

impl PrintState {
    pub fn new()->Self { Self {busy:signal(false),message:signal(String::new()),feedback:stored(None),owner:Owner::current()} }

    pub fn send(self, db:Stored<Orders>, s:Stored<Session>, slip:Slip) {
        if self.busy.get(){return;}
        let target=match db.with(|d|d.printer(&s.get())) {
            Ok(p)=>p,Err(e)=>{self.message.set(e);return;}
        };
        let Some(address)=target else {
            // Simulation exercises the same raster encoder without I/O or navigating.
            let _mock_job=slip.escpos();
            self.message.set(if slip.title=="PHIẾU TẠM TÍNH" {"Đã in mô phỏng phiếu tạm tính."}
                else {"Đã in mô phỏng phiếu đã thanh toán."}.into());
            return;
        };
        self.busy.set(true);
        self.message.set("Đang gửi tới máy in…".into());
        let job=blocking(move||printing::transmit(address,&slip.escpos()));
        let (message,busy)=(self.message,self.busy);
        // Keep UI feedback under the POS, not under the button or its reactively replaced section.
        let feedback=self.owner.run(||spawn(async move {
            message.set(match job.await {
                Ok(Ok(()))=>"Đã gửi lệnh. Kiểm tra bản in tại máy.".into(),
                Ok(Err(e))=>e,Err(_)=>"Không thể tạo lệnh in.".into(),
            });
            busy.set(false);
        }));
        self.feedback.replace(Some(feedback));
    }
}

/// Read-only preview. No command is sent by opening, changing or closing it.
pub fn preview(selected:Signal<Option<Slip>>,slip:Slip)->AnyElement {
    let raster=signal(false);
    let title=slip.title;
    let paper=stored(slip);
    view().flex_1().min_h(px(0.)).gap(px(8.)).bg(rgb(BG)).p(px(9.))
        .child(view().flex_row().justify_between().items_center().child(label(title,18.))
            .child(choice("close-print-preview","Đóng",false,move||selected.set(None))))
        .child(text("Xem trước · 58 mm").text_size(px(13.)))
        .child(scroll().flex_1().child(dynamic(move|| {
            if raster.get(){
                view().w(px(240.)).self_center().bg(rgb(WHITE)).shadow_sm().child(
                    paper.with(|p|p.simulated_strips()).into_iter().map(|(markup,h)|
                        svg(ImageSrc::svg_markup(&markup)).w(px(240.)).h(px(h as f32*0.625)).object_fit(ResizeMode::Contain)
                    )).into_element()
            } else {
                view().w_full().max_w(px(250.)).self_center().p(px(12.)).gap(px(2.)).bg(rgb(WHITE)).shadow_sm().child(
                    paper.with(|p|p.lines.clone()).into_iter().map(|l|text(if l.is_empty(){" ".into()}else{l})
                        .font_family("monospace").text_size(px(12.)).text_color(rgb(NAVY)))).into_element()
            }
        })))
        .child(dynamic(move||choice("bitmap-preview",if raster.get(){"Xem chữ"}else{"Xem mẫu giấy in"},false,move||raster.set(!raster.get()))))
        .into_element()
}
