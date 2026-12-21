use nsh_base::{button,input};
use nsh_core::prelude::*;
use crate::shops::{Hub,ShopSettings};
use crate::auth::{Role,Session};
use crate::orders::{dong,Orders,Payment};
use crate::icons::{content,Icon};

const BG:u32=0xeaf3fa; const WHITE:u32=0xffffff; const NAVY:u32=0x13253c;
const MUTED:u32=0x52677d; const GREEN:u32=0x128458; const ACTIVE:u32=0xe9faf2;

fn line(t:impl Into<SharedString>,size:f32,c:u32)->impl IntoElement{
    text(t.into()).text_size(px(size)).text_color(crate::theme::foreground(c))
}
fn strong(t:impl Into<SharedString>,size:f32,c:u32)->impl IntoElement{
    text(t.into()).text_size(px(size)).text_color(crate::theme::foreground(c)).font_weight(FontWeight::BOLD)
}
fn pin_side()->f32 {
    ((window().height.0-300.)/4.5).min((window().width.0-40.)/3.).clamp(48.,88.).floor()
}
fn action(id:&str,title:impl Into<SharedString>,active:bool,f:impl Fn()+'static)->AnyElement{
    let title = title.into();
    let pin_key=id.starts_with("pin-");
    let height=if pin_key {pin_side()}else{44.};
    button().test_id(id).accessibility_label(Some(title.clone())).min_w(px(44.)).min_h(px(height)).p(px(10.)).rounded(px(13.)).items_center().justify_center()
        .bg(crate::theme::surface(if active{GREEN}else{WHITE})).shadow_xs().active(|s|s.opacity(0.75)).on_press(f)
        .child(content(id,title,if active{WHITE}else{NAVY},if pin_key && id.ends_with(|c:char|c.is_ascii_digit()){20.}else{14.})).into_element()
}
fn paper() -> View { view().w_full().max_w(px(640.)).self_center().p(px(14.)).gap(px(10.)).rounded(px(21.)).bg(crate::theme::surface(0xf8fcff)) }
fn base(content:impl IntoElement)->AnyElement{
    view().flex_1().p_safe_area().bg(crate::theme::surface(BG)).text_color(crate::theme::foreground(NAVY)).child(scroll().flex_1().child(view().p(px(10.)).child(content))).into_element()
}
fn field(id:&str,placeholder:&str,value:Signal<String>)->impl IntoElement{
    input().text_color(crate::theme::foreground(0x13253c)).placeholder_color(crate::theme::hint(0x52677d)).test_id(id).value(move||value.get()).placeholder(placeholder.to_owned()).on_change(move|v:&str|value.set(v.to_owned()))
        .text_size(px(16.)).min_h(px(44.)).px(px(12.)).rounded(px(12.)).bg(crate::theme::surface(WHITE)).text_color(crate::theme::foreground(NAVY))
}
fn pinpad(pin:Signal<String>, on_digit:impl Fn(usize)+Copy+'static)->impl IntoElement{
    let width=pin_side()*3.+16.;
    let slot=((width-25.)/6.).floor();
    view().self_center().w(px(width)).gap(px(12.))
        .child(view().flex_row().justify_center().gap(px(5.)).child((0..6).map(|i|{
            view().w(px(slot)).h(px(slot)).rounded(px(9.)).bg(crate::theme::surface(WHITE)).items_center().justify_center()
                .child(text(move||if pin.get().len()>i {"●"}else{"○"}).text_size(px(18.)).text_color(crate::theme::foreground(NAVY)))
        })))
        .child(view().grid().grid_cols(3).gap(px(8.)).child(
            ["1","2","3","4","5","6","7","8","9","Xóa","0","⌫"].into_iter().map(move |key|{
                action(&format!("pin-{key}"),if key=="⌫" {"Xóa một chữ số"}else{key},false,move||{
                    match key {
                        "Xóa" => pin.set(String::new()),
                        "⌫" => pin.update(|data| { data.pop(); }),
                        _ => {
                            let mut data = pin.get();
                            if data.len() >= 6 { return; }
                            data.push_str(key);
                            let length = data.len();
                            pin.set(data);
                            on_digit(length);
                        }
                    }
                })
            })))
}
fn error_label(e:Signal<String>)->AnyElement{
    when(move||!e.get().is_empty(),move||line(e.get(),13.,0xa92222)).into_element()
}

pub fn root(db:Stored<Orders>)->AnyElement{
    crate::theme::install(db);
    let who=signal(None::<Session>);
    let cache=stored(std::collections::HashMap::new());
    view().flex_1().child(dynamic(move||match who.get(){
        Some(s)=>match Hub::new(db,s,cache){
            Err(e)=>base(line(e,14.,NAVY)),
            Ok(hub)=>dynamic(move||match hub.shop(){
                Ok((shop,owner))=>signed_in(shop,owner,who,None,Some(hub)),
                Err(e)=>base(line(e,14.,NAVY)),
            })
        },
        None=>login(db,who),
    })).into_element()
}

#[cfg(target_os = "windows")]
pub fn windows_frame(content: AnyElement) -> AnyElement {
    use nsh_core::desktop::{WindowControl, WindowMode};
    use nsh_core::element::desktop::current_window;
    let wide = || window().width.0 >= 1100.;
    let inset = move || px(if wide() { 136. } else { 0. });
    let controls = dynamic(move || {
        let zoomed = current_window().state().is_some_and(|s| s.mode == WindowMode::Maximized);
        let control = |kind: WindowControl, name: &'static str, glyph: &'static str| {
            let hover = if kind == WindowControl::Close { 0xee444455 } else { 0x8498ad44 };
            view().window_control(kind).accessible(true).label(SharedString::from(name))
                .w(px(40.)).h(px(34.)).rounded(px(10.))
                .items_center().justify_center().hover(move |s| s.bg(rgba(hover)))
                .child(line(glyph, 18., NAVY))
        };
        view().absolute().right(px(8.)).top(px(if wide() { 20. } else { 5. }))
            .flex_row().rounded(px(12.)).bg(crate::theme::surface(WHITE))
            .child(control(WindowControl::Minimize, "Thu nhỏ", "−"))
            .child(if zoomed { control(WindowControl::Maximize, "Khôi phục", "❐") }
                   else { control(WindowControl::Maximize, "Phóng to", "□") })
            .child(control(WindowControl::Close, "Đóng", "×"))
    });
    // Keep the mounted page and its form state when crossing the width breakpoint.
    view().flex_1().bg(crate::theme::surface(BG))
        .child(view().flex_1().px(inset).pt(move || px(if wide() { 0. } else { 44. })).child(content))
        .child(view().absolute().top(px(0.)).left(px(0.))
            .w(move || px(if wide() { 136. } else { (window().width.0 - 128.).max(0.) }))
            .h(move || px(if wide() { 74. } else { 44. }))
            .window_drag(true).flex_row().items_center().pl(px(14.)).gap(px(8.))
            .child(app_logo(28.)).child(strong("Vie POS", 15., NAVY)))
        .child(view().absolute().top(px(0.)).right(px(0.)).w(px(128.))
            .h(move || px(if wide() { 74. } else { 44. })).window_drag(true))
        .child(controls).into_element()
}

fn app_logo(side:f32)->impl IntoElement {
    use base64::Engine;
    static LOGO:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    let uri=LOGO.get_or_init(||format!("data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(include_bytes!("../assets/icons/vie-pos-128.png"))));
    view().w(px(side)).h(px(side)).rounded(px(side*0.24)).overflow_hidden()
        .child(image(nsh_core::element::ImageSrc::from(SharedString::from(uri.as_str()))).w_full().h_full())
}

fn login(db:Stored<Orders>,who:Signal<Option<Session>>)->AnyElement{
    let accounts=match db.with(|d|d.accounts()){Ok(a)=>a,Err(e)=>return base(paper().child(line(e,14.,NAVY)))};
    if accounts.is_empty(){return welcome(db,who,None);}
    let owners=accounts.into_iter().filter(|a|a.role==Role::Manager).collect::<Vec<_>>();
    let Some(first)=owners.first() else{return base(paper().child(line("Không tìm thấy chủ cửa hàng.",14.,NAVY)));};
    let selected=signal(first.id);
    let typed=signal(String::new());
    let error=signal(String::new());
    let header=view().gap(px(10.)).items_center()
        .child(view().w_full().flex_row().items_center().justify_between().child(view().w(px(44.))).child(app_logo(48.)).child(crate::theme::toggle(true)))
        .child(dynamic(move||strong(db.with(|d|crate::shops::login_shop_name(d,selected.get())),23.,NAVY)))
        .child(line("Đăng nhập chủ cửa hàng",14.,MUTED))
        .child((owners.len()>1).then(||dynamic(move||view().flex_row().flex_wrap().gap(px(6.))
            .child(owners.iter().map(|a|{
                let id=a.id;
                action(&format!("account-{id}"),a.name.clone(),selected.get()==id,move||{
                    typed.set(String::new());error.set(String::new());selected.set(id);
                })
            })))));
    let keypad=view().gap(px(10.)).items_center().child(error_label(error))
        .child(strong("Mã PIN · 6 chữ số",14.,NAVY))
        .child(pinpad(typed,move|n|{
            error.set(String::new());
            if n!=6{return;}
            let raw=typed.get();typed.set(String::new());
            match db.with(|d|d.login(selected.get(),Role::Manager,&raw)){
                Ok(s)=>who.set(Some(s)),Err(e)=>error.set(e)
            }
        }));
    pin_frame(header,keypad,None)
}

fn pin_frame(header:View,keypad:View,footer:Option<View>)->AnyElement{
    let frame=view().flex_1().p_safe_area().bg(crate::theme::surface(BG)).text_color(crate::theme::foreground(NAVY));
    let panel=view().w_full().max_w(px(430.)).self_center().p(px(10.)).gap(px(18.)).justify_center();
    let body=panel.child(header).child(keypad);
    let content=if window().height.0 < if footer.is_some(){575.}else{515.}{
        scroll().flex_1().min_h(px(0.)).child(body).into_element()
    } else {
        body.flex_1().into_element()
    };
    frame.child(content).child(footer).into_element()
}

fn welcome(db:Stored<Orders>,who:Signal<Option<Session>>,adding:Option<(Hub,crate::pos::SalesCart,Signal<Page>)>)->AnyElement{
    use crate::personal::{INDUSTRIES,image_src};
    let trial=match Orders::open(None){Ok(d)=>stored(d),Err(e)=>return base(line(e,14.,NAVY))};
    let demo_owner=signal(None::<Session>);
    let step=signal(0u8);
    let name=signal("Vie POS".to_owned());
    let from_scratch=signal(false);
    let include_samples=signal(false);
    let chosen=signal(0usize);
    let error=signal(String::new());
    let use_demo=signal(false);
    let typed=signal(String::new());
    let staged=signal(String::new());
    dynamic(move||{
        let i=chosen.get();
        let (title,ids)=INDUSTRIES[i];
        let icon=move|index:usize,h:f32|image(nsh_core::element::ImageSrc::from(image_src(index)))
            .h(px(h)).w_full().object_fit(ResizeMode::Contain);
        let frame=view().flex_1().p_safe_area().bg(crate::theme::surface(BG)).text_color(crate::theme::foreground(NAVY));
        let panel=view().w_full().max_w(px(620.)).self_center().flex_1().gap(px(9.)).p(px(12.));
        let back=move |to|{typed.set(String::new());staged.set(String::new());error.set(String::new());step.set(to);};
        let industries=move||scroll().flex_1().min_h(px(0.)).child(view().grid().grid_cols(if window().width.0<340.{2}else{3}).gap(px(7.))
                    .child(INDUSTRIES.into_iter().enumerate().map(move|(n,(label,items))|
                        button().test_id(&format!("industry-{n}")).accessibility_label(Some(label.into()))
                            .bg(crate::theme::surface(WHITE)).rounded(px(13.)).p(px(6.)).gap(px(5.)).items_center()
                            .border(px(2.)).border_color(crate::theme::surface(if n==i{GREEN}else{WHITE})).on_press(move||chosen.set(n))
                            .child(view().w(px(60.)).h(px(60.)).rounded(px(14.)).overflow_hidden().bg(rgb(WHITE)).items_center().justify_center().child(icon(items[0],54.)))
                            .child(strong(label,12.,if n==i{GREEN}else{NAVY})))));
        match step.get(){
            0=>frame.child(panel
                .child(view().bg(crate::theme::surface(NAVY)).rounded(px(18.)).p(px(16.)).gap(px(5.))
                    .child(view().flex_row().items_center().gap(px(9.)).child(app_logo(40.)).child(view().flex_1().child(strong(if adding.is_some(){"Thêm cửa hàng"}else{"Chào mừng đến với Vie POS"},20.,WHITE))).child(crate::theme::toggle(true)))
                    .child(line("Tạo cửa hàng cá nhân  ·  Bước 1/3",13.,0x8de5ca)))
                .child(strong("Tên cửa hàng",14.,NAVY))
                .child(field("shop-name","Tên cửa hàng",name))
                .child(strong("Bạn kinh doanh gì?",16.,NAVY))
                .child(industries())
                .child(error_label(error))
                .child(view().flex_row().gap(px(6.))
                .child(adding.map(|(_,_,page)|action("cancel-shop","Quay lại",false,move||page.set(Page::Shops))))
                .child(view().flex_1().child(action("welcome-next","Tiếp tục",true,move||{
                    let n=name.get();
                    if !(1..=60).contains(&n.trim().chars().count()) || n.chars().any(char::is_control){error.set("Nhập tên cửa hàng từ 1 đến 60 ký tự.".into());return;}
                    back(1);
                }))))).into_element(),
            1=>frame.child(panel.child(scroll().flex_1().child(view().gap(px(14.))
                .child(line("Bước 2/3  ·  Chọn cách bắt đầu",14.,GREEN))
                .child(strong(name.get().trim().to_owned(),24.,NAVY))
                .child(line(title,15.,MUTED))
                .child(paper().child(view().grid().grid_cols(3).gap(px(6.))
                    .child(ids.iter().take(3).map(|&id|view().bg(crate::theme::surface(WHITE)).rounded(px(12.)).p(px(6.)).child(icon(id,88.)))))
                    .child(strong("Thử với dữ liệu mẫu",18.,NAVY))
                    .child(line("Thử bán hàng, xem báo cáo và sửa sản phẩm. Bạn có thể giữ lại danh mục đã chỉnh khi tạo cửa hàng. Đơn thử không tính vào doanh thu thật.",14.,MUTED))
                    .child(action("start-demo","Xem mô phỏng",true,move||{
                        match crate::personal::demo(name.get().trim(),i){
                            Ok((d,s))=>{trial.with(|dest|*dest=d);demo_owner.set(Some(s));from_scratch.set(false);use_demo.set(true);back(2);},
                            Err(e)=>error.set(e)
                        }
                    })))
                .child(paper().child(strong("Tự thêm sản phẩm",18.,NAVY))
                    .child(line("Chọn ngành, dùng ảnh có sẵn và tùy chọn thêm sản phẩm mẫu.",14.,MUTED))
                    .child(action("start-empty","Tạo từ đầu",false,move||{from_scratch.set(true);use_demo.set(false);back(4);})))
                .child(error_label(error))))
                .child(action("welcome-back","Quay lại",false,move||back(0)))).into_element(),
            4=>frame.child(panel
                .child(line("Bước 2/3  ·  Tạo từ đầu",14.,GREEN))
                .child(strong(name.get().trim().to_owned(),22.,NAVY))
                .child(strong(format!("Chọn ngành · {title}"),16.,NAVY))
                .child(industries())
                .child(dynamic(move||{
                    let enabled=include_samples.get();
                    button().test_id("include-samples").accessibility_label(Some("Thêm sản phẩm mẫu".into()))
                        .bg(crate::theme::surface(if enabled{ACTIVE}else{WHITE})).rounded(px(12.)).p(px(10.))
                        .on_press(move||include_samples.set(!enabled))
                        .child(view().flex_row().items_center().gap(px(8.))
                            .child(if enabled{Icon::Check.draw(GREEN,20.)}else{Icon::Package.draw(NAVY,20.)})
                            .child(view().flex_1().min_w(px(0.)).gap(px(3.))
                                .child(strong(format!("Thêm {} sản phẩm mẫu",ids.len()),14.,NAVY))
                                .child(line(if enabled{"Có sản phẩm mẫu, không có hóa đơn thử."}else{"Chỉ dùng thư viện ảnh, bắt đầu với 0 sản phẩm."},12.,MUTED)))
                            .child(strong(if enabled{"Bật"}else{"Tắt"},14.,if enabled{GREEN}else{MUTED})))
                }))
                .child(error_label(error))
                .child(view().grid().grid_cols(2).gap(px(8.))
                    .child(action("welcome-back","Quay lại",false,move||back(1)))
                    .child(action("welcome-next","Tiếp tục",true,move||{
                        let samples=include_samples.get();
                        if samples {
                            match crate::personal::demo(name.get().trim(),i){
                                Ok((d,_))=>trial.with(|dest|*dest=d),
                                Err(e)=>{error.set(e);return;}
                            }
                        }
                        use_demo.set(samples);back(3);
                    })))).into_element(),
            2=>view().flex_1().bg(crate::theme::surface(NAVY)).pb_safe_area()
                .child(signed_in(trial,demo_owner.get().unwrap(),demo_owner,Some(step),None))
                .child(view().flex_row().items_center().gap(px(6.)).px(px(10.)).py(px(5.))
                    .child(button().test_id("exit-demo").accessibility_label(Some("Thoát mô phỏng".into()))
                        .min_h(px(40.)).min_w(px(44.)).items_center().justify_center().rounded(px(11.)).bg(crate::theme::surface(0x28435e))
                        .on_press(move||back(1)).child(Icon::Close.draw(WHITE,19.)))
                    .child(dynamic(move||view().flex_1().min_w(px(0.)).flex_row().gap(px(5.)).items_center().justify_center()
                        .child((window().width.0>=360.).then(||Icon::Eye.draw(0x62e7c2,17.)))
                        .child(strong(if window().width.0<460.{"Bạn đang xem\nmô phỏng mẫu"}else{"Bạn đang xem mô phỏng mẫu"},12.,WHITE))))
                    .child(button().test_id("keep-demo").accessibility_label(Some("Chọn ngành này".into()))
                        .min_h(px(40.)).px(px(10.)).rounded(px(11.)).bg(crate::theme::surface(GREEN))
                        .items_center().justify_center().on_press(move||{
                            if let Ok(shop)=trial.with(|d|d.shop(&demo_owner.get().unwrap())) {
                                if shop.name.chars().count()>60 {
                                    name.set(shop.name);back(0);
                                    error.set("Tên cửa hàng tối đa 60 ký tự.".into());
                                    return;
                                }
                                name.set(shop.name);
                            }
                            back(3);
                        })
                        .child(view().flex_row().items_center().gap(px(4.)).child(Icon::Check.draw(WHITE,17.))
                            .child(strong("Chọn ngành này",13.,WHITE)))))
                .into_element(),
            _=>{
                let keep=use_demo.get();
                if let Some((hub,cart,_))=adding{
                    return frame.child(panel.child(scroll().flex_1().child(view().gap(px(14.))
                        .child(line("Bước 3/3  ·  Xác nhận",14.,GREEN))
                        .child(strong(name.get().trim().to_owned(),22.,NAVY))
                        .child(paper().child(icon(ids[0],120.)).child(strong(title,16.,NAVY))
                            .child(line(if keep{"Giữ sản phẩm và danh mục, không có hóa đơn thử."}else{"Tạo cửa hàng trống."},14.,MUTED))
                            .child(line("Dùng chung PIN chủ cửa hàng. Giỏ hàng và doanh thu được lưu riêng.",14.,MUTED)))))
                        .child(error_label(error))
                        .child(view().grid().grid_cols(2).gap(px(6.))
                            .child(action("setup-back","Quay lại",false,move||back(if from_scratch.get(){4}else{2})))
                            .child(action("create-shop","Tạo cửa hàng",true,move||{
                                if let Err(e)=trial.with(|source|hub.create(&name.get(),i,keep.then_some(&*source),cart)){error.set(e);}
                            })))).into_element();
                }
                let header=view().items_center().gap(px(8.))
                    .child(line("Bước 3/3  ·  Bảo vệ cửa hàng",14.,GREEN))
                    .child(strong(name.get().trim().to_owned(),23.,NAVY))
                    .child(line(format!("{title} · {}",if keep{"Có danh mục mẫu"}else{"Cửa hàng trống"}),14.,MUTED));
                let keys=view().gap(px(10.)).items_center().child(error_label(error))
                    .child(dynamic(move||strong(if staged.get().is_empty(){"Tạo mã PIN · 6 chữ số"}else{"Nhập lại mã PIN"},15.,NAVY)))
                    .child(pinpad(typed,move|_|error.set(String::new())));
                let footer=view().w_full().max_w(px(620.)).self_center().px(px(12.)).pb(px(12.)).grid().grid_cols(2).gap(px(8.))
                        .child(action("setup-back","Quay lại",false,move||back(if from_scratch.get(){4}else{2})))
                        .child(dynamic(move||action("setup-submit",if staged.get().is_empty(){"Tiếp tục"}else{"Tạo cửa hàng"},true,move||{
                            let raw=typed.get();
                            if raw.len()!=6{error.set("Nhập đủ 6 chữ số.".into());return;}
                            typed.set(String::new());
                            if staged.get().is_empty(){staged.set(raw);return;}
                            if raw!=staged.get(){staged.set(String::new());error.set("Hai mã PIN không khớp. Nhập lại.".into());return;}
                            let result=db.with(|d|trial.with(|source|crate::personal::create(d,&name.get(),i,&raw,keep.then_some(&*source))));
                            match result{Ok(s)=>who.set(Some(s)),Err(e)=>error.set(e)}
                        })));
                pin_frame(header,keys,Some(footer))
            }
        }
    })
}
#[derive(Clone,Copy,PartialEq,Eq)]
pub(crate) enum Page{Home,Pos,Reports,Printer(Option<i64>),Wifi(Option<i64>),Catalog,Settings,Shops,AddShop,ShopSettings(i64),ShopInfo}

fn wifi_settings(target:ShopSettings,page:Signal<Page>,back_to:Page)->AnyElement {
    let back=action("wifi-back","Quay lại",false,move||page.set(back_to));
    let (name,key)=match target.with(|d,s|d.wifi(s)){
        Ok(data)=>data,
        Err(e)=>return view().child(line(e,14.,NAVY)).child(back).into_element(),
    };
    let ssid=signal(name);
    let password=signal(key);
    let visible=signal(false);
    let status=signal(String::new());
    let field=move|id:&str,hint:&str,value:Signal<String>|input().test_id(id)
        .placeholder(hint.to_owned()).text_color(crate::theme::foreground(NAVY))
        .placeholder_color(crate::theme::hint(MUTED)).min_h(px(46.)).px(px(12.))
        .rounded(px(12.)).bg(crate::theme::surface(WHITE))
        .value(move||value.get()).on_change(move|v:&str|{value.set(v.to_owned());status.set(String::new());});
    view().gap(px(9.))
        .child(strong("Tên Wi-Fi",14.,NAVY))
        .child(field("wifi-name","Tên mạng cho khách",ssid))
        .child(strong("Mật khẩu",14.,NAVY))
        .child(view().flex_row().items_center().gap(px(6.))
            .child(field("wifi-password","Để trống nếu mạng mở",password).flex_1().min_w(px(0.)).masked(move||!visible.get()))
            .child(dynamic(move||{
                let shown=visible.get();
                button().test_id("wifi-show").accessibility_label(Some(if shown{"Ẩn mật khẩu"}else{"Hiện mật khẩu"}.into()))
                    .w(px(46.)).h(px(46.)).rounded(px(12.)).items_center().justify_center()
                    .bg(crate::theme::surface(if shown{GREEN}else{WHITE}))
                    .child(Icon::Eye.draw(if shown{WHITE}else{NAVY},20.)).on_press(move||visible.set(!shown))
            })))
        .child(line("Chỉ lưu cho cửa hàng này. Để trống cả hai ô rồi lưu để xóa Wi-Fi.",13.,MUTED))
        .child(text(move||status.get()).text_color(crate::theme::foreground(NAVY)).text_size(px(14.)))
        .child(view().grid().grid_cols(2).gap(px(7.)).child(back)
            .child(action("wifi-save","Lưu Wi-Fi",true,move||{
                visible.set(false);
                status.set(match target.with(|d,s|d.set_wifi(s,&ssid.get(),&password.get())){
                    Ok(()) if ssid.get().trim().is_empty()=>"Đã xóa Wi-Fi.".into(),
                    Ok(())=>"Đã lưu Wi-Fi.".into(),Err(e)=>e,
                });
            }))).into_element()
}

pub(crate) fn shop_badge(name:Signal<String>)->View {
    view().test_id("store-name").flex_row().min_w(px(0.)).gap(px(5.)).items_center()
        .child(Icon::Store.draw(GREEN,16.))
        .child(text(move||name.get()).flex_1().min_w(px(0.)).truncate()
            .font_weight(FontWeight::BOLD).text_size(px(13.)).text_color(crate::theme::foreground(GREEN)))
}

pub(crate) fn store_bar(title:impl Into<SharedString>,shop:Signal<String>)->View {
    let title=title.into();
    view().flex_row().items_center().gap(px(6.)).min_h(px(28.))
        .child(dynamic(move||{
            let compact=window().width.0<400.;
            let stacked=title=="Tổng Quan" && window().width.0<420.;
            let labels=view().flex_1().min_w(px(0.));
            let labels=if stacked {labels.gap(px(2.))} else {labels.flex_row().items_center().gap(px(10.))};
            labels.child(strong(title.clone(),if compact{16.}else{18.},NAVY))
                .child(if stacked {shop_badge(shop)} else {shop_badge(shop).flex_1()})
        }))
}

fn settings_menu(page:Signal<Page>,can_switch:bool,selected:Option<i64>,target:ShopSettings)->AnyElement {
    let wifi=match target.with(|d,s|d.wifi(s)){
        Ok((name,_)) if !name.is_empty()=>name,
        Ok(_)=>"Chưa đặt tên mạng".into(),
        Err(_)=>"Không đọc được Wi-Fi".into(),
    };
    let printer=match target.with(|d,s|d.printer(s)){
        Ok(Some(addr))=>addr.to_string(),
        Ok(None)=>"In mô phỏng".into(),
        Err(_)=>"Không đọc được máy in".into(),
    };
    let mut rows=vec![
        ("manager-wifi","Wi-Fi cửa hàng",wifi,Icon::Wifi,Page::Wifi(selected),0x246bdf),
        ("manager-printer","Máy in hóa đơn",printer,Icon::Print,Page::Printer(selected),0x176e83),
    ];
    if selected.is_none(){
        rows.insert(0,("shop-info","Thông tin cửa hàng","Tên và số điện thoại trên phiếu".into(),Icon::Store,Page::ShopInfo,GREEN));
    }
    view().gap(px(8.))
        .child((selected.is_none() && can_switch).then(||action("my-shops","Cửa hàng của tôi",false,move||page.set(Page::Shops))))
        .child(strong("Thiết lập riêng của cửa hàng",14.,NAVY))
        .child(rows.into_iter().map(move|(id,title,hint,icon,destination,color)|{
            button().test_id(id).accessibility_label(Some(title.into())).rounded(px(14.)).bg(crate::theme::surface(WHITE))
                .active(|s|s.opacity(0.75)).on_press(move||page.set(destination))
                .child(view().w_full().flex_row().items_center().p(px(12.)).gap(px(10.))
                    .child(view().w(px(42.)).h(px(42.)).rounded(px(12.)).bg(crate::theme::surface(BG)).items_center().justify_center()
                        .child(icon.draw(color,22.)))
                    .child(view().flex_1().min_w(px(0.)).gap(px(3.)).child(strong(title,16.,NAVY)).child(line(hint,12.,MUTED)))
                    .child(Icon::Chevron.draw(MUTED,18.)))
        }))
        .child(selected.is_none().then(||view().gap(px(6.)).pt(px(8.))
            .child(strong("Dùng chung trên thiết bị",14.,NAVY)).child(crate::theme::toggle(false))))
        .child(selected.map(|_|action("settings-back","Quay lại",false,move||page.set(Page::Shops))))
        .into_element()
}

fn settings_page(p:Page,page:Signal<Page>,db:Stored<Orders>,state:Stored<Session>,hub:Option<Hub>,
    logout:impl Fn()+Copy+'static)->AnyElement {
    let (title,selected)=match p {
        Page::ShopSettings(id)=>("Cài đặt cửa hàng",Some(id)),
        Page::Wifi(id)=>("Wi-Fi cửa hàng",id),
        Page::Printer(id)=>("Máy in hóa đơn",id),
        Page::ShopInfo=>("Thông tin cửa hàng",None),
        _=>("Cài đặt",None),
    };
    let active=hub.map(|h|h.active.get_untracked());
    let target=match hub {
        Some(h)=>ShopSettings::Shop(h,selected.unwrap_or_else(||h.active.get_untracked())),
        None=>ShopSettings::Demo(db,state),
    };
    let back=selected.map_or(Page::Settings,Page::ShopSettings);
    let name=match target.with(|d,s|d.shop(s)){
        Ok(shop)=>signal(shop.name),
        Err(e)=>return base(paper().child(line(e,14.,NAVY))
            .child(action("settings-back","Quay lại",false,move||page.set(Page::Settings)))),
    };
    let details=match p {
        Page::Wifi(_)=>wifi_settings(target,page,back),
        Page::Printer(_)=>view().gap(px(8.)).child(crate::print_ui::printer_settings(target))
            .child(action("settings-back","Quay lại",false,move||page.set(back))).into_element(),
        Page::ShopInfo=>view().gap(px(8.)).child(crate::print_ui::shop_info(db,state,name))
            .child(action("settings-back","Quay lại",false,move||page.set(Page::Settings))).into_element(),
        _=>settings_menu(page,hub.is_some(),selected,target),
    };
    let content=paper()
        .child((selected.is_some() && selected!=active).then(||{
            let selling=db.with(|d|d.shop(&state.get())).map(|s|s.name).unwrap_or_default();
            line(format!("Quầy đang bán: {selling}"),13.,MUTED)
        })).child(details);
    crate::dashboard_ui::manager_page(page,store_bar(title,name)
        .child(action("logout","Đăng xuất",false,logout)),view().p(px(10.)).child(content))
}

fn shop_list(hub:Hub,cart:crate::pos::SalesCart,page:Signal<Page>)->AnyElement{
    let entries=match hub.entries(){Ok(items)=>items,Err(e)=>return base(paper().child(line(e,14.,NAVY)).child(action("back-shops","Quay lại",false,move||page.set(Page::Home))))};
    let current=hub.active.get_untracked();
    view().flex_1().p_safe_area().bg(crate::theme::surface(BG))
        .child(view().flex_1().w_full().max_w(px(620.)).self_center().gap(px(10.)).p(px(12.))
            .child(store_bar("Cửa hàng của tôi",signal(entries.iter().find(|e|e.id==current).map(|e|e.name.clone()).unwrap_or_default())))
            .child(line("Chọn tên để mở quầy hoặc bánh răng để chỉnh Wi-Fi và máy in.",13.,MUTED))
            .child(error_label(hub.error))
            .child(scroll().flex_1().child(view().gap(px(8.)).child(entries.into_iter().map(move|e|{
                let active=e.id==current;
                let art=crate::personal::INDUSTRIES.iter().find(|(name,_)|*name==e.industry).map(|(_,ids)|ids[0]).unwrap_or(24);
                let settings_label=format!("Cài đặt {}",e.name);
                view().flex_row().gap(px(6.)).items_center()
                    .child(button().flex_1().min_w(px(0.)).test_id(&format!("shop-{}",e.id)).accessibility_label(Some(e.name.clone().into()))
                    .rounded(px(16.)).p(px(10.)).bg(crate::theme::surface(if active{ACTIVE}else{WHITE}))
                    .on_press(move||{if active{page.set(Page::Home);}else if let Err(e)=hub.switch(e.id,cart){hub.error.set(e);}})
                    .child(view().flex_row().items_center().gap(px(10.))
                        .child(crate::catalog_ui::thumbnail(format!("industry:{art}").into(),50.))
                        .child(view().flex_1().min_w(px(0.)).gap(px(4.)).child(strong(e.name,16.,NAVY)).child(line(e.industry,13.,MUTED)))
                        .child(if active{Icon::Check}else{Icon::Chevron}.draw(GREEN,20.))))
                    .child(button().test_id(&format!("shop-settings-{}",e.id)).accessibility_label(Some(settings_label.into()))
                        .w(px(50.)).h(px(50.)).rounded(px(14.)).bg(crate::theme::surface(WHITE))
                        .items_center().justify_center().on_press(move||page.set(Page::ShopSettings(e.id)))
                        .child(Icon::Settings.draw(GREEN,21.)))
            }))))
            .child(view().grid().grid_cols(2).gap(px(6.))
                .child(action("back-shops","Quay lại",false,move||page.set(Page::Home)))
                .child(action("add-shop","Thêm cửa hàng",true,move||page.set(Page::AddShop))))).into_element()
}

fn signed_in(db:Stored<Orders>,s:Session,who:Signal<Option<Session>>,demo:Option<Signal<u8>>,hub:Option<Hub>)->AnyElement{
    let role=s.role(); let state=stored(s);
    let cart=crate::pos::SalesCart::new(db,state);
    if let Some(hub)=hub{hub.restore(cart);}
    let logout=move||{if let Some(h)=hub{cart.clear_preview(db,state);h.leave();who.set(None);return;}cart.clear_preview(db,state);if let Some(step)=demo{step.set(1);}else{who.set(None);}};
    let bar=move|title:&'static str|store_bar(title,signal(db.with(|d|d.shop(&state.get())).map(|s|s.name).unwrap_or_default()));
    let page=signal(match role{Role::Manager=>Page::Home,Role::Staff=>Page::Pos,Role::Accountant=>Page::Reports});
    view().flex_1().child(dynamic(move||match page.get(){
        Page::AddShop if hub.is_some()=>welcome(db,who,Some((hub.unwrap(),cart,page))),
        Page::Shops if hub.is_some()=>shop_list(hub.unwrap(),cart,page),
        Page::Pos=>crate::pos::front(db,state,cart,logout,move||page.set(Page::Home)),
        Page::Home if role==Role::Manager=>crate::dashboard_ui::home(db,state,page,logout,hub.is_some()),
        Page::Reports if role==Role::Manager=>crate::dashboard_ui::manager_page(page,bar("Báo cáo doanh thu"),
            view().w_full().max_w(px(900.)).self_center().px(px(12.)).pt(px(6.)).pb(px(12.)).child(report(db,state,None))),
        Page::Catalog if role==Role::Manager=>crate::dashboard_ui::manager_page(page,bar("Sản phẩm"),crate::catalog_ui::screen(db,state)),
        p if role==Role::Manager=>settings_page(p,page,db,state,hub,logout),
        Page::Reports=>base(paper()
            .child(bar("Báo cáo doanh thu").child(action("logout","Đăng xuất",false,logout)))
            .child(report(db,state,None))),
        _=>base(line("Tài khoản này không có quyền thực hiện.",14.,NAVY)),
    })).into_element()
}

pub fn report(db:Stored<Orders>,session:Stored<Session>,print:Option<(Signal<Option<crate::printing::Slip>>,crate::print_ui::PrintState)>)->AnyElement{
    let role=session.get().role();let refresh=signal(0_u32);
    let tab=signal(0usize);
    let expanded=signal(None::<i64>);
    let refunding=signal(None::<i64>);let why=signal(String::new());let msg=signal(String::new());
    let day=signal(None::<String>);
    let history=signal(false);
    dynamic(move||{
       let _=refresh.get();
       let days=match db.with(|d|crate::personal::revenue(d,&session.get())){
           Ok(days)=>days,Err(e)=>return line(e,14.,NAVY).into_element()
       };
       let today=days[0].date.clone();
       let all=history.get();
       let selected=day.get().unwrap_or_else(||today.clone());
       let mut sums=crate::personal::Day::default();
       for row in days.iter().filter(|r|all||r.date==selected){
           sums.count+=row.count;sums.cash+=row.cash;sums.transfer+=row.transfer;
           sums.card+=row.card;sums.refunds+=row.refunds;
       }
       let title=if all{format!("Từ {} đến {}",days.last().unwrap().label(),days[0].label())}
            else{format!("Ngày {}",selected.split('-').rev().collect::<Vec<_>>().join("/"))};
       let switch=move|date:Option<String>,full:bool|{
           day.set(date);history.set(full);tab.set(0);expanded.set(None);refunding.set(None);msg.set(String::new());
       };
       match if all{Ok(Vec::new())}else{db.with(|d|d.receipts_on(&session.get(),&selected))}{
           Err(e)=>line(e,14.,NAVY).into_element(),
           Ok(rows)=>{
               let voids=if all{Ok(Vec::new())}else{db.with(|d|d.voids_on(&session.get(),&selected))};
               let small=window().width.0<420.;
               let gross=sums.gross();
               let total=sums.count;
               let (cash,transfer,card,refunded)=(sums.cash,sums.transfer,sums.card,sums.refunds);
               view().gap(px(8.))
                .child(view().grid().grid_cols(2).gap(px(6.))
                    .child(action("report-today","Hôm nay",!all&&today==selected,move||switch(None,false)))
                    .child(action("report-all","Từ ngày đầu",all,move||switch(None,true))))
                .child(line(title,13.,MUTED))
                .child(view().rounded(px(17.)).bg(crate::theme::surface(NAVY)).p(px(14.)).gap(px(6.))
                    .child(view().flex_row().items_center()
                        .child(view().flex_1().child(strong("Thu ròng",14.,0x62e7c2)))
                        .child(strong(format!("{total} hóa đơn"),12.,0xd6e5f6)))
                    .child(strong(dong(gross-refunded),if small{23.}else{28.},WHITE))
                    .child(view().h(px(1.)).bg(crate::theme::surface(0x34506c)))
                    .child(view().flex_row().flex_wrap().justify_between().gap(px(4.))
                        .child(line(format!("Tổng thu: {}",dong(gross)),13.,0xd6e5f6))
                        .child(line(format!("Đã hoàn: {}",dong(refunded)),13.,0xd6e5f6))))
                .child(view().grid().grid_cols(3).gap(px(5.)).child([
                    (Payment::Cash,"Tiền mặt",cash,GREEN),
                    (Payment::Transfer,"CK / QR",transfer,0x2269de),
                    (Payment::Card,"Thẻ",card,0x744acf)
                ].into_iter().map(move|(method,label,amount,color)|
                    view().rounded(px(12.)).bg(crate::theme::surface(WHITE)).p(px(if small{6.}else{10.})).gap(px(4.))
                        .child(view().flex_row().items_center().gap(px(4.))
                            .child(Icon::payment(method).draw(color,16.)).child(strong(label,12.,MUTED)))
                        .child(strong(dong(amount),if small{12.}else{15.},NAVY)))))
                .child(when(move||!msg.get().is_empty(),move||line(msg.get(),14.,NAVY)))
                .child(all.then(||view().gap(px(6.))
                    .child(strong("Doanh thu từng ngày",16.,NAVY))
                    .child(days.into_iter().map(move|r|{
                        let date=r.date.clone();
                        button().test_id(&format!("revenue-{date}")).min_h(px(56.)).p(px(10.)).rounded(px(12.)).bg(crate::theme::surface(WHITE))
                            .on_press(move||switch(Some(date.clone()),false))
                            .child(view().flex_row().items_center().gap(px(8.))
                                .child(view().flex_1().gap(px(3.))
                                    .child(strong(format!("{} · {} đơn",r.label(),r.count),14.,NAVY))
                                    .child(line(format!("Thu {} · Hoàn {}",dong(r.gross()),dong(r.refunds)),12.,MUTED)))
                                .child(strong(dong(r.net()),15.,GREEN))
                                .child(Icon::Chevron.draw(MUTED,16.)))
                    }))))
                .child((!all).then(||view().grid().grid_cols(2).gap(px(4.)).child([
                    ("report-bills","Hóa đơn",Icon::Receipt,rows.len().to_string()),
                    ("report-voids","Đơn hủy",Icon::Trash,voids.as_ref().map(|v|v.len().to_string()).unwrap_or_else(|_|"—".into()))
                ].into_iter().enumerate().map(move|(index,(key,title,icon,count))|
                    dynamic(move||{
                        let on=tab.get()==index;
                        let fg=if on{WHITE}else{NAVY};
                        button().test_id(key).accessibility_label(Some(format!("{title} · {count}").into()))
                            .min_h(px(44.)).items_center().justify_center().rounded(px(13.))
                            .bg(crate::theme::surface(if on{GREEN}else{WHITE}))
                            .on_press(move||{tab.set(index);refunding.set(None);msg.set(String::new());})
                            .child(view().flex_row().items_center().gap(px(if small{4.}else{8.}))
                                .child(icon.draw(if index==1&&!on{0xb42a29}else{fg},17.))
                                .child(strong(title,if small{12.}else{14.},fg))
                                .child(view().min_w(px(23.)).min_h(px(23.)).px(px(5.)).rounded(px(12.)).items_center().justify_center()
                                    .bg(crate::theme::surface(if on{ACTIVE}else{BG}))
                                    .child(strong(count.clone(),12.,if on{GREEN}else{NAVY}))))
                    })))))
                .child(when(move||!all&&tab.get()==0,move||view().gap(px(6.))
                  .child((total==0).then(||line("Chưa có hóa đơn.",14.,MUTED)))
                  .child(rows.iter().cloned().map(|o|{
                    let id=o.id;let payment=o.payment;

                    let can_refund=role==Role::Manager&&o.refund.is_none();
                    let refunded=o.refund.is_some();
                    let color=if refunded{0xb04425}else{NAVY};
                    view().rounded(px(13.)).bg(crate::theme::surface(WHITE))
                    .child(button().test_id(&format!("order-details-{id}")).accessibility_label(Some(format!("Hóa đơn #{id:04}").into()))
                        .p(px(10.)).flex_row().items_center().gap(px(8.)).active(|s|s.opacity(0.7))
                        .on_press(move||{
                            refunding.set(None);msg.set(String::new());
                            expanded.update(|v|*v=if *v==Some(id){None}else{Some(id)});
                        })
                        .child(view().rounded(px(10.)).p(px(7.)).bg(crate::theme::surface(ACTIVE)).child(Icon::payment(payment).draw(GREEN,18.)))
                        .child(view().flex_1().min_w(px(0.)).gap(px(3.))
                            .child(strong(format!("#{id:04} · {}",payment.label()),13.,NAVY))
                            .child(line(format!("{} · {}",o.time.get(..16).unwrap_or(&o.time),o.staff.as_deref().unwrap_or("Chưa gán")),11.,MUTED)))
                        .child(view().gap(px(2.)).child(strong(dong(o.total),14.,color))
                            .child(refunded.then(||strong("Đã hoàn",11.,color)))
                            .child(o.discount.filter(|_|!refunded).map(|(_,saved)|line(format!("Giảm {}",dong(saved)),11.,GREEN))))
                        .child(dynamic(move||if expanded.get()==Some(id){Icon::Minus.draw(GREEN,16.)}else{Icon::Chevron.draw(MUTED,16.)})))
                    .child(when(move||expanded.get()==Some(id),move||{
                    let o=o.clone();
                    let slip=print.map(|_|crate::printing::Slip::receipt(&o));
                    view().px(px(10.)).pb(px(10.)).gap(px(6.))
                    .child(view().h(px(1.)).bg(crate::theme::surface(BG)))
                    .child(o.discount.map(|(gross,saved)|line(format!("Tiền hàng: {} · Giảm: {}",dong(gross),dong(saved)),12.,MUTED)))
                    .child(o.detail_lines.is_empty().then(||line(o.items,13.,NAVY)))
                    .child(o.detail_lines.into_iter().map(|item|line(item.summary(),13.,NAVY)))
                    .child(o.cash.filter(|_|o.card==0).map(|(received,change)|line(format!("Khách đưa: {} · Tiền thối: {}",dong(received),dong(change)),12.,MUTED)))
                    .child((o.card>0).then(||line(format!("Tiền mặt: {} · Thẻ: {}",dong(o.total-o.card),dong(o.card)),12.,MUTED)))
                    .child(o.refund.map(|r|strong(format!("Đã hoàn tiền · {} · {} · {}",r.actor,r.time,r.reason),13.,0x963b17)))
                    .child(view().flex_row().flex_wrap().gap(px(6.)).child(slip.zip(print).map(|(data,(show,printer))|{
                        let copy=data.clone();
                        view().flex_row().flex_wrap().gap(px(6.))
                            .child(action(&format!("reprint-{id}"),"In hóa đơn",false,move||printer.send(db,session,copy.clone())))
                            .child(action(&format!("receipt-preview-{id}"),"Xem hóa đơn",false,move||show.set(Some(data.clone()))))
                    }))
                    .child(can_refund.then(||action(&format!("refund-{id}"),"Hoàn toàn bộ",false,move||{
                        why.set(String::new());msg.set(String::new());refunding.set(Some(id));
                    }))))
                    .child(when(move||refunding.get()==Some(id),move||view().gap(px(5.))
                        .child(line(match payment {
                            Payment::Cash=>"Chỉ xác nhận sau khi đã trả tiền mặt.",
                            Payment::Transfer=>"Chỉ xác nhận sau khi đã chuyển trả tiền. App không tự chuyển khoản.",
                            Payment::Card=>"Chỉ xác nhận sau khi đã hoàn tiền trên máy thẻ.",
                            Payment::Mixed=>"Hoàn đúng phần tiền mặt và phần thẻ trên máy thẻ trước khi xác nhận. Chỉ phần tiền mặt trừ vào két.",
                        },13.,NAVY))
                        .child(field("refund-reason","Lý do hoàn tiền",why))
                        .child(action("confirm-refund","Đã trả tiền, lưu hoàn tiền",true,move||
                            match db.with(|d|d.refund(&session.get(),id,&why.get())){
                                Ok(())=>{refunding.set(None);msg.set(format!("Đã lưu hoàn tiền đơn #{id:04}."));refresh.update(|v|*v+=1);},
                                Err(e)=>msg.set(e),
                            }))
                        .child(action("cancel-refund","Quay lại",false,move||refunding.set(None)))))
                    }))
                  }))))
                .child(when(move||!all&&tab.get()==1,move||match voids.clone(){
                    Err(e)=>line(e,13.,NAVY).into_element(),
                    Ok(rows)=>view().gap(px(5.)).child(strong("Đơn đã hủy trong ngày",16.,NAVY))
                        .child(rows.is_empty().then(||line("Chưa có đơn hủy.",14.,MUTED)))
                        .child(rows.into_iter().map(|v|view().rounded(px(10.)).p(px(8.)).bg(crate::theme::surface(WHITE))
                            .child(strong(format!("Đơn tạm #{:04} · {}",v.id,dong(v.total)),13.,NAVY))
                            .child(line(format!("{} · {} · {}",v.actor,v.time,v.reason),12.,MUTED))
                            .child(line(v.items,12.,NAVY)))).into_element(),
                }))
                .into_element()
           }
       }
    })
}

// Browser preview deliberately opens a disposable demo, not a new production
// database. Until browser persistence is verified, don't accept real sales.
#[cfg(target_arch = "wasm32")]
pub(crate) fn browser_demo() -> AnyElement {
    let (db, session) = match crate::personal::demo("Mây Coffee", 0) {
        Ok(demo) => demo,
        Err(e) => return base(line(format!("Không mở được bản thử SQLite: {e}"), 14., NAVY)),
    };
    let db = stored(db);
    crate::theme::install(db);
    let session = stored(session);
    let cart = crate::pos::SalesCart::new(db, session);
    let sales = signal(true);
    view().flex_1().min_h(px(0.)).gap(px(4.))
        .child(dynamic(move || view().flex_row().items_center().gap(px(8.)).p(px(6.))
            .bg(crate::theme::surface(BG))
            .child(view().flex_1().child(line("Bản thử web · Đơn thử mất khi tải lại · Không thu tiền thật", 12., MUTED)))
            .child(crate::theme::toggle(true))))
        .child(dynamic(move || if sales.get() {
            crate::pos::front(db, session, cart, move || sales.set(false), move || sales.set(false))
        } else {
            base(paper()
                .child(store_bar("Mây Coffee · Bản thử", signal("Mây Coffee".to_string())))
                .child(action("browser-pos-return", "Về quầy bán hàng", true, move || sales.set(true)))
                .child(report(db, session, None)))
        })).into_element()
}
