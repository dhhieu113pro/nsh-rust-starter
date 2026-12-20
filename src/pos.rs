use crate::discount::Discount;
use nsh_base::{button,input};
use nsh_core::prelude::*;
use crate::menu::{drink_art,folded,Category};
use crate::orders::{dong,Orders,Payment};
use crate::customize::{CartLine,Options,LEVELS,SIZES};
use crate::auth::{Role,Session};
use crate::printing::Slip;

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

fn details(cart:&[CartLine])->(u32,i64) {
    cart.iter().fold((0,0),|(n,total),l|(n+u32::from(l.count),total+l.options.price(&l.item)*i64::from(l.count)))
}
fn chip(id:impl AsRef<str>, title:impl Into<SharedString>, selected:bool, f:impl Fn()+'static)->impl IntoElement {
    button().test_id(id.as_ref()).min_h(px(44.)).px(px(12.)).py(px(9.)).rounded(px(11.))
        .justify_center().bg(rgb(if selected { BLUE } else { BG })).active(|s|s.opacity(0.75))
        .on_press(f).child(strong(title,13.,if selected { WHITE } else { NAVY }))
}

pub fn front(db:Stored<Orders>, session:Stored<Session>, logout:impl Fn()+Copy+'static, manager_home:impl Fn()+Copy+'static)->AnyElement {
    let products=match db.with(|d|d.products(&session.get())) {
        Ok(rows)=>stored(rows.into_iter().filter(|p|p.active).collect::<Vec<_>>()),
        Err(e)=>return view().p_safe_area().p(px(18.)).child(label(e,15.,TEXT)).child(cta("Quay lại",WHITE,NAVY,logout)).into_element(),
    };
    let basket=signal(Vec::<CartLine>::new()); let search=signal(String::new());
    let category=signal(None::<Category>); let archive=signal(false);
    let holding=signal(false); let held_queue=signal(false);
    let current_held=signal(None::<crate::held::HeldKey>); let held_name=signal(String::new());
    let discount=signal(Discount::None);let discounting=signal(false);
    let pct_mode=signal(true);let discount_entry=signal(String::new());
    let review=signal(false); let payment=signal(Payment::Cash);
    let tender=signal(String::new()); let void_reason=signal(String::new()); let voiding=signal(false);
    let notice=signal(String::new()); let fault=signal(String::new());
    let compact=move || window().width.0 < 550.;
    let edit=signal(None::<(usize,Option<usize>)>);
    let draft=signal(Options::default());
    let note=signal(String::new());
    let print=signal(None::<Slip>);
    let latest_paid=signal(None::<i64>);
    let printer=crate::print_ui::PrintState::new();
    let quote=move |preview:bool|{
        let cart=basket.get();
        if cart.is_empty(){return;}
        let price=match discount.get().price(details(&cart).1){Ok(p)=>p,Err(e)=>{fault.set(e);return;}};
        match db.with(|d|d.quote_header(&session.get())){
            Ok((shop,time))=>{
                let slip=Slip::quote_priced(&cart,session.get().name(),price,&shop,&time);
                if preview {print.set(Some(slip));}else{printer.send(db,session,slip);}
            }
            Err(e)=>printer.message.set(e),
        }
    };
    let paid=move |id:i64,preview:bool|{
        match db.with(|d|d.paid_receipt(&session.get(),id)){
            Ok(receipt)=>{
                let slip=Slip::receipt(&receipt);
                if preview {print.set(Some(slip));}else{printer.send(db,session,slip);}
            }
            Err(e)=>printer.message.set(e),
        }
    };
    let add=move |item:usize, options:Options| {
        let mut accepted=true;
        let product=products.with(|rows|rows[item].clone());
        basket.update(|b| {
            if let Some(l)=b.iter_mut().find(|l|l.item.code==product.code&&l.options==options) {
                if l.count==99 { accepted=false; } else { l.count+=1; }
            } else if b.len()<100 { b.push(CartLine {item:product,count:1,options}); } else { accepted=false; }
        });
        notice.set(if accepted {String::new()}else{"Đã đạt giới hạn số lượng trong giỏ.".into()});
        accepted
    };

    view().flex_1().p_safe_area().bg(rgb(BG)).text_color(rgb(TEXT))
        .child(view().flex_1().w_full().max_w(px(1060.)).self_center().px(px(12.)).py(px(9.)).gap(px(8.))
            .child(view().flex_row().items_center().justify_between().rounded(px(18.)).p(px(11.)).bg(rgb(WHITE)).shadow_sm()
                .child(view().flex_row().gap(px(10.)).items_center().min_w(px(0.))
                    .child(view().w(px(40.)).h(px(40.)).rounded(px(13.)).bg(rgb(GREEN)).items_center().justify_center().child(strong("☕",21.,WHITE)))
                    .child(view().gap(px(2.)).child(strong("Sổ Đơn · Quầy cà phê",17.,TEXT)).child(label(format!("{} · {}",session.get().name(),session.get().role().label()),10.,GREEN))))
                .child(view().flex_row().gap(px(4.)).child((session.get().role()==Role::Manager).then(||cta("Quản lý",ACTIVE,GREEN,manager_home))).child(button().test_id("logout").on_press(logout).p(px(8.)).rounded(px(10.)).bg(rgb(ACTIVE)).child(strong("Ra",12.,GREEN)))))
            .child(when(move||print.get().is_none()&&!printer.message.get().is_empty(),move||
                view().rounded(px(9.)).px(px(10.)).py(px(4.)).bg(rgb(WHITE))
                    .child(label(printer.message.get(),12.,NAVY))))
            .child(dynamic(move || if let Some(slip)=print.get() {
                crate::print_ui::preview(print,slip)
            } else if let Some((item,existing))=edit.get() {
                let d=products.with(|rows|rows[item].clone());
                let opts=draft.get();
                let pct=move |field:&'static str,value:u8|
                    view().flex_row().gap(px(7.)).child(LEVELS.into_iter().map(move|level|
                        chip(format!("{field}-{level}"),format!("{level}%"),value==level,move||
                            draft.update(|o|if field=="sugar"{o.sugar=level}else{o.ice=level}))));
                view().flex_1().min_h(px(0.)).gap(px(8.))
                    .child(view().flex_row().justify_between().items_center()
                        .child(strong(d.name.clone(),20.,TEXT)).child(cta("Hủy",WHITE,NAVY,move||{edit.set(None);fault.set(String::new());})))
                    .child(scroll().flex_1().child(view().gap(px(9.)).p(px(12.)).rounded(px(14.)).bg(rgb(WHITE))
                        .child(strong("Kích cỡ",14.,TEXT))
                        .child(view().flex_row().gap(px(7.)).child(SIZES.into_iter().enumerate().map(|(i,size)|
                            chip(format!("size-{size}"),format!("{size} · {}",dong(d.prices[i])),
                                opts.size==i,move||draft.update(|o|o.size=i)))))
                        .child((d.category!=Category::Food).then(||view().gap(px(6.)).child(strong("Đường",14.,TEXT)).child(pct("sugar",opts.sugar))
                            .child(strong("Đá",14.,TEXT)).child(pct("ice",opts.ice))))
                        .child(strong("Topping (tùy chọn)",14.,TEXT))
                        .child(view().flex_row().flex_wrap().gap(px(7.)).child(d.toppings.iter()
                            .filter(|t|d.mask()&(1_i64<<t.id)!=0).map(|t| { let i=t.id;
                                chip(format!("topping-{i}"),format!("{} +{}",t.name,dong(t.price)),opts.toppings&(1_i64<<i)!=0,
                                    move||draft.update(|o|o.toppings^=1_i64<<i)) })))
                        .child(strong("Ghi chú của khách",14.,TEXT))
                        .child(input().test_id("customer-note").value(move||note.get()).on_change(move|s:&str|note.set(s.chars().take(200).collect()))
                            .placeholder("Ví dụ: Để riêng topping").min_h(px(44.)).rounded(px(10.)).px(px(10.))
                            .bg(rgb(BG)).text_color(rgb(TEXT)).placeholder_color(rgb(MUTED)))))
                    .child(when(move||!fault.get().is_empty(),move||label(fault.get(),13.,0xb42a29)))
                    .child(chip("save-options",format!("{} · {}",if existing.is_some(){"Lưu tùy chọn"}else{"Thêm vào giỏ"},dong(opts.price(&d))),
                        true,move||{
                            let mut options=draft.get();
                            options.note=note.get().trim().to_owned();
                            let saved=if let Some(i)=existing {
                                basket.update(|b|{b[i].item=d.clone();b[i].options=options;}); true
                            } else { add(item,options) };
                            if saved { edit.set(None);fault.set(String::new()); }
                            else { fault.set("Đã đạt giới hạn số lượng trong giỏ.".into()); }
                        })).into_element()
            } else if discounting.get() {
                view().flex_1().min_h(px(0.))
                    .child(scroll().flex_1().child(view().gap(px(10.))
                        .child(strong("Giảm giá cả đơn",20.,TEXT))
                        .child(view().flex_row().gap(px(6.))
                            .child(dynamic(move||chip("discount-percent","Phần trăm (%)",pct_mode.get(),move||{
                                if !pct_mode.get(){discount_entry.set(String::new());pct_mode.set(true);}fault.set(String::new());
                            })))
                            .child(dynamic(move||chip("discount-amount","Số tiền (₫)",!pct_mode.get(),move||{
                                if pct_mode.get(){discount_entry.set(String::new());pct_mode.set(false);}fault.set(String::new());
                            }))))
                        .child(input().test_id("discount-value").value(move||discount_entry.get())
                            .on_change(move|v:&str|discount_entry.set(v.to_owned()))
                            .placeholder("Nhập số nguyên").min_h(px(46.)).px(px(10.)).rounded(px(10.)).bg(rgb(WHITE)))
                        .child(dynamic(move||{
                            let gross=details(&basket.get()).1;let raw=discount_entry.get();
                            let preview=Discount::from_entry(pct_mode.get(),&raw).and_then(|d|d.price(gross));
                            view().gap(px(4.)).child(label(format!("Tiền hàng: {}",dong(gross)),14.,TEXT))
                                .child(label(if let Ok(p)=preview{format!("Giảm {} · Còn thu {}",dong(p.saved),dong(p.due))}
                                    else if raw.is_empty(){"Nhập mức giảm để tính số phải thu.".into()}else{"Mức giảm không hợp lệ.".into()},14.,GREEN))
                        }))
                        .child(when(move||!fault.get().is_empty(),move||label(fault.get(),13.,0xb42a29)))
                        .child(chip("apply-discount","Áp dụng giảm giá",true,move||{
                            match Discount::from_entry(pct_mode.get(),&discount_entry.get())
                                .and_then(|d|d.price(details(&basket.get()).1).map(|_|d)){
                                Ok(d)=>{discount.set(d);fault.set(String::new());discounting.set(false);},
                                Err(e)=>fault.set(e),
                            }
                        }))
                        .child(chip("clear-discount","Bỏ giảm giá",false,move||{
                            discount.set(Discount::None);fault.set(String::new());discounting.set(false);
                        }))
                        .child(chip("back-discount","Về thanh toán",false,move||{fault.set(String::new());discounting.set(false);}))))
                    .into_element()
            } else if holding.get() {
                let (count,gross)=details(&basket.get());
                let total=discount.get().price(gross).map(|p|dong(p.due)).unwrap_or_else(|_|"Cần sửa mức giảm".into());
                view().flex_1().gap(px(9.))
                    .child(strong("Giữ đơn chưa thanh toán",20.,TEXT))
                    .child(label(format!("{count} món · {total}"),14.,TEXT))
                    .child(input().test_id("held-name").value(move||held_name.get()).on_change(move|v:&str|held_name.set(v.to_owned()))
                        .placeholder("Tên gợi nhớ, ví dụ: Khách chờ bạn").min_h(px(44.)).px(px(10.)).rounded(px(10.)).bg(rgb(WHITE)))
                    .child(label("Đơn giữ chỉ hiển thị với tài khoản của bạn và chưa tính vào doanh thu.",13.,MUTED))
                    .child(when(move||!fault.get().is_empty(),move||label(fault.get(),13.,0xb42a29)))
                    .child(chip("confirm-hold","Lưu đơn giữ",true,move||{
                        match db.with(|d|d.hold_discounted(&session.get(),current_held.get(),&held_name.get(),&basket.get(),discount.get())){
                            Ok(id)=>{basket.set(Vec::new());discount.set(Discount::None);current_held.set(None);held_name.set(String::new());
                                holding.set(false);review.set(false);fault.set(String::new());notice.set(format!("Đã giữ đơn #{id:04}."));},
                            Err(e)=>fault.set(e),
                        }
                    }))
                    .child(chip("back-hold","Về thanh toán",false,move||{holding.set(false);fault.set(String::new());})).into_element()
            } else if held_queue.get() {
                let available=basket.get().is_empty()&&current_held.get().is_none();
                view().flex_1().min_h(px(0.)).gap(px(8.))
                    .child(strong("Đơn đang giữ",20.,TEXT))
                    .child(label(if available{"Chọn đơn để mở lại. Chưa thu tiền."}
                        else{"Giỏ đang có đơn. Hãy giữ hoặc xử lý đơn hiện tại trước khi mở đơn khác."},13.,MUTED))
                    .child(when(move||!fault.get().is_empty(),move||label(fault.get(),13.,0xb42a29)))
                    .child(scroll().flex_1().child(view().gap(px(8.)).child(match db.with(|d|d.held_list(&session.get())){
                        Err(e)=>label(e,14.,TEXT).into_element(),
                        Ok(rows) if rows.is_empty()=>label("Chưa có đơn giữ.",14.,MUTED).into_element(),
                        Ok(rows)=>view().gap(px(8.)).child(rows.into_iter().map(|row|{
                            let id=row.id;let name=if row.name.is_empty(){format!("Đơn giữ #{id:04}")}else{row.name};
                            view().p(px(10.)).rounded(px(12.)).bg(rgb(WHITE)).gap(px(5.))
                                .child(strong(name,15.,TEXT))
                                .child(label(format!("#{id:04} · {} món · {} · {}",row.count,dong(row.total),row.time),13.,MUTED))
                                .child(available.then(||chip(format!("resume-held-{id}"),"Mở lại đơn",true,move||{
                                    if !basket.get().is_empty()||current_held.get().is_some(){return;}
                                    match db.with(|d|d.open_held(&session.get(),id)){
                                        Ok((key,name,cart,saved_discount))=>{current_held.set(Some(key));held_name.set(name);basket.set(cart);discount.set(saved_discount);
                                            held_queue.set(false);payment.set(Payment::Cash);tender.set(String::new());fault.set(String::new());review.set(true);},
                                        Err(e)=>fault.set(e),
                                    }
                                })))
                        })).into_element(),
                    }))).into_element()
            } else if voiding.get() {
                view().flex_1().gap(px(9.))
                    .child(strong("Hủy đơn chưa thanh toán",20.,TEXT))
                    .child(label("Đơn sẽ không tính vào doanh thu. Lý do được lưu trong nhật ký.",13.,MUTED))
                    .child(label(format!("{} món · {}",details(&basket.get()).0,dong(details(&basket.get()).1)),15.,TEXT))
                    .child(input().test_id("void-reason").value(move||void_reason.get()).on_change(move|s:&str|void_reason.set(s.to_owned()))
                        .placeholder("Lý do hủy").min_h(px(46.)).px(px(10.)).rounded(px(10.)).bg(rgb(WHITE)))
                    .child(when(move||!fault.get().is_empty(),move||label(fault.get(),13.,0xb42a29)))
                    .child(chip("confirm-void","Xác nhận hủy đơn",true,move||{
                        match db.with(|d|d.void_cart(&session.get(),&basket.get(),&void_reason.get(),current_held.get())){
                            Ok(id)=>{basket.set(Vec::new());discount.set(Discount::None);current_held.set(None);held_name.set(String::new());review.set(false);voiding.set(false);notice.set(format!("Đã hủy đơn tạm #{id:04}."));fault.set(String::new());},
                            Err(e)=>fault.set(e),
                        }
                    }))
                    .child(chip("back-void","Quay lại",false,move||{voiding.set(false);fault.set(String::new());})).into_element()
            } else if archive.get() {
                scroll().flex_1().child(crate::portal::report(db,session,Some((print,printer)))).into_element()
            } else if review.get() {
                let gross=details(&basket.get()).1;
                let applied=discount.get();
                let price=applied.price(gross);
                let due=price.as_ref().ok().map(|p|p.due);
                view().flex_1().gap(px(9.))
                    .child(view().flex_row().justify_between().items_center()
                        .child(strong(if let Some(key)=current_held.get(){format!("Đơn giữ #{:04}",key.id)}else{"Thanh toán".into()},23.,TEXT))
                        .child(cta("Về thực đơn",WHITE,NAVY,move || {review.set(false);fault.set(String::new());})))
                    .child(scroll().flex_1().child(view().gap(px(8.)).p(px(2.))
                        .child(basket.get().into_iter().enumerate().map(|(i,l)|{
                            let editable=l.clone();
                            view().rounded(px(16.)).p(px(10.)).bg(rgb(WHITE)).gap(px(7.))
                                .child(label(l.details(),14.,TEXT))
                                .child(view().flex_row().items_center().gap(px(5.))
                                    .child(chip(format!("edit-line-{i}"),"Sửa tùy chọn",false,move||
                                        {if let Some((item,mask))=products.with(|rows|rows.iter().enumerate()
                                            .find(|(_,p)|p.code==editable.item.code).map(|(i,p)|(i,p.mask()))){
                                            note.set(editable.options.note.clone());let mut opts=editable.options.clone();opts.toppings&=mask;
                                            draft.set(opts);edit.set(Some((item,Some(i))));
                                        }else{fault.set("Món không còn bán. Thêm món thay thế rồi bỏ món cũ, hoặc hủy đơn.".into());}}))
                                    .child(cta("−",BG,NAVY,move || basket.update(|b| {
                                        if b[i].count==1 {
                                            if b.len()>1||current_held.get().is_none(){b.remove(i);if b.is_empty(){discount.set(Discount::None);}}
                                            else {fault.set("Dùng Hủy đơn để kết thúc đơn giữ.".into());}
                                        }else{b[i].count-=1;}
                                    })))
                                    .child(cta("+",BLUE,WHITE,move ||basket.update(|b|b[i].count=b[i].count.saturating_add(1).min(99)))))
                        }))))
                    .child(view().flex_row().flex_wrap().items_center().gap(px(6.))
                        .child(chip("open-discount",applied.label(),applied!=Discount::None,move||{
                            let (percent,value)=discount.get().entry();
                            pct_mode.set(percent);discount_entry.set(value);fault.set(String::new());discounting.set(true);
                        }))
                        .child((applied!=Discount::None).then(||{
                            match price{
                                Ok(p)=>label(format!("Tiền hàng: {} · Giảm: {}",dong(p.gross),dong(p.saved)),12.,NAVY).into_element(),
                                Err(e)=>label(e,12.,0xb42a29).into_element(),
                            }
                        })))
                    .child(view().rounded(px(16.)).p(px(12.)).bg(rgb(WHITE)).gap(px(8.))
                        .child(strong("Phương thức nhận tiền",14.,TEXT))
                        .child(view().flex_row().flex_wrap().gap(px(6.)).child([Payment::Cash,Payment::Transfer].into_iter().map(|p|{
                            let active=payment.get()==p;
                            cta(p.label(),if active { GREEN } else { BG },if active{WHITE}else{NAVY},move || payment.set(p))
                        })))
                        .child((payment.get()==Payment::Cash).then(||view().gap(px(3.))
                            .child(label("Tiền khách đưa (₫)",12.,MUTED))
                            .child(input().test_id("cash-tendered").value(move||tender.get()).on_change(move|v:&str|tender.set(v.to_owned()))
                                .placeholder("Để trống nếu khách đưa đủ").min_h(px(42.)).px(px(10.)).rounded(px(9.)).bg(rgb(BG)))
                            .child(dynamic(move|| {
                                let Some(total)=due else{return label("Sửa giảm giá để tính tiền thối.".to_owned(),13.,0xb42a29);}; let raw=tender.get();
                                let output=if raw.trim().is_empty(){dong(0)}else{match crate::operations::amount(&raw){
                                    Ok(n) if n>=total=>dong(n-total), Ok(n)=>format!("còn thiếu {}",dong(total-n)), Err(_)=>"số tiền không hợp lệ".into(),
                                }};
                                label(format!("Tiền thối: {output}"),13.,GREEN)
                            }))))
                        .child(label("Chỉ xác nhận sau khi đã nhận tiền. Không kết nối cổng thanh toán.",11.,MUTED)))
                    .child(when(move||!basket.get().is_empty(),move||
                        view().flex_row().flex_wrap().gap(px(6.))
                            .child(chip("direct-prebill","In tạm tính",false,move||quote(false)))
                            .child(chip("open-prebill","Xem tạm tính",false,move||quote(true)))
                            .child(chip("hold-cart","Giữ đơn",false,move||{fault.set(String::new());holding.set(true);}))
                            .child(chip("void-cart","Hủy đơn",false,move||{void_reason.set(String::new());fault.set(String::new());voiding.set(true);}))))
                    .child(when(move || !fault.get().is_empty(),move || label(fault.get(),13.,0xb42a29)))
                    .child(view().flex_row().items_center().justify_between().gap(px(8.)).rounded(px(15.)).bg(rgb(NAVY)).p(px(10.))
                        .child(view().gap(px(3.)).child(label("Tổng thanh toán",11.,0xc5d4eb)).child(strong(due.map(dong).unwrap_or_else(||"—".into()),21.,WHITE)))
                        .child(button().disabled(move||basket.get().is_empty()||due.is_none()).min_h(px(44.)).px(px(12.)).rounded(px(11.)).bg(rgb(GREEN)).child(strong("Xác nhận đã nhận",13.,WHITE)).on_press(move || {
                            let selected=basket.get();
                            let method=payment.get(); let raw=tender.get();
                            let given=if method==Payment::Cash&&!raw.trim().is_empty(){
                                match crate::operations::amount(&raw){Ok(n)=>Some(n),Err(e)=>{fault.set(e);return;}}
                            }else{None};
                            let reduction=discount.get();
                            let amount=match reduction.price(details(&selected).1){Ok(p)=>p.due,Err(e)=>{fault.set(e);return;}};
                            match db.with(|d|d.checkout_discounted(&session.get(),&selected,method,given,current_held.get(),reduction)) {
                                Ok(id)=>{printer.message.set(String::new());latest_paid.set(Some(id));basket.set(Vec::new());discount.set(Discount::None);current_held.set(None);held_name.set(String::new());review.set(false);fault.set(String::new());notice.set(format!("Đã lưu đơn #{id:04} · {}",dong(amount)));},
                                Err(e)=>fault.set(e),
                            }
                        }))).into_element()
            } else {
                view().flex_1().min_h(px(0.)).gap(px(8.))
                    .child(input().test_id("menu-search").value(move ||search.get()).on_change(move |s:&str|search.set(s.to_owned()))
                        .placeholder("Tìm món, mã món…").min_h(px(42.)).px(px(13.)).text_size(px(15.)).rounded(px(12.))
                        .text_color(rgb(TEXT)).placeholder_color(rgb(MUTED)).bg(rgb(WHITE)))
                    .child(view().flex_row().flex_wrap().gap(px(5.)).child([(None,"Tất cả"),(Some(Category::Coffee),"Cà phê"),(Some(Category::Tea),"Trà trái cây"),(Some(Category::Blend),"Đá xay"),(Some(Category::Food),"Món ăn")].into_iter().map(|(c,t)| {
                        cta(if c.is_none(){format!("{t} · {}",products.with(|r|r.len()))}else{t.to_string()},if c==category.get(){GOLD}else{WHITE},NAVY,move ||category.set(c))
                    })))
                    .child(when(move || !notice.get().is_empty(),move ||
                        view().rounded(px(10.)).p(px(9.)).bg(rgb(ACTIVE)).child(strong(notice.get(),13.,GREEN))))
                    .child(dynamic(move||latest_paid.get().map(|id|
                        view().flex_row().flex_wrap().gap(px(6.))
                            .child(chip("direct-paid-bill","In hóa đơn",false,move||paid(id,false)))
                            .child(chip("open-paid-bill","Xem hóa đơn",false,move||paid(id,true))))))
                    .child(scroll().flex_1().child(dynamic(move ||{
                        let q=folded(search.get().trim()); let c=category.get(); let selected=basket.get();
                        let matches=products.with(|rows|rows.clone()).into_iter().enumerate().filter(|(_,d)|
                            c.is_none_or(|category|category==d.category) && (q.is_empty() || folded(&d.name).contains(&q)||folded(&d.code).contains(&q))
                        ).collect::<Vec<_>>();
                        if matches.is_empty() {return view().p(px(18.)).child(label("Không tìm thấy món.",14.,MUTED)).into_element();}
                        let small=compact();
                        view().grid().grid_cols(3).gap(px(if small {6.}else{11.})).p(px(2.))
                            .child(matches.into_iter().map(|(i,d)|{
                                let n:u32=selected.iter().filter(|l|l.item.code==d.code).map(|l|u32::from(l.count)).sum();
                                view().min_w(px(0.)).gap(px(5.)).p(px(if small {6.}else{10.})).rounded(px(15.))
                                    .bg(rgb(if n>0{ACTIVE}else{WHITE})).border(px(1.)).border_color(rgb(if n>0{0x33a878}else{0xe1ebf4}))
                                    .shadow_xs()
                                    .child(view().w_full().h(px(if small {76.}else{112.})).items_center().justify_center()
                                        .child(svg(drink_art(d.art())).w_full().h(px(if small {76.}else{112.})).object_fit(ResizeMode::Contain)))

                                    .child(button().test_id(&format!("options-{}",d.code)).accessibility_label(Some(format!("Tùy chọn {}",d.name).into()))
                                        .min_h(px(44.)).rounded(px(8.)).bg(rgb(BG)).px(px(4.)).on_press(move || {
                                            note.set(String::new());draft.set(Options::default());edit.set(Some((i,None)));
                                        }).child(view().gap(px(2.)).child(strong(d.name.clone(),if small{12.}else{15.},TEXT))
                                            .child(label("Tùy chọn",10.,BLUE))))
                                    .child(view().flex_row().flex_wrap().items_center().justify_between().gap(px(4.))
                                        .child(view().gap(px(2.)).child(strong(dong(d.prices[1]),if small{11.}else{14.},GREEN))
                                            .child(when(move || n>0,move ||label(format!("Đã chọn {n}"),10.,GREEN))))
                                        .child(button().test_id(&d.code).accessibility_label(Some(format!("Thêm {}",d.name).into()))
                                            .w(px(36.)).h(px(36.)).rounded(px(10.)).items_center().justify_center().bg(rgb(BLUE))
                                            .active(|s|s.opacity(0.75)).on_press(move||{add(i,Options::default());}).child(strong("+",20.,WHITE))))
                            })).into_element()
                    })))
                    .child(view().flex_row().items_center().justify_between().gap(px(8.)).rounded(px(16.)).p(px(10.)).bg(rgb(NAVY)).shadow_md()
                        .child(view().gap(px(3.))
                            .child(text(move ||format!("{} món · Tại quầy",details(&basket.get()).0)).text_size(px(11.)).text_color(rgb(0xc5d4eb)))
                            .child(text(move ||dong(details(&basket.get()).1)).text_size(px(21.)).font_weight(FontWeight::BOLD).text_color(rgb(WHITE))))
                        .child(button().disabled(move || details(&basket.get()).0==0).min_h(px(44.)).rounded(px(12.)).px(px(12.))
                            .bg(move ||rgb(if details(&basket.get()).0==0 {0x33526a}else{GREEN})).active(|s|s.opacity(0.8))
                            .on_press(move || {payment.set(Payment::Cash);tender.set(String::new());review.set(true);})
                            .child(strong("Thanh toán",13.,WHITE)))).into_element()
            }))
            .child(when(move||print.get().is_none()&&!voiding.get()&&!holding.get()&&!discounting.get(),move||view().flex_row().gap(px(6.)).rounded(px(14.)).bg(rgb(WHITE)).p(px(5.)).shadow_sm()
                .child(view().flex_1().child(dynamic(move ||cta("Bán hàng",if !archive.get()&&!held_queue.get(){GREEN}else{WHITE},if !archive.get()&&!held_queue.get(){WHITE}else{NAVY},move ||{edit.set(None);fault.set(String::new());archive.set(false);held_queue.set(false);}))))
                .child(view().flex_1().child(dynamic(move||chip("held-list","Đơn giữ",held_queue.get(),move||{
                    edit.set(None);fault.set(String::new());archive.set(false);held_queue.set(true);
                }))))
                .child(view().flex_1().child(dynamic(move ||cta("Doanh thu ca",if archive.get(){GREEN}else{WHITE},if archive.get(){WHITE}else{NAVY},move ||{edit.set(None);fault.set(String::new());archive.set(true);held_queue.set(false);}))))))).into_element()
}
