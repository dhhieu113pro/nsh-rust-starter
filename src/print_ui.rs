use nsh_base::{button, input};
use nsh_core::{element::ImageSrc, prelude::*};

use crate::{auth::Session, orders::Orders, printing::{self,Slip}};

const BLUE:u32=0x246bdf;
const NAVY:u32=0x13253c;
const BG:u32=0xeaf3fa;
const WHITE:u32=0xffffff;

fn label(value:impl Into<SharedString>, size:f32)->impl IntoElement {
    text(value.into()).text_size(px(size)).text_color(crate::theme::foreground(NAVY))
}
fn choice(id:&str,t:&str,primary:bool,action:impl Fn()+'static)->impl IntoElement {
    button().test_id(id).accessibility_label(Some(t.to_owned().into())).min_h(px(44.)).rounded(px(12.)).px(px(12.)).py(px(6.)).items_center().justify_center()
        .bg(crate::theme::surface(if primary{BLUE}else{WHITE})).on_press(action)
        .child(crate::icons::content(id,t.to_owned().into(),if primary{WHITE}else{NAVY},14.))
}

fn field(id:&str, hint:&str,value:Signal<String>)->impl IntoElement {
    input().text_color(crate::theme::foreground(0x13253c)).placeholder_color(crate::theme::hint(0x52677d)).test_id(id).placeholder(hint.to_string()).value(move||value.get())
            .on_change(move|v:&str|value.set(v.to_string())).min_h(px(44.)).px(px(10.)).rounded(px(10.))
            .bg(crate::theme::surface(WHITE)).text_color(crate::theme::foreground(NAVY))
}

pub fn shop_info(db:Stored<Orders>,s:Stored<Session>,saved_name:Signal<String>)->AnyElement{
    let status=signal(String::new());
    let shop=db.with(|d|d.shop(&s.get())).unwrap_or_default();
    let store_name=signal(shop.name);let phone=signal(shop.phone);
    view().gap(px(9.)).child(label("Thông tin trên phiếu",20.))
        .child(field("shop-name","Tên cửa hàng",store_name))
        .child(field("shop-phone","Số điện thoại cửa hàng",phone))
        .child(choice("shop-save","Lưu thông tin cửa hàng",true,move||{
            status.set(match db.with(|d|crate::durable_write(d,|d|d.set_shop(&s.get(),&store_name.get(),&phone.get()))){
                Ok(())=>{saved_name.set(store_name.get().trim().to_owned());"Đã lưu thông tin cửa hàng.".into()},Err(e)=>e});
        }))
        .child(text(move||status.get()).text_size(px(13.)))
        .into_element()
}

pub fn printer_settings(target:crate::shops::ShopSettings)->AnyElement{
    let existing=target.with(|d,s|d.printer(s));
    let (initial,msg) = match existing { Ok(value) => (value,String::new()), Err(e)=>(None,e) };
    let ip=signal(initial.map(|a|a.ip().to_string()).unwrap_or_default());
    let port=signal(initial.map(|a|a.port().to_string()).unwrap_or("9100".into()));
    let status=signal(msg);
    view().gap(px(9.))
        .child(label("Máy in hóa đơn · 58 mm",20.))
        .child(label("Mặc định mô phỏng. Chỉ gửi khi nhân viên mở phiếu và bấm in. Không tự in lúc thanh toán.",13.))
        .child(label("Tùy chọn: máy in nhiệt ESC/POS trên cùng mạng Wi-Fi hoặc LAN.",13.))
        .child(field("printer-ip","Địa chỉ IP, ví dụ 192.168.1.100",ip))
        .child(field("printer-port","Cổng TCP (thường là 9100)",port))
        .child(choice("printer-save","Lưu máy in LAN",true,move||{
            status.set(match printing::endpoint(&ip.get(),&port.get()).and_then(|a|target.write(|d,s|d.set_printer(s,Some(a)))){
                Ok(())=>"Đã bật máy in LAN.".into(),Err(e)=>e});
        }))
        .child(choice("printer-reset","Dùng mô phỏng",false,move||{
            status.set(match target.write(|d,s|d.set_printer(s,None)){
                Ok(())=>{ip.set(String::new());port.set("9100".into());"Đang dùng mô phỏng.".into()},Err(e)=>e});
        }))
        .child(text(move||status.get()).text_size(px(13.)).text_color(crate::theme::foreground(NAVY)))
        .into_element()
}

#[derive(Clone, Copy)]
pub struct PrintState {
    pub busy: Signal<bool>,
    pub message: Signal<String>,
    #[cfg(not(target_arch = "wasm32"))]
    feedback: Stored<Option<Spawned<()>>>,
    #[cfg(not(target_arch = "wasm32"))]
    owner: Owner,
}

impl PrintState {
    pub fn new()->Self {
        Self {
            busy: signal(false),
            message: signal(String::new()),
            #[cfg(not(target_arch = "wasm32"))]
            feedback: stored(None),
            #[cfg(not(target_arch = "wasm32"))]
            owner: Owner::current(),
        }
    }

    pub fn send(self, db:Stored<Orders>, s:Stored<Session>, slip:Slip) {
        if self.busy.get(){return;}
        #[cfg(target_arch = "wasm32")]
        {
            let _=s;
            if !db.with(|d|crate::browser_storage::identity(d).is_some()){
                self.message.set("Đã in mô phỏng.".into());
                return;
            }
            self.message.set(match crate::browser_storage::call_ui("__viePosPrint",&[slip.lines().join("\n").into()]){
                Ok(())=>"Đã mở hộp thoại in.".into(),
                Err(e)=>e,
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.send_native(db,s,slip);
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn send_native(self, db:Stored<Orders>, s:Stored<Session>, slip:Slip) {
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
        self.send_network(address, slip);
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn send_network(self, address: std::net::SocketAddrV4, slip: Slip) {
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

fn paper_row(row:printing::Row)->AnyElement {
    use printing::Style::*;
    if row.style==Rule {
        return view().py(px(5.)).child(view().h(px(1.)).bg(rgb(0xc1c9ce))).into_element();
    }
    let (size,bold,center)=match row.style {
        Brand=>(21.,true,true), Title=>(14.,true,true), Center=>(11.,false,true),
        Item=>(15.,true,false), Total=>(19.,true,false), Caption=>(10.,true,false),
        Detail=>(12.,false,false), _=>(13.,false,false),
    };
    let color=if matches!(row.style,Center|Detail|Caption){0x526172}else{0x172536};
    let cell=move|s:String,heavy:bool|{
        let t=text(s).text_color(rgb(color)).text_size(px(size));
        if heavy{t.font_weight(FontWeight::BOLD)}else{t}
    };
    if center {
        view().items_center().py(px(1.)).child(cell(row.left,bold)).into_element()
    }else{
        view().flex_row().items_center().gap(px(6.))
            .py(px(if matches!(row.style,Total|Item){3.}else{0.}))
            .child(view().flex_1().min_w(px(0.)).child(cell(row.left,bold)))
            .child((!row.right.is_empty()).then(||cell(row.right,bold||row.style==Amount)))
            .into_element()
    }
}

fn preview_action(id:&str,title:&'static str,icon:crate::icons::Icon,primary:bool,go:impl Fn()+'static)->AnyElement {
    let fg=if primary{WHITE}else{NAVY};
    let items=view().items_center().justify_center();
    let items=if window().width.0<365.{items.gap(px(1.))}else{items.flex_row().gap(px(5.))};
    button().test_id(id).accessibility_label(Some(title.into())).h(px(48.)).min_w(px(0.))
        .rounded(px(12.)).bg(crate::theme::surface(if primary{BLUE}else{WHITE})).items_center().justify_center()
        .active(|s|s.opacity(0.75)).on_press(go)
        .child(items.child(icon.draw(fg,19.)).child(text(title).text_size(px(13.)).font_weight(FontWeight::BOLD).text_color(crate::theme::foreground(fg))))
        .into_element()
}

/// Only the explicit print action sends a job.
pub fn preview(selected:Signal<Option<Slip>>,slip:Slip,send:impl Fn(Slip)+'static)->AnyElement {
    use crate::icons::Icon;
    let raster=signal(false);
    let paper=stored(slip);
    view().flex_1().min_h(px(0.)).gap(px(8.)).bg(crate::theme::surface(BG)).p(px(5.))
        .child(view().items_center().child(label("Xem trước · 58 mm",12.)))
        .child(scroll().flex_1().child(dynamic(move|| {
            if raster.get(){
                view().w(px(240.)).self_center().bg(rgb(WHITE)).shadow_sm().child(
                    paper.with(|p|p.simulated_strips()).into_iter().map(|(markup,h)|
                        svg(ImageSrc::svg_markup(&markup)).w(px(240.)).h(px(h as f32*0.625)).object_fit(ResizeMode::Contain)
                    )).into_element()
            } else {
                view().w_full().max_w(px(324.)).self_center().p(px(15.)).gap(px(3.)).bg(rgb(WHITE)).shadow_sm()
                    .child(paper.with(|p|p.rows.clone()).into_iter().map(paper_row)).into_element()
            }
        })))
        .child(view().grid().grid_cols(3).gap(px(6.))
            .child(preview_action("close-print-preview","Đóng",Icon::Close,false,move||selected.set(None)))
            .child(dynamic(move||preview_action("bitmap-preview",if raster.get(){"Xem chữ"}else{"Mẫu in"},Icon::Eye,false,move||raster.set(!raster.get()))))
            .child(preview_action("direct-prebill","In",Icon::Print,true,move||{
                if let Some(current)=selected.get(){send(current);selected.set(None);}
            })))
        .into_element()
}
