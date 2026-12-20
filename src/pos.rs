use crate::discount::Discount;
use nsh_base::{button,input};
use nsh_core::prelude::*;
use crate::menu::folded;
use crate::orders::{dong,Orders,Payment};
use crate::customize::{CartLine,Options,LEVELS,SIZES};
use crate::auth::{Role,Session};
use crate::printing::Slip;
use crate::icons::{content,Icon};

const BG:u32=0xeaf3fa; const WHITE:u32=0xffffff; const NAVY:u32=0x13253c;
const TEXT:u32=0x112337; const MUTED:u32=0x52677d; const BLUE:u32=0x246bdf;
const GREEN:u32=0x128458; const ACTIVE:u32=0xe9faf2;

fn label(t:impl Into<SharedString>, n:f32, color:u32)->impl IntoElement {
    text(t.into()).text_size(px(n)).text_color(crate::theme::foreground(color))
}
fn strong(t:impl Into<SharedString>, n:f32, color:u32)->impl IntoElement {
    text(t.into()).text_size(px(n)).text_color(crate::theme::foreground(color)).font_weight(FontWeight::BOLD)
}
fn cta(id:&str,t:impl Into<SharedString>, bg:u32, fg:u32, f:impl Fn()+'static)->impl IntoElement {
    let title = t.into();
    button().accessibility_label(Some(title.clone())).min_h(px(44.)).min_w(px(44.)).px(px(9.)).py(px(6.)).rounded(px(11.))
        .items_center().justify_center().bg(crate::theme::surface(bg)).active(|s|s.opacity(0.75)).on_press(f)
        .child(content(id,title,fg,13.))
}

fn cash_change(due:i64,raw:&str)->(String,bool) {
    let given=if raw.trim().is_empty(){Ok(due)}else{crate::operations::amount(raw)};
    match given {
        Ok(n) if n>=due=>(format!("Tiền thối: {}",dong(n-due)),true),
        Ok(n)=>(format!("Còn thiếu: {}",dong(due-n)),false),
        Err(e)=>(e,false),
    }
}

pub(crate) fn details(cart:&[CartLine])->(u32,i64) {
    cart.iter().fold((0,0),|(n,total),l|(n+u32::from(l.count),total+l.options.price(&l.item)*i64::from(l.count)))
}

// The menu groups variants by product. Undo a quick add first, but never
// guess between two different customizations.
fn menu_line(cart: &[CartLine], code: &str) -> Option<usize> {
    let mut only = None;
    let mut count = 0;
    for (i, line) in cart.iter().enumerate().filter(|(_, l)| l.item.code == code) {
        if line.options == (Options{size:line.item.default_size(),..Options::default()}) {
            return Some(i);
        }
        only = Some(i);
        count += 1;
    }
    only.filter(|_| count == 1)
}

fn decrease(cart: &mut Vec<CartLine>, index: usize, held: bool) -> Result<(), &'static str> {
    if cart[index].count > 1 {
        cart[index].count -= 1;
    } else if held && cart.len() == 1 {
        return Err("Dùng Hủy đơn để kết thúc đơn giữ.");
    } else {
        cart.remove(index);
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Split { Quantity(u8), Singles }

fn split_line(cart: &mut Vec<CartLine>, index: usize, mode: Split) -> Result<(), &'static str> {
    let line = cart.get(index).ok_or("Không tìm thấy dòng món.")?;
    let count = line.count;
    let (amount, copies) = match mode {
        Split::Quantity(n) if n > 0 && n < count => (n, 1),
        Split::Singles if count > 1 => (1, count - 1),
        _ => return Err("Số lượng tách phải từ 1 đến ít hơn số món trên dòng."),
    };
    if cart.len() + usize::from(copies) > 100 {
        return Err("Không thể tách quá 100 dòng trong giỏ.");
    }
    let new_line = CartLine { count: amount, ..line.clone() };
    cart[index].count -= amount * copies;
    cart.splice(index + 1..index + 1, vec![new_line; usize::from(copies)]);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn coffee() -> CartLine {
        let mut db = Orders::open(None).unwrap();
        let manager = db.initialize("Manager", "193527").unwrap();
        let item = db.products(&manager).unwrap().into_iter().find(|p| p.code == "CF03").unwrap();
        CartLine { item, count: 1, options: Options::default() }
    }

    #[test]
    fn cash_change_tracks_amount_due() {
        assert_eq!(cash_change(35_000,"120000"),("Tiền thối: 85.000 ₫".into(),true));
        assert_eq!(cash_change(31_200,"12000"),("Còn thiếu: 19.200 ₫".into(),false));
        assert_eq!(cash_change(31_200,""),("Tiền thối: 0 ₫".into(),true));
    }

    #[test]
    fn split_keeps_totals_and_independent_notes() {
        let mut line = coffee();
        line.count = 5;
        line.options.note = "Ít đá".into();
        line.options.size = 2;
        let mut cart = vec![line];
        let before = details(&cart);
        split_line(&mut cart, 0, Split::Quantity(2)).unwrap();
        assert_eq!((cart[0].count, cart[1].count), (3, 2));
        cart[1].options.note = "Để riêng".into();
        split_line(&mut cart, 0, Split::Singles).unwrap();
        assert_eq!(cart.len(), 4);
        assert!(cart[..3].iter().all(|l| l.count==1 && l.options.note=="Ít đá"));
        assert_eq!(cart[3].options.note, "Để riêng");
        assert_eq!(details(&cart), before);
    }

    #[test]
    fn invalid_splits_leave_cart_intact() {
        let mut cart = vec![CartLine {count:3, ..coffee()}; 99];
        let before = cart.clone();
        for mode in [Split::Quantity(0), Split::Quantity(3), Split::Singles] {
            assert!(split_line(&mut cart, 0, mode).is_err());
            assert_eq!(cart, before);
        }
        split_line(&mut cart, 0, Split::Quantity(1)).unwrap();
        assert_eq!(cart.len(), 100);
        assert!(split_line(&mut cart, 1, Split::Singles).is_err());
    }

    #[test]
    fn minus_updates_total_and_protects_last_held_item() {
        let mut cart = vec![CartLine { count: 2, ..coffee() }];
        assert_eq!(details(&cart), (2, 70_000));
        decrease(&mut cart, 0, true).unwrap();
        assert_eq!(details(&cart), (1, 35_000));
        assert!(decrease(&mut cart, 0, true).is_err());
        assert_eq!(details(&cart), (1, 35_000));
        decrease(&mut cart, 0, false).unwrap();
        assert_eq!(details(&cart), (0, 0));
    }

    #[test]
    fn menu_minus_preserves_customizations_when_ambiguous() {
        let standard = coffee();
        let mut large = standard.clone();
        large.options.size = 2;
        let mut small = standard.clone();
        small.options.size = 0;
        let mut cart = vec![large.clone(), standard, small.clone()];
        let index = menu_line(&cart, "CF03").unwrap();
        decrease(&mut cart, index, false).unwrap();
        assert_eq!(cart, [large, small]);
        assert_eq!(menu_line(&cart, "CF03"), None);
        assert_eq!(menu_line(&cart[..1], "CF03"), Some(0));
        assert_eq!(menu_line(&cart, "CF02"), None);
    }
}
fn chip(id:impl AsRef<str>, title:impl Into<SharedString>, selected:bool, f:impl Fn()+'static)->impl IntoElement {
    photo_chip(id,title,None,selected,f)
}
fn photo_chip(id:impl AsRef<str>, title:impl Into<SharedString>, photo:Option<SharedString>, selected:bool, f:impl Fn()+'static)->impl IntoElement {
    let title = title.into();
    let toolbar = matches!(id.as_ref(), "open-discount" | "open-prebill" | "hold-cart" | "void-cart");
    button().test_id(id.as_ref()).accessibility_label(Some(title.clone())).min_h(px(44.)).min_w(px(44.)).px(px(if toolbar {0.} else {9.})).py(px(6.)).rounded(px(11.))
        .items_center().justify_center().bg(crate::theme::surface(if selected { BLUE } else { BG })).active(|s|s.opacity(0.75))
        .on_press(f).child(match photo {
            Some(src)=>Some(crate::catalog_ui::thumbnail(src,36.)),
            None if id.as_ref().starts_with("size-")=>Some(Icon::Tag.draw(if selected {WHITE}else{NAVY},16.)),
            None if id.as_ref().starts_with("topping-")=>Some(Icon::Topping.draw(if selected {WHITE}else{NAVY},16.)),
            None=>None,
        })
        .child(content(id.as_ref(),title,if selected { WHITE } else { NAVY },13.))
}

// Keep the cart under the signed-in session, not the lifetime of the POS page.
#[derive(Clone,Copy)]
pub(crate) struct SalesCart {
    basket: Signal<Vec<CartLine>>,
    current_held: Signal<Option<crate::held::HeldKey>>,
    held_name: Signal<String>,
    discount: Signal<Discount>,
    window_id: i64,
}

pub(crate) type CartState=(Vec<CartLine>,Option<crate::held::HeldKey>,String,Discount);
impl SalesCart {
    pub fn snapshot(self)->CartState{
        (self.basket.get_untracked(),self.current_held.get_untracked(),self.held_name.get_untracked(),self.discount.get_untracked())
    }
    pub fn restore(self,state:CartState){
        self.basket.set(state.0);self.current_held.set(state.1);self.held_name.set(state.2);self.discount.set(state.3);
    }
    pub fn new(db: Stored<Orders>, session: Stored<Session>) -> Self {
        use rand_core::RngCore;
        let cart = Self {
            basket: signal(Vec::new()), current_held: signal(None), held_name: signal(String::new()),
            discount: signal(Discount::None),
            window_id: rand_core::OsRng.next_u64() as i64,
        };
        if session.get().role()!=Role::Accountant {
            let publish = move || {
                let lines = cart.basket.get();
                let discount = cart.discount.get();
                // A failed preview update must never interfere with collecting a payment.
                if let Err(e) = db.with(|d|d.publish_cart(&session.get(),cart.window_id,&lines,discount)) {
                    eprintln!("Cart preview: {e}");
                }
            };
            effect(publish);
            set_interval(std::time::Duration::from_secs(15),move||{
                if !cart.basket.get_untracked().is_empty() { publish(); }
            });
        }
        cart
    }

    pub fn clear_preview(self,db:Stored<Orders>,session:Stored<Session>){
        self.clear_for(db,&session.get());
    }
    pub fn clear_for(self,db:Stored<Orders>,session:&Session){
        if session.role()!=Role::Accountant {
            let _=db.with(|d|d.publish_cart(session,self.window_id,&[],Discount::None));
        }
    }
}

pub fn front(db:Stored<Orders>, session:Stored<Session>, cart:SalesCart, logout:impl Fn()+Copy+'static, manager_home:impl Fn()+Copy+'static)->AnyElement {
    let shop_name=stored(db.with(|d|d.shop(&session.get())).map(|s|s.name).unwrap_or_default());
    let products=match db.with(|d|d.products(&session.get())) {
        Ok(rows)=>stored(rows.into_iter().filter(|p|p.active).collect::<Vec<_>>()),
        Err(e)=>return view().p_safe_area().p(px(18.)).child(label(e,15.,TEXT)).child(cta("back-menu","Quay lại",WHITE,NAVY,logout)).into_element(),
    };
    let SalesCart {basket,current_held,held_name,discount,..}=cart;
    let search=signal(String::new());
    let groups=match db.with(|d|d.catalog_groups(&session.get())){
        Ok(groups)=>stored(groups),
        Err(e)=>return label(e,14.,TEXT).into_element(),
    };
    let category=signal(None::<i64>); let archive=signal(false);
    let auto_name=signal(String::new());
    let held_queue=signal(false);
    #[derive(Clone,Copy,PartialEq,Eq)]
    enum Sheet { Discount, Payment, Hold, Void, Split(usize) }
    const VOID_REASONS:[&str;4]=["Khách đổi ý","Nhập sai món","Đơn bị trùng","Hết món"];
    let sheet=signal(None::<Sheet>);
    let split_count=signal(String::new());
    let pct_mode=signal(true);let discount_entry=signal(String::new());
    let review=signal(false); let payment=signal(Payment::Transfer);

    let tender=signal(String::new()); let void_reason=signal(String::new());
    let notice=signal(String::new()); let fault=signal(String::new());
    let return_to_menu=move||{sheet.set(None);review.set(false);fault.set(String::new());};
    let reset_payment=move||{sheet.set(None);payment.set(Payment::Transfer);tender.set(String::new());};
    let compact=move || window().width.0 < 550.;
    let edit=signal(None::<(usize,Option<usize>)>);
    let draft=signal(Options::default());
    let note=signal(String::new());
    let print=signal(None::<Slip>);
    let printer=crate::print_ui::PrintState::new();
    let quote=move ||{
        let cart=basket.get();
        if cart.is_empty(){return;}
        let price=match discount.get().price(details(&cart).1){Ok(p)=>p,Err(e)=>{fault.set(e);return;}};
        match db.with(|d|d.quote_header(&session.get())){
            Ok((shop,time))=>{
                let slip=Slip::quote_priced(&cart,session.get().name(),price,&shop,&time);
                print.set(Some(slip));
            }
            Err(e)=>printer.message.set(e),
        }
    };
    let subtract = move |i: usize| {
        basket.update(|cart| {
            let result = decrease(cart, i, current_held.get().is_some());
            if cart.is_empty() { reset_payment();discount.set(Discount::None); }
            let message = result.err().unwrap_or_default().to_owned();
            if review.get() { fault.set(message); } else { notice.set(message); }
        });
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

    let on_sales_screen = move || print.get().is_none() && edit.get().is_none()
        && !held_queue.get()
        && !archive.get();
    view().flex_1().p_safe_area().bg(crate::theme::surface(BG)).text_color(crate::theme::foreground(TEXT))
        .child(view().flex_1().w_full().max_w(px(1060.)).self_center().px(px(12.)).py(px(9.)).gap(px(8.))
            .child(when(move||!archive.get(),move||view().flex_row().items_center().gap(px(8.)).rounded(px(16.)).p(px(7.)).bg(crate::theme::surface(WHITE)).shadow_sm()
                .child(dynamic(move || {
                    let sales = on_sales_screen();
                    let menu = sales && !review.get();
                    let checkout = sales && review.get();
                    let small = compact();
                    view().flex_1().min_w(px(0.)).flex_row().items_center().gap(px(8.))
                        .child((!checkout || !small).then(|| view().w(px(40.)).h(px(40.)).rounded(px(13.)).bg(crate::theme::surface(GREEN)).items_center().justify_center().child(Icon::Cart.draw(WHITE,24.))))
                        .child((!sales || !small).then(|| view().min_w(px(0.)).max_w(px(210.)).gap(px(2.))
                            .child(strong(shop_name.get(),17.,TEXT))
                            .child(label(format!("{} · {}",session.get().name(),session.get().role().label()),10.,GREEN))))
                        .child(checkout.then(|| {
                            let title = if let Some(key) = current_held.get() {
                                format!("Đơn giữ #{:04}", key.id)
                            } else {
                                "Thanh toán".to_owned()
                            };
                            view().flex_1().min_w(px(0.)).flex_row().items_center().gap(px(10.))
                                .child(strong(title,if small {18.} else {21.},TEXT))
                                .child(small.then(||view().flex_1().items_end().child(label(shop_name.get(),12.,MUTED))))
                        }))
                        .child(menu.then(|| view().flex_1().min_w(px(0.)).flex_row().items_center().rounded(px(11.)).bg(crate::theme::surface(BG)).px(px(10.)).gap(px(6.))
                            .child(Icon::Search.draw(MUTED,18.))
                            .child(input().text_color(crate::theme::foreground(0x13253c)).placeholder_color(crate::theme::hint(0x52677d)).test_id("menu-search").flex_1().min_w(px(0.)).min_h(px(44.))
                                .value(move ||search.get()).on_change(move |s:&str|search.set(s.to_owned()))
                                .placeholder(if window().width.0 < 370. {"Tìm sản phẩm…"} else {"Tìm tên, mã sản phẩm…"})
                                .text_size(px(14.)).text_color(crate::theme::foreground(TEXT)).placeholder_color(crate::theme::hint(MUTED)).bg(crate::theme::surface(BG)))))
                }))
                ))
            .child(when(move||print.get().is_none()&&!printer.message.get().is_empty(),move||
                view().rounded(px(9.)).px(px(10.)).py(px(4.)).bg(crate::theme::surface(WHITE))
                    .child(label(printer.message.get(),12.,NAVY))))
            .child(dynamic(move || if let Some(slip)=print.get() {
                crate::print_ui::preview(print,slip,move|current|printer.send(db,session,current))
            } else if let Some((item,existing))=edit.get() {
                let d=products.with(|rows|rows[item].clone());
                let opts=draft.get();
                let pct=move |field:&'static str,value:u8|
                    view().flex_row().gap(px(7.)).child(LEVELS.into_iter().map(move|level|
                        chip(format!("{field}-{level}"),format!("{level}%"),value==level,move||
                            draft.update(|o|if field=="sugar"{o.sugar=level}else{o.ice=level}))));
                view().flex_1().min_h(px(0.)).gap(px(8.))
                    .child(strong(d.name.clone(),20.,TEXT))
                    .child(scroll().flex_1().child(view().gap(px(9.)).p(px(12.)).rounded(px(14.)).bg(crate::theme::surface(WHITE))
                        .child(strong("Đơn vị / kích cỡ",14.,TEXT))
                        .child(view().flex_row().flex_wrap().gap(px(7.)).child(SIZES.into_iter().enumerate().filter(|(i,_)|d.sells_size(*i)).map(|(i,size)|
                            photo_chip(format!("size-{size}"),format!("{} · {}",d.size_names[i],dong(d.prices[i])),d.size_photos[i].clone(),
                                opts.size==i,move||draft.update(|o|o.size=i)))))
                        .child(d.category.has_sugar_ice().then(||view().gap(px(6.)).child(strong("Đường",14.,TEXT)).child(pct("sugar",opts.sugar))
                            .child(strong("Đá",14.,TEXT)).child(pct("ice",opts.ice))))
                        .child((d.mask()!=0).then(||strong("Topping (tùy chọn)",14.,TEXT)))
                        .child(view().flex_row().flex_wrap().gap(px(7.)).child(d.toppings.iter()
                            .filter(|t|d.mask()&(1_i64<<t.id)!=0).map(|t| { let i=t.id;
                                photo_chip(format!("topping-{i}"),format!("{} +{}",t.name,dong(t.price)),t.photo.clone(),opts.toppings&(1_i64<<i)!=0,
                                    move||draft.update(|o|o.toppings^=1_i64<<i)) })))
                        .child(strong("Ghi chú của khách",14.,TEXT))
                        .child(input().text_color(crate::theme::foreground(0x13253c)).placeholder_color(crate::theme::hint(0x52677d)).test_id("customer-note").value(move||note.get()).on_change(move|s:&str|note.set(s.chars().take(200).collect()))
                            .placeholder(if d.mask()!=0 {"Ví dụ: Để riêng topping"}else{"Ví dụ: Đóng gói riêng"}).min_h(px(44.)).rounded(px(10.)).px(px(10.))
                            .bg(crate::theme::surface(BG)).text_color(crate::theme::foreground(TEXT)).placeholder_color(crate::theme::hint(MUTED)))))
                    .child(when(move||!fault.get().is_empty(),move||label(fault.get(),13.,0xb42a29)))
                    .child(view().flex_row().gap(px(6.))
                        .child(chip("cancel-options","Hủy",false,move||{edit.set(None);fault.set(String::new());}))
                        .child(view().flex_1().child(chip("save-options",format!("{} · {}",if existing.is_some(){"Lưu tùy chọn"}else{"Thêm vào giỏ"},dong(opts.price(&d))),
                        true,move||{
                            let mut options=draft.get();
                            if !d.sells_size(options.size){fault.set("Chọn lại đơn vị đang bán.".into());return;}
                            options.note=note.get().trim().to_owned();
                            let saved=if let Some(i)=existing {
                                basket.update(|b|{b[i].item=d.clone();b[i].options=options;}); true
                            } else { add(item,options) };
                            if saved { edit.set(None);fault.set(String::new()); }
                            else { fault.set("Đã đạt giới hạn số lượng trong giỏ.".into()); }
                        })))).into_element()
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
                            view().p(px(10.)).rounded(px(12.)).bg(crate::theme::surface(WHITE)).gap(px(5.))
                                .child(strong(name,15.,TEXT))
                                .child(label(format!("#{id:04} · {} món · {} · {}",row.count,dong(row.total),row.time),13.,MUTED))
                                .child(available.then(||chip(format!("resume-held-{id}"),"Mở lại đơn",true,move||{
                                    if !basket.get().is_empty()||current_held.get().is_some(){return;}
                                    match db.with(|d|d.open_held(&session.get(),id)){
                                        Ok((key,name,cart,saved_discount))=>{current_held.set(Some(key));held_name.set(name);basket.set(cart);discount.set(saved_discount);
                                            held_queue.set(false);reset_payment();fault.set(String::new());review.set(true);},
                                        Err(e)=>fault.set(e),
                                    }
                                })))
                        })).into_element(),
                    }))).into_element()
            } else if archive.get() {
                scroll().flex_1().child(crate::portal::report(db,session,Some((print,printer)))).into_element()
            } else if review.get() {
                let gross=details(&basket.get()).1;
                let applied=discount.get();
                let price=applied.price(gross);
                let due=price.as_ref().ok().map(|p|p.due);
                let expanded = sheet.get()==Some(Sheet::Payment);
                let editing_discount = sheet.get()==Some(Sheet::Discount);
                let can_confirm = !editing_discount && due.is_some() && !basket.get().is_empty();
                let method = payment.get();
                let splitting=matches!(sheet.get(),Some(Sheet::Split(_)));
                let body=view().flex_1().gap(px(9.))
                    .child(scroll().flex_1().child(view().gap(px(8.)).p(px(2.))
                        .child(basket.get().into_iter().enumerate().map(|(i,l)|{
                            let toppings=l.options.topping_names(&l.item);
                            let total=dong(i64::from(l.count)*l.options.price(&l.item));
                            let summary=view().flex_1().min_w(px(0.)).gap(px(3.))
                                .child(view().flex_row().flex_wrap().items_center().gap(px(5.))
                                    .child(strong(l.item.name.clone(),15.,TEXT))
                                    .child(label(format!("×{} · {total}",l.count),13.,GREEN)))
                                .child(label(l.options.base_description(&l.item),12.,MUTED))
                                .child((!toppings.is_empty()).then(||view().flex_row().items_center().gap(px(4.))
                                    .child(Icon::Topping.draw(BLUE,16.))
                                    .child(view().flex_1().min_w(px(0.)).child(label(toppings,13.,BLUE)))))
                                .child((!l.options.note.is_empty()).then(||label(format!("Ghi chú: {}",l.options.note),13.,TEXT)));
                            let photo=products.with(|rows|rows.iter().find(|p|p.code==l.item.code).and_then(|p|p.photo.clone()));
                            let image=crate::catalog_ui::art(&l.item,photo,Some(48.),46.);
                            let can_split=l.count>1;
                            let editable=l;
                            let controls=view().flex_row().items_center().gap(px(5.))
                                    .child(can_split.then(||chip(format!("split-line-{i}"),"Tách dòng",false,move||{
                                        split_count.set("1".into());fault.set(String::new());sheet.set(Some(Sheet::Split(i)));
                                    })))
                                    .child(chip(format!("edit-line-{i}"),"Sửa tùy chọn",false,move||
                                        {if let Some((item,mask))=products.with(|rows|rows.iter().enumerate()
                                            .find(|(_,p)|p.code==editable.item.code).map(|(i,p)|(i,p.mask()))){
                                            note.set(editable.options.note.clone());let mut opts=editable.options.clone();opts.toppings&=mask;
                                            draft.set(opts);edit.set(Some((item,Some(i))));
                                        }else{fault.set("Món không còn bán. Thêm món thay thế rồi bỏ món cũ, hoặc hủy đơn.".into());}}))
                                    .child(cta("quantity-minus","Giảm số lượng",BG,NAVY,move || subtract(i)))
                                    .child(cta("quantity-add","Tăng số lượng",BLUE,WHITE,move ||basket.update(|b|b[i].count=b[i].count.saturating_add(1).min(99))));
                            let row=view().rounded(px(14.)).p(px(8.)).bg(crate::theme::surface(WHITE)).gap(px(7.));
                            if splitting || matches!(sheet.get(),Some(Sheet::Hold|Sheet::Void)) {
                                row.flex_row().items_center().child(image).child(summary)
                            } else if window().width.0 < if can_split {435.} else {395.} {
                                row.child(view().flex_row().items_center().gap(px(7.)).child(image).child(summary))
                                    .child(view().flex_row().justify_end().child(controls))
                            } else {
                                row.flex_row().items_center().child(image).child(summary).child(controls)
                            }
                        }))));
                if sheet.get()==Some(Sheet::Void) {
                    return body.child(view().rounded(px(16.)).p(px(12.)).bg(crate::theme::surface(WHITE)).gap(px(8.))
                        .child(strong("Hủy đơn chưa thanh toán",16.,TEXT))
                        .child(label(format!("{} món · {}",details(&basket.get()).0,dong(due.unwrap_or(gross))),14.,TEXT))
                        .child(label("Lý do sẽ được lưu trong nhật ký. Đơn này không tính vào doanh thu.",13.,MUTED))
                        .child(view().grid().grid_cols(2).gap(px(5.)).child(VOID_REASONS.into_iter().enumerate().map(|(i,name)|
                            dynamic(move||chip(format!("void-reason-{i}"),name,void_reason.get()==name,move||{
                                void_reason.set(name.to_owned());fault.set(String::new());
                            })))))
                        .child(input().text_color(crate::theme::foreground(0x13253c)).placeholder_color(crate::theme::hint(0x52677d)).test_id("void-reason").value(move||void_reason.get()).on_change(move|s:&str|{void_reason.set(s.to_owned());fault.set(String::new());})
                            .placeholder("Lý do hủy").min_h(px(44.)).px(px(10.)).rounded(px(10.)).bg(crate::theme::surface(BG)))
                        .child(when(move||!fault.get().is_empty(),move||label(fault.get(),13.,0xb42a29)))
                        .child(view().grid().grid_cols(2).gap(px(6.))
                            .child(chip("back-void","Quay lại",false,move||{sheet.set(None);fault.set(String::new());}))
                            .child(button().test_id("confirm-void").accessibility_label(Some("Xác nhận hủy đơn".into()))
                                .min_h(px(44.)).items_center().justify_center().rounded(px(10.)).bg(crate::theme::surface(0xb42a29))
                                .child(content("confirm-void","Hủy đơn".into(),WHITE,13.)).on_press(move||{
                                    match db.with(|d|d.void_cart(&session.get(),&basket.get(),&void_reason.get(),current_held.get())){
                                        Ok(id)=>{reset_payment();basket.set(Vec::new());discount.set(Discount::None);
                                            current_held.set(None);held_name.set(String::new());return_to_menu();
                                            notice.set(format!("Đã hủy đơn tạm #{id:04}."));},
                                        Err(e)=>fault.set(e),
                                    }
                                })))).into_element();
                }
                if sheet.get()==Some(Sheet::Hold) {
                    let count=details(&basket.get()).0;
                    return body.child(view().rounded(px(16.)).p(px(12.)).bg(crate::theme::surface(WHITE)).gap(px(7.))
                        .child(view().flex_row().items_center().justify_between()
                            .child(strong("Giữ đơn",15.,TEXT))
                            .child(strong(format!("{count} món · {}",due.map(dong).unwrap_or_else(||"—".into())),14.,GREEN)))
                        .child(input().text_color(crate::theme::foreground(0x13253c)).placeholder_color(crate::theme::hint(0x52677d)).test_id("held-name").value(move||held_name.get()).max_length(60u32)
                            .on_change(move|v:&str|held_name.set(v.to_owned())).placeholder("Tên đơn giữ")
                            .min_h(px(44.)).px(px(10.)).rounded(px(10.)).bg(crate::theme::surface(BG)))
                        .child(label("Đơn giữ chưa tính vào doanh thu.",12.,MUTED))
                        .child(when(move||!fault.get().is_empty(),move||label(fault.get(),13.,0xb42a29)))
                        .child(view().grid().grid_cols(2).gap(px(6.))
                            .child(chip("back-hold","Về thanh toán",false,move||{sheet.set(None);fault.set(String::new());}))
                            .child(view().flex_1().child(chip("confirm-hold","Lưu đơn giữ",true,move||{
                                let name=held_name.get();
                                // Resolve untouched names from the committed row ID, even if another till saved first.
                                let label=if name==auto_name.get(){""}else{name.trim()};
                                match db.with(|d|d.hold_discounted(&session.get(),current_held.get(),label,&basket.get(),discount.get())){
                                    Ok(id)=>{reset_payment();basket.set(Vec::new());discount.set(Discount::None);
                                        current_held.set(None);held_name.set(String::new());return_to_menu();
                                        notice.set(format!("Đã giữ đơn #{id:04}."));},
                                    Err(e)=>fault.set(e),
                                }
                            }))))).into_element();
                }
                if let Some(Sheet::Split(index))=sheet.get() {
                    let lines=basket.get();
                    let line=&lines[index];
                    let split=move|mode:Split|{
                        basket.update(|cart|match split_line(cart,index,mode){
                            Ok(())=>{sheet.set(None);fault.set(String::new());},
                            Err(e)=>fault.set(e.into()),
                        });
                    };
                    return body.child(view().rounded(px(16.)).p(px(12.)).bg(crate::theme::surface(WHITE)).gap(px(8.))
                        .child(view().flex_row().items_center().gap(px(6.))
                            .child(Icon::Split.draw(BLUE,21.))
                            .child(view().flex_1().min_w(px(0.)).child(strong(format!("Tách dòng · {} ×{}",line.item.name,line.count),15.,TEXT)))
                        )
                        .child(label(format!("Số lượng chuyển sang dòng mới (1–{})",line.count-1),13.,MUTED))
                        .child(view().flex_row().gap(px(6.))
                            .child(input().text_color(crate::theme::foreground(0x13253c)).placeholder_color(crate::theme::hint(0x52677d)).test_id("split-count").keyboard_type(KeyboardType::Number).flex_1().min_w(px(0.)).min_h(px(44.)).px(px(10.)).rounded(px(10.)).bg(crate::theme::surface(BG))
                                .value(move||split_count.get()).on_change(move|v:&str|{if v.bytes().all(|c|c.is_ascii_digit()){split_count.set(v.to_owned());fault.set(String::new());}}))
                            .child(chip("split-quantity","Tách dòng",true,move||{
                                split(Split::Quantity(split_count.get().trim().parse().unwrap_or(0)));
                            })))
                        .child(view().flex_row().gap(px(6.))
                            .child(chip("close-split","Đóng",false,move||{fault.set(String::new());sheet.set(None);}))
                            .child(view().flex_1().child(chip("split-all","Tách lẻ từng món",false,move||split(Split::Singles)))))
                        .child(when(move||!fault.get().is_empty(),move||label(fault.get(),13.,0xb42a29)))
                    ).into_element();
                }
                body.child(editing_discount.then(||view().rounded(px(16.)).p(px(12.)).bg(crate::theme::surface(WHITE)).gap(px(8.))
                        .child(view().flex_row().items_center().justify_between()
                            .child(strong("Giảm giá cả đơn",14.,TEXT))
                            .child(label(format!("Tiền hàng: {}",dong(gross)),12.,MUTED)))
                        .child(view().flex_row().flex_wrap().items_center().gap(px(6.))
                            .child(dynamic(move||chip("discount-percent","Phần trăm",pct_mode.get(),move||{
                                if !pct_mode.get(){discount_entry.set(String::new());pct_mode.set(true);}fault.set(String::new());
                            })))
                            .child(dynamic(move||chip("discount-amount","Số tiền",!pct_mode.get(),move||{
                                if pct_mode.get(){discount_entry.set(String::new());pct_mode.set(false);}fault.set(String::new());
                            })))
                            .child((applied!=Discount::None).then(||chip("clear-discount","Bỏ giảm giá",false,move||{
                                discount.set(Discount::None);fault.set(String::new());sheet.set(None);
                            }))))
                        .child(dynamic(move||if pct_mode.get() {
                            view().flex_row().items_center().gap(px(6.))
                                .child(["10","20","50"].into_iter().map(move|rate|
                                    dynamic(move||chip(format!("discount-preset-{rate}"),format!("{rate}%"),
                                        discount_entry.get()==rate,move||discount_entry.set(rate.to_owned())))))
                                .child(input().text_color(crate::theme::foreground(0x13253c)).placeholder_color(crate::theme::hint(0x52677d)).test_id("discount-value").keyboard_type(KeyboardType::Number)
                                    .flex_1().min_w(px(0.)).value(move||discount_entry.get())
                                    .on_change(move|v:&str|{if v.bytes().all(|c|c.is_ascii_digit()){discount_entry.set(v.to_owned());}})
                                    .placeholder(if window().width.0<390.{"Khác"}else{"Tùy chỉnh"}).min_h(px(44.)).px(px(8.)).rounded(px(10.)).bg(crate::theme::surface(BG)))
                                .child(strong("%",15.,TEXT))
                        } else {crate::money::field("discount-value",discount_entry,"Nhập mức giảm")}))
                        .child(view().flex_row().items_center().gap(px(6.))
                            .child(view().flex_1().min_w(px(0.)).child(dynamic(move||{
                                let raw=discount_entry.get();
                                match Discount::from_entry(pct_mode.get(),&raw).and_then(|d|d.price(gross)){
                                    Ok(p)=>label(format!("Giảm {} · Còn thu {}",dong(p.saved),dong(p.due)),13.,GREEN),
                                    Err(_) if raw.is_empty()=>label("Nhập mức giảm để tính số phải thu.".to_owned(),13.,MUTED),
                                    Err(e)=>label(e,13.,0xb42a29),
                                }
                            })))
                            .child(chip("apply-discount","Áp dụng",true,move||{
                                if let Ok(d)=Discount::from_entry(pct_mode.get(),&discount_entry.get())
                                    .and_then(|d|d.price(details(&basket.get()).1).map(|_|d)){
                                    discount.set(d);fault.set(String::new());sheet.set(None);
                                }
                            })))))
                    .child(expanded.then(||view().rounded(px(16.)).p(px(10.)).bg(crate::theme::surface(WHITE)).gap(px(6.))
                        .child(strong("Phương thức nhận tiền",14.,TEXT))
                        .child(view().grid().grid_cols(if window().width.0<630.{2}else{4}).gap(px(5.))
                            .child([("pay-transfer",Payment::Transfer),("pay-cash",Payment::Cash),("pay-card",Payment::Card),("pay-mixed",Payment::Mixed)].into_iter().map(|(id,p)|{
                                let active=method==p;
                                let title=if window().width.0<405. && p==Payment::Transfer {"CK / QR"}else{p.label()};
                                cta(id,title,if active { GREEN } else { BG },if active{WHITE}else{NAVY},move ||{
                                    payment.set(p);fault.set(String::new());
                                })
                            })))
                        .child(matches!(method,Payment::Cash|Payment::Mixed).then(||view().gap(px(3.))
                            .child(label("Tiền mặt khách đưa",12.,MUTED))
                            .child(crate::money::field("cash-tendered",tender,if method==Payment::Mixed{"Nhập phần tiền mặt"}else{"Để trống nếu khách đưa đủ"}))))
                        .child(view().flex_row().items_center().gap(px(6.))
                            .child(view().flex_1().min_w(px(0.)).gap(px(3.))
                                .child(matches!(method,Payment::Cash|Payment::Mixed).then(||dynamic(move|| {
                                    let Some(total)=due else{return label("Sửa giảm giá để tính tiền.".to_owned(),13.,0xb42a29);};
                                    let raw=tender.get();
                                    if method==Payment::Mixed {
                                        return match method.card_amount(total,crate::operations::amount(&raw).ok()){
                                            Ok(card)=>label(format!("Cần quẹt thẻ: {}",dong(card)),13.,GREEN),
                                            Err(e)=>label(e,13.,0xb42a29),
                                        };
                                    }
                                    let (message,enough)=cash_change(total,&raw);
                                    label(message,13.,if enough{GREEN}else{0xb42a29})
                                })))
                                .child(label("Chỉ xác nhận khi đã nhận đủ tiền.",11.,MUTED)))
                            .child(chip("apply-payment","Áp dụng",true,move||{
                                if method==Payment::Mixed && due.is_none_or(|total|method.card_amount(total,crate::operations::amount(&tender.get()).ok()).is_err()){return;}
                                sheet.set(None);
                            })))))
                    .child((!editing_discount && applied!=Discount::None).then(|| match &price {
                        Ok(p) => view().flex_row().flex_wrap().items_center().gap(px(6.))
                            .child(label(applied.label(),13.,GREEN))
                            .child(label(format!("Tiền hàng: {} · Giảm: {}",dong(p.gross),dong(p.saved)),12.,NAVY)).into_element(),
                        Err(e) => label(e.clone(),13.,0xb42a29).into_element(),
                    }))
                    .child(when(move||!basket.get().is_empty(),move||
                        view().grid().grid_cols(if window().width.0<330. {3}else{5}).gap(px(if compact(){2.}else{4.})).bg(crate::theme::surface(WHITE)).rounded(px(12.)).p(px(4.))
                            .child(chip("open-discount","Giảm giá",editing_discount||applied!=Discount::None,move||{
                                let (percent,value)=discount.get().entry();
                                pct_mode.set(percent);discount_entry.set(value);fault.set(String::new());sheet.set((!editing_discount).then_some(Sheet::Discount));
                            }))
                            .child(dynamic(move||{
                                let raw=tender.get();
                                let given=if raw.trim().is_empty() && method==Payment::Cash {due}else{crate::operations::amount(&raw).ok()};
                                let color=if expanded {WHITE}else{NAVY};
                                let cash=matches!(method,Payment::Cash|Payment::Mixed);
                                let title=match method{
                                    Payment::Mixed=>"TM + thẻ",
                                    Payment::Transfer if window().width.0<670.=>"CK / QR",
                                    _=>method.label(),
                                };
                                let amount=given.map(dong).unwrap_or_else(||"—".into());
                                let name=if cash {format!("{} · Khách đưa: {amount}",method.label())}else{method.label().to_owned()};
                                button().test_id("payment-options").accessibility_label(Some(name.into()))
                                    .min_h(px(44.)).rounded(px(11.)).items_center().justify_center().bg(crate::theme::surface(if expanded{BLUE}else{BG}))
                                    .on_press(move||{fault.set(String::new());sheet.set((!expanded).then_some(Sheet::Payment));})
                                    .child(view().items_center().gap(px(1.))
                                        .child(Icon::payment(method).draw(color,if cash{16.}else{20.}))
                                        .child(strong(title,if cash{10.}else{11.},color))
                                        .child(cash.then(||strong(amount,10.,color))))
                            }))
                            .child(chip("open-prebill","In Phiếu",false,quote))
                            .child(chip("hold-cart","Giữ đơn",false,move||{
                                fault.set(String::new());
                                if let Some(key)=current_held.get() {
                                    auto_name.set(format!("Giữ Đơn #{}",key.id));
                                } else {
                                    match db.with(|d|d.next_hold_name(&session.get())){
                                        Ok(name)=>{auto_name.set(name.clone());held_name.set(name);},
                                        Err(e)=>{fault.set(e);return;}
                                    }
                                }
                                sheet.set(Some(Sheet::Hold));
                            }))
                            .child(chip("void-cart","Hủy đơn",false,move||{void_reason.set(VOID_REASONS[0].into());fault.set(String::new());sheet.set(Some(Sheet::Void));}))))
                    .child(when(move || !editing_discount && !fault.get().is_empty(),move || label(fault.get(),13.,0xb42a29)))
                    .child(view().flex_row().items_center().justify_between().gap(px(8.)).rounded(px(15.)).bg(crate::theme::surface(NAVY)).p(px(10.))
                        .child(view().flex_1().min_w(px(0.)).gap(px(3.))
                            .child(dynamic(move||if method==Payment::Cash && due.is_some() {
                                let (message,enough)=cash_change(due.unwrap(),&tender.get());
                                view().flex_row().flex_wrap().gap(px(5.)).items_center()
                                    .child(label("Tiền mặt",11.,0xc5d4eb))
                                    .child(strong(message,11.,if enough{0x79efc0}else{0xffb9ac})).into_element()
                            } else {label(if method==Payment::Mixed {
                                let cash=crate::operations::amount(&tender.get()).ok();
                                due.and_then(|n|method.card_amount(n,cash).ok())
                                    .map(|card|format!("Thẻ: {}",dong(card))).unwrap_or_else(||"Kiểm tra tiền mặt".into())
                            } else if expanded {"Tổng thanh toán".to_owned()} else {method.label().to_owned()},11.,0xc5d4eb).into_element()}))
                            .child(strong(due.map(dong).unwrap_or_else(||"—".into()),21.,WHITE)))
                        .child(button().test_id("add-more-items").accessibility_label(Some("Thêm món".into()))
                            .min_w(px(44.)).min_h(px(44.)).rounded(px(11.)).bg(crate::theme::surface(0x28435e)).items_center().justify_center()
                            .on_press(return_to_menu).child(view().items_center().gap(px(1.)).px(px(7.))
                                .child(Icon::Add.draw(WHITE,19.))
                                .child((window().width.0>=430.).then(||strong("Thêm món",10.,WHITE)))))
                        .child(button().disabled(move||!can_confirm).min_h(px(44.)).px(px(12.)).rounded(px(11.)).bg(crate::theme::surface(if can_confirm {GREEN}else{0x666a70})).accessibility_label(Some("Xác nhận đã nhận".into())).items_center().justify_center().child(content("confirm-payment","Xác nhận đã nhận".into(),WHITE,13.)).on_press(move || {
                            let selected=basket.get();
                            let method=payment.get(); let raw=tender.get();
                            let given=if matches!(method,Payment::Cash|Payment::Mixed)&&!raw.trim().is_empty(){
                                match crate::operations::amount(&raw){Ok(n)=>Some(n),Err(e)=>{fault.set(e);return;}}
                            }else{None};
                            let reduction=discount.get();
                            let amount=match reduction.price(details(&selected).1){Ok(p)=>p.due,Err(e)=>{fault.set(e);return;}};
                            match db.with(|d|d.checkout_discounted(&session.get(),&selected,method,given,current_held.get(),reduction)) {
                                Ok(id)=>{printer.message.set(String::new());reset_payment();basket.set(Vec::new());discount.set(Discount::None);current_held.set(None);held_name.set(String::new());review.set(false);fault.set(String::new());notice.set(format!("Đã lưu đơn #{id:04} · {}",dong(amount)));},
                                Err(e)=>fault.set(e),
                            }
                        }))).into_element()
            } else {
                view().flex_1().min_h(px(0.)).gap(px(8.))
                    .child(groups.with(|g|crate::icons::categories(category,Some(products.with(|r|r.len())),g)))
                    .child(when(move || !notice.get().is_empty(),move ||
                        view().rounded(px(10.)).p(px(9.)).bg(crate::theme::surface(ACTIVE)).child(strong(notice.get(),13.,GREEN))))
                    .child(scroll().flex_1().child(dynamic(move ||{
                        let q=folded(search.get().trim()); let c=category.get(); let selected=basket.get();
                        let matches=products.with(|rows|rows.clone()).into_iter().enumerate().filter(|(_,d)|
                            c.is_none_or(|category|category==d.group_id) && (q.is_empty() || folded(&d.name).contains(&q)||folded(&d.code).contains(&q))
                        ).collect::<Vec<_>>();
                        if matches.is_empty() {return view().p(px(18.)).child(label(if products.with(|rows|rows.is_empty()){"Mở Tổng Quan → Sản phẩm → + để thêm sản phẩm đầu tiên."}else{"Không tìm thấy sản phẩm."},14.,MUTED)).into_element();}
                        let small=compact();
                        let columns=match window().width.0 {
                            w if w<360. => 2,
                            w if w<660. => 3,
                            w if w<850. => 4,
                            w if w<1040. => 5,
                            _ => 6,
                        };
                        view().grid().grid_cols(columns).gap(px(if small {6.}else{11.})).p(px(2.))
                            .child(matches.into_iter().map(|(i,d)|{
                                let n:u32=selected.iter().filter(|l|l.item.code==d.code).map(|l|u32::from(l.count)).sum();
                                let line = menu_line(&selected, &d.code);
                                let size=d.default_size();
                                let quick_add=move||{add(i,Options{size,..Options::default()});};
                                view().min_w(px(0.)).gap(px(5.)).p(px(if small {6.}else{10.})).rounded(px(15.))
                                    .bg(crate::theme::surface(if n>0{ACTIVE}else{WHITE})).border(px(1.)).border_color(crate::theme::foreground(if n>0{0x33a878}else{0xe1ebf4}))
                                    .shadow_xs()
                                    .child(button().test_id(&format!("image-add-{}",d.code))
                                        .accessibility_label(Some(format!("Thêm 1 {}",d.name).into()))
                                        .w_full().h(px(if small {76.}else{112.})).items_center().justify_center()
                                        .active(|s|s.opacity(0.75)).on_press(quick_add)
                                        .child(crate::catalog_ui::art(&d,d.photo.clone(),None,if small {76.}else{112.})))

                                    .child(button().test_id(&format!("options-{}",d.code)).accessibility_label(Some(format!("Tùy chọn {}",d.name).into()))
                                        .min_h(px(44.)).rounded(px(8.)).bg(crate::theme::surface(BG)).px(px(4.)).on_press(move || {
                                            note.set(String::new());draft.set(Options{size,..Options::default()});edit.set(Some((i,None)));
                                        }).child(view().gap(px(2.)).child(strong(d.name.clone(),if small{12.}else{15.},TEXT))
                                            .child(view().flex_row().items_center().gap(px(3.)).child(Icon::Options.draw(BLUE,15.))
                                                .child(label(Options{size,..Options::default()}.unit_label(&d),11.,BLUE)))))
                                    .child(strong(dong(d.prices[size]),if small{12.}else{14.},GREEN))
                                    .child(view().flex_row().items_center().justify_between()
                                        .child(button().test_id(&format!("decrease-{}",d.code))
                                            .accessibility_label(Some(format!("Giảm {}",d.name).into()))
                                            .disabled(move || n==0).w(px(36.)).h(px(36.)).rounded(px(10.))
                                            .items_center().justify_center().bg(crate::theme::surface(if n>0 {WHITE}else{BG}))
                                            .active(|s|s.opacity(0.75)).on_press(move || {
                                                if let Some(index) = line {
                                                    subtract(index);
                                                } else if n>0 {

                                                    fault.set("Chọn dòng món cần giảm bằng nút −.".into());
                                                    sheet.set(None);review.set(true);
                                                }
                                            }).child(Icon::Minus.draw(if n>0 {BLUE}else{MUTED},19.)))
                                        .child(strong(n.to_string(),if small{12.}else{15.},if n>0 {GREEN}else{MUTED}))
                                        .child(button().test_id(&d.code).accessibility_label(Some(format!("Thêm {}",d.name).into()))
                                            .w(px(36.)).h(px(36.)).rounded(px(10.)).items_center().justify_center().bg(crate::theme::surface(BLUE))
                                            .active(|s|s.opacity(0.75)).on_press(quick_add).child(Icon::Add.draw(WHITE,19.))))
                            })).into_element()
                    })))
                    .child(view().flex_row().items_center().justify_between().gap(px(6.)).rounded(px(16.)).p(px(10.)).bg(crate::theme::surface(NAVY)).shadow_md()
                        .child(view().min_w(px(0.)).gap(px(3.))
                            .child(text(move ||format!("{} món · {}",details(&basket.get()).0,shop_name.get())).text_size(px(11.)).text_color(crate::theme::foreground(0xc5d4eb)))
                            .child(text(move ||dong(details(&basket.get()).1)).text_size(px(21.)).font_weight(FontWeight::BOLD).text_color(crate::theme::foreground(WHITE))))
                        .child(button().disabled(move || details(&basket.get()).0==0).min_h(px(44.)).rounded(px(12.)).px(px(12.))
                            .bg(move ||rgb(if details(&basket.get()).1==0 {0x666a70}else{GREEN})).active(|s|s.opacity(0.8))
                            .on_press(move || {sheet.set(None);review.set(true);})
                            .accessibility_label(Some("Xem đơn".into())).items_center().justify_center().child(content("checkout","Xem đơn".into(),WHITE,13.)))).into_element()
            }))
            .child(when(move||print.get().is_none(),move||view().flex_row().gap(px(6.)).rounded(px(14.)).bg(crate::theme::surface(WHITE)).p(px(5.)).shadow_sm()
                .child(view().flex_1().child(dynamic(move ||cta("sales-tab","Bán hàng",if !archive.get()&&!held_queue.get(){GREEN}else{WHITE},if !archive.get()&&!held_queue.get(){WHITE}else{NAVY},move ||{edit.set(None);fault.set(String::new());archive.set(false);held_queue.set(false);}))))
                .child(view().flex_1().child(dynamic(move||chip("held-list","Đơn giữ",held_queue.get(),move||{
                    edit.set(None);fault.set(String::new());archive.set(false);held_queue.set(true);
                }))))
                .child(view().flex_1().child(dynamic(move ||cta("report-tab","Doanh thu",if archive.get(){GREEN}else{WHITE},if archive.get(){WHITE}else{NAVY},move ||{edit.set(None);fault.set(String::new());archive.set(true);held_queue.set(false);}))))
                .child(view().flex_1().child({
                    let manager=session.get().role()==Role::Manager;
                    let (id,title,icon)=if manager {("manager-shortcut","Tổng Quan",Icon::Home)}else{("logout","Đăng xuất",Icon::Logout)};
                    button().test_id(id).accessibility_label(Some(title.into())).min_h(px(44.)).items_center().justify_center()
                        .on_press(move||if manager {manager_home()} else {logout()})
                        .child(view().items_center().gap(px(2.)).child(icon.draw(NAVY,20.)).child(strong(title,11.,NAVY)))
                }))))).into_element()
}
