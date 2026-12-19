use nsh_base::{button,input};
use nsh_core::prelude::*;
use crate::menu::{drink_art,folded,Category,MENU};
use crate::orders::{dong,Orders,Payment,SaleLine};
use crate::auth::{Role,Session};

const BG:u32=0xeaf3fa; const WHITE:u32=0xffffff; const NAVY:u32=0x13253c;
const TEXT:u32=0x112337; const MUTED:u32=0x52677d; const BLUE:u32=0x246bdf;
const GREEN:u32=0x128458; const ACTIVE:u32=0xe9faf2; const GOLD:u32=0xffd467;

fn label(t:impl Into<SharedString>, n:f32, color:u32)->impl IntoElement {
    text(t.into()).text_size(px(n)).text_color(rgb(color))
}
fn strong(t:impl Into<SharedString>, n:f32, color:u32)->impl IntoElement {
    text(t.into()).text_size(px(n)).text_color(rgb(color)).font_weight(FontWeight::BOLD)
}
fn cta(t:impl Into<SharedString>, bg:u32, fg:u32, f:impl Fn()+'static)->impl IntoElement {
    button().min_h(px(42.)).px(px(12.)).py(px(9.)).rounded(px(11.))
        .items_center().justify_center().bg(rgb(bg)).active(|s|s.opacity(0.75)).on_press(f)
        .child(strong(t,13.,fg))
}

fn details(cart:[u8;9])->(u32,i64) {
    MENU.iter().zip(cart).fold((0,0),|(count,total),(drink,quantity)|(count+u32::from(quantity), total+drink.price*i64::from(quantity)))
}

pub fn front(db:Stored<Orders>, session:Stored<Session>, logout:impl Fn()+Copy+'static, manager_home:impl Fn()+Copy+'static)->AnyElement {
    let basket=signal([0_u8;9]); let search=signal(String::new());
    let category=signal(None::<Category>); let archive=signal(false);
    let review=signal(false); let payment=signal(Payment::Cash);
    let notice=signal(String::new()); let fault=signal(String::new());
    let compact=move || window().width.0 < 550.;
    let add=move |i:usize| { basket.update(|b|b[i]=b[i].saturating_add(1).min(99)); notice.set(String::new()); };

    view().flex_1().p_safe_area().bg(rgb(BG)).text_color(rgb(TEXT))
        .child(view().flex_1().w_full().max_w(px(1060.)).self_center().px(px(12.)).py(px(9.)).gap(px(8.))
            .child(view().flex_row().items_center().justify_between().rounded(px(18.)).p(px(11.)).bg(rgb(WHITE)).shadow_sm()
                .child(view().flex_row().gap(px(10.)).items_center().min_w(px(0.))
                    .child(view().w(px(40.)).h(px(40.)).rounded(px(13.)).bg(rgb(GREEN)).items_center().justify_center().child(strong("☕",21.,WHITE)))
                    .child(view().gap(px(2.)).child(strong("Sổ Đơn · Quầy cà phê",17.,TEXT)).child(label(format!("{} · {}",session.get().name(),session.get().role().label()),10.,GREEN))))
                .child(view().flex_row().gap(px(4.)).child((session.get().role()==Role::Manager).then(||cta("Quản lý",ACTIVE,GREEN,manager_home))).child(button().test_id("logout").on_press(logout).p(px(8.)).rounded(px(10.)).bg(rgb(ACTIVE)).child(strong("Ra",12.,GREEN)))))
            .child(dynamic(move || if archive.get() {
                scroll().flex_1().child(crate::portal::report(db,session)).into_element()
            } else if review.get() {
                view().flex_1().gap(px(9.))
                    .child(view().flex_row().justify_between().items_center()
                        .child(strong("Thanh toán",23.,TEXT))
                        .child(cta("Về thực đơn",WHITE,NAVY,move || {review.set(false);fault.set(String::new());})))
                    .child(scroll().flex_1().child(view().gap(px(8.)).p(px(2.))
                        .child(basket.get().into_iter().enumerate().filter(|(_,n)|*n>0).map(|(i,n)|{
                            let d=MENU[i];
                            view().flex_row().items_center().justify_between().rounded(px(16.)).p(px(10.)).bg(rgb(WHITE)).gap(px(7.))
                                .child(view().flex_1().min_w(px(0.)).gap(px(3.)).child(strong(d.name,14.,TEXT)).child(label(dong(d.price*i64::from(n)),13.,GREEN)))
                                .child(view().flex_row().items_center().gap(px(5.))
                                    .child(cta("−",BG,NAVY,move || basket.update(|b| b[i]=b[i].saturating_sub(1))))
                                    .child(strong(n.to_string(),14.,TEXT))
                                    .child(cta("+",BLUE,WHITE,move || add(i))))
                        }))))
                    .child(view().rounded(px(16.)).p(px(12.)).bg(rgb(WHITE)).gap(px(8.))
                        .child(strong("Phương thức nhận tiền",14.,TEXT))
                        .child(view().flex_row().flex_wrap().gap(px(6.)).child([Payment::Cash,Payment::Transfer].into_iter().map(|p|{
                            let active=payment.get()==p;
                            cta(p.label(),if active { GREEN } else { BG },if active{WHITE}else{NAVY},move || payment.set(p))
                        })))
                        .child(label("Chỉ xác nhận sau khi đã nhận tiền. Không kết nối cổng thanh toán.",11.,MUTED)))
                    .child(when(move || !fault.get().is_empty(),move || label(fault.get(),13.,0xb42a29)))
                    .child(view().flex_row().items_center().justify_between().gap(px(8.)).rounded(px(15.)).bg(rgb(NAVY)).p(px(10.))
                        .child(view().gap(px(3.)).child(label("Tổng thanh toán",11.,0xc5d4eb)).child(strong(dong(details(basket.get()).1),21.,WHITE)))
                        .child(cta("Xác nhận đã nhận",GREEN,WHITE,move || {
                            let selected=basket.get();
                            let lines=selected.into_iter().enumerate().filter(|(_,n)|*n>0).map(|(i,n)|{
                                let d=MENU[i]; SaleLine {code:d.code,name:d.name,quantity:i64::from(n),price:d.price}
                            }).collect::<Vec<_>>();
                            match db.with(|d|d.checkout_as(&session.get(),&lines,payment.get())) {
                                Ok(id)=>{basket.set([0;9]);review.set(false);fault.set(String::new());notice.set(format!("Đã lưu đơn #{id:04} · {}",dong(details(selected).1)));},
                                Err(e)=>fault.set(e),
                            }
                        }))).into_element()
            } else {
                view().flex_1().min_h(px(0.)).gap(px(8.))
                    .child(input().test_id("menu-search").value(move ||search.get()).on_change(move |s:&str|search.set(s.to_owned()))
                        .placeholder("Tìm món, mã món…").min_h(px(42.)).px(px(13.)).text_size(px(15.)).rounded(px(12.))
                        .text_color(rgb(TEXT)).placeholder_color(rgb(MUTED)).bg(rgb(WHITE)))
                    .child(view().flex_row().flex_wrap().gap(px(5.)).child([(None,"Tất cả · 9"),(Some(Category::Coffee),"Cà phê"),(Some(Category::Tea),"Trà trái cây"),(Some(Category::Blend),"Đá xay")].into_iter().map(|(c,t)| {
                        cta(t,if c==category.get(){GOLD}else{WHITE},NAVY,move ||category.set(c))
                    })))
                    .child(when(move || !notice.get().is_empty(),move ||
                        view().rounded(px(10.)).p(px(9.)).bg(rgb(ACTIVE)).child(strong(notice.get(),13.,GREEN))))
                    .child(scroll().flex_1().child(dynamic(move ||{
                        let q=folded(search.get().trim()); let c=category.get(); let selected=basket.get();
                        let matches=MENU.iter().copied().enumerate().filter(|(_,d)|
                            c.is_none_or(|category|category==d.category) && (q.is_empty() || folded(d.name).contains(&q)||folded(d.code).contains(&q))
                        ).collect::<Vec<_>>();
                        if matches.is_empty() {return view().p(px(18.)).child(label("Không tìm thấy món.",14.,MUTED)).into_element();}
                        let small=compact();
                        view().grid().grid_cols(3).gap(px(if small {6.}else{11.})).p(px(2.))
                            .child(matches.into_iter().map(|(i,d)|{
                                let n=selected[i];
                                view().min_w(px(0.)).gap(px(5.)).p(px(if small {6.}else{10.})).rounded(px(15.))
                                    .bg(rgb(if n>0{ACTIVE}else{WHITE})).border(px(1.)).border_color(rgb(if n>0{0x33a878}else{0xe1ebf4}))
                                    .shadow_xs()
                                    .child(view().w_full().h(px(if small {76.}else{112.})).items_center().justify_center()
                                        .child(svg(drink_art(d)).w_full().h(px(if small {76.}else{112.})).object_fit(ResizeMode::Contain)))
                                    .child(strong(d.name,if small{12.}else{15.},TEXT))
                                    .child(view().flex_row().flex_wrap().items_center().justify_between().gap(px(4.))
                                        .child(view().gap(px(2.)).child(strong(dong(d.price),if small{11.}else{14.},GREEN))
                                            .child(when(move || n>0,move ||label(format!("Đã chọn {n}"),10.,GREEN))))
                                        .child(button().test_id(d.code).accessibility_label(Some(format!("Thêm {}",d.name).into()))
                                            .w(px(36.)).h(px(36.)).rounded(px(10.)).items_center().justify_center().bg(rgb(BLUE))
                                            .active(|s|s.opacity(0.75)).on_press(move||add(i)).child(strong("+",20.,WHITE))))
                            })).into_element()
                    })))
                    .child(view().flex_row().items_center().justify_between().gap(px(8.)).rounded(px(16.)).p(px(10.)).bg(rgb(NAVY)).shadow_md()
                        .child(view().gap(px(3.))
                            .child(text(move ||format!("{} món · Tại quầy",details(basket.get()).0)).text_size(px(11.)).text_color(rgb(0xc5d4eb)))
                            .child(text(move ||dong(details(basket.get()).1)).text_size(px(21.)).font_weight(FontWeight::BOLD).text_color(rgb(WHITE))))
                        .child(button().disabled(move || details(basket.get()).0==0).min_h(px(44.)).rounded(px(12.)).px(px(12.))
                            .bg(move ||rgb(if details(basket.get()).0==0 {0x33526a}else{GREEN})).active(|s|s.opacity(0.8))
                            .on_press(move || {payment.set(Payment::Cash);review.set(true);})
                            .child(strong("Thanh toán",13.,WHITE)))).into_element()
            }))
            .child(view().flex_row().gap(px(6.)).rounded(px(14.)).bg(rgb(WHITE)).p(px(5.)).shadow_sm()
                .child(view().flex_1().child(dynamic(move ||cta("Bán hàng",if !archive.get(){GREEN}else{WHITE},if !archive.get(){WHITE}else{NAVY},move ||archive.set(false)))))
                .child(view().flex_1().child(dynamic(move ||cta("Doanh thu ca",if archive.get(){GREEN}else{WHITE},if archive.get(){WHITE}else{NAVY},move ||archive.set(true))))))).into_element()
}
