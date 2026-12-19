use nsh_base::{button,input};
use nsh_core::prelude::*;
use crate::{auth::Session,catalog::{GROUPS,Product,Topping,group},menu::{Category,drink_art,folded},orders::{Orders,dong}};

const WHITE:u32=0xffffff;
const NAVY:u32=0x13253c;
const BLUE:u32=0x246bdf;
const PALE:u32=0xeaf3fa;
const GREEN:u32=0x128458;
const GRAY:u32=0x52677d;

fn label(value:impl Into<SharedString>,size:f32,color:u32)->impl IntoElement {
    text(value.into()).text_size(px(size)).text_color(rgb(color))
}
fn action(id:&str,name:impl Into<SharedString>,active:bool,go:impl Fn()+'static)->AnyElement{
    button().test_id(id).min_h(px(44.)).px(px(10.)).rounded(px(10.)).justify_center()
        .bg(rgb(if active{BLUE}else{PALE})).on_press(go)
        .child(label(name,14.,if active{WHITE}else{NAVY})).into_element()
}
// Keep input nodes outside search/result and preview rebuilds so typing retains focus.
fn input_field(id:&str,title:&str,value:Signal<String>)->AnyElement{
    view().min_w(px(0.)).gap(px(3.)).child(label(title.to_owned(),12.,GRAY))
        .child(input().test_id(id).value(move||value.get()).on_change(move|s:&str|value.set(s.to_owned()))
        .min_h(px(44.)).rounded(px(9.)).px(px(9.)).bg(rgb(PALE)).text_color(rgb(NAVY))).into_element()
}
fn card()->View {view().gap(px(7.)).rounded(px(14.)).p(px(10.)).bg(rgb(WHITE)).shadow_xs()}
fn number(s:String)->Result<i64,String>{s.trim().parse().map_err(|_|"Nhập giá bằng số nguyên VND.".to_string())}

#[derive(Clone,PartialEq,Eq)] enum Edit { List, Item(Option<String>), Topping(Option<u32>) }
pub fn screen(db:Stored<Orders>,session:Stored<Session>)->AnyElement{
    let edit=signal(Edit::List); let topping_tab=signal(false); let preview=signal(false);
    let filter=signal(None::<Category>); let query=signal(String::new()); let flash=signal(String::new());
    let name=signal(String::new()); let code=signal(String::new());
    let small=signal(String::new()); let medium=signal(String::new()); let large=signal(String::new());
    let category=signal(Category::Coffee); let active=signal(true); let assigned=signal(0_i64);
    let item_form=move |row:Option<Product>|{
        let id=row.as_ref().map(|p|p.code.clone()); preview.set(false); flash.set(String::new());
        code.set(id.clone().unwrap_or_default()); name.set(row.as_ref().map(|p|p.name.clone()).unwrap_or_default());
        let prices=row.as_ref().map(|p|p.prices.map(|v|v.to_string())).unwrap_or_default();
        let [s,m,l]=prices; small.set(s); medium.set(m); large.set(l);
        active.set(row.as_ref().is_none_or(|p|p.active)); assigned.set(row.as_ref().map_or(0,|p|p.assigned));
        category.set(row.as_ref().map_or(Category::Coffee,|p|p.category)); edit.set(Edit::Item(id));
    };
    let topping_form=move |row:Option<Topping>|{
        flash.set(String::new()); name.set(row.as_ref().map(|p|p.name.clone()).unwrap_or_default());
        medium.set(row.as_ref().map(|p|p.price.to_string()).unwrap_or_default());
        active.set(row.as_ref().is_none_or(|p|p.active));edit.set(Edit::Topping(row.map(|t|t.id)));
    };
    let get_product=move |toppings:Vec<Topping>|->Result<Product,String>{
        Ok(Product{code:code.get().trim().to_ascii_uppercase(),name:name.get(),category:category.get(),
        prices:[number(small.get())?,number(medium.get())?,number(large.get())?],active:active.get(),assigned:assigned.get(),toppings})
    };
    let close=move||{edit.set(Edit::List);preview.set(false);flash.set(String::new());};
    view().gap(px(10.)).child(label("Quản lý thực đơn",23.,NAVY))
    .child(when(move||!flash.get().is_empty(),move||card().child(label(flash.get(),14.,NAVY))))
    .child(dynamic(move||{
        let toppings=match db.with(|d|d.catalog_toppings(&session.get())){Ok(v)=>v,Err(e)=>return label(e,14.,NAVY).into_element()};
        match edit.get(){
            Edit::List=>{
                let tab=topping_tab.get();
                let nav=view().flex_row().flex_wrap().gap(px(8.))
                    .child(action("catalog-items","Món",!tab,move||{topping_tab.set(false);query.set(String::new());flash.set(String::new());}))
                    .child(action("catalog-toppings","Topping",tab,move||{topping_tab.set(true);query.set(String::new());flash.set(String::new());}))
                    .child(if tab{action("topping-new","+ Thêm topping",true,move||topping_form(None))}
                           else{action("item-new","+ Thêm món",true,move||item_form(None))});
                let list=dynamic(move||{
                    let q=folded(query.get().trim());
                    if tab {
                    let rows=toppings.iter().filter(|t|folded(&t.name).contains(&q)).cloned().collect::<Vec<_>>();
                    view().gap(px(8.)).child(rows.is_empty().then(||label("Không tìm thấy topping.",14.,GRAY)))
                        .child(rows.into_iter().map(move|t|{
                            let id=format!("topping-edit-{}",t.id);
                            let title=if t.active{"Đang bán"}else{"Tạm ngừng"};
                            card().child(label(t.name.clone(),17.,NAVY)).child(label(format!("+{} · {title}",dong(t.price)),14.,GREEN))
                                .child(action(&id,"Sửa topping",false,move||topping_form(Some(t.clone()))))
                        })).into_element()
                }else{
                    let rows=match db.with(|d|d.products(&session.get())){Ok(v)=>v,Err(e)=>return label(e,14.,NAVY).into_element()};
                    let c=filter.get();
                    let rows=rows.into_iter().filter(|p|c.is_none_or(|x|x==p.category)&&(folded(&p.name).contains(&q)||folded(&p.code).contains(&q))).collect::<Vec<_>>();
                    view().gap(px(8.))
                        .child(view().flex_row().flex_wrap().gap(px(5.)).child(action("catalog-all","Tất cả",c.is_none(),move||filter.set(None)))
                            .child(GROUPS.into_iter().map(move|(v,title)|action(&format!("catalog-group-{}",group(v)),title,Some(v)==c,move||filter.set(Some(v))))))
                        .child(rows.is_empty().then(||label("Không tìm thấy món.",14.,GRAY)))
                        .child(view().grid().grid_cols(if window().width.0>=560.{3}else{2}).gap(px(8.)).child(rows.into_iter().map(move|p|{
                            let id=format!("item-edit-{}",p.code);
                            let status=if p.active{"Đang bán"}else{"Tạm ngừng"};
                            card().min_w(px(0.)).child(svg(drink_art(p.art())).w_full().h(px(68.)).object_fit(ResizeMode::Contain))
                                .child(label(p.name.clone(),16.,NAVY)).child(label(format!("{} · {}",p.code,GROUPS[group(p.category)].1),12.,GRAY))
                                .child(label(format!("{} · {status}",dong(p.prices[1])),12.,GREEN))
                                .child(action(&id,"Sửa món",false,move||item_form(Some(p.clone()))))
                        }))).into_element()
                    }
                });
                view().gap(px(9.)).child(nav).child(input_field("catalog-search",if tab{"Tìm topping"}else{"Tìm món hoặc mã món"},query)).child(list).into_element()
            }
            Edit::Item(id)=>{
                let editing=id.is_some();
                if preview.get(){
                    return match get_product(toppings.clone()){
                        Ok(p)=>card().child(label("Xem trước tại quầy",19.,NAVY))
                            .child(svg(drink_art(p.art())).w_full().h(px(100.)).object_fit(ResizeMode::Contain))
                            .child(label(p.name.clone(),20.,NAVY))
                            .child(label(format!("S {}  ·  M {}  ·  L {}",dong(p.prices[0]),dong(p.prices[1]),dong(p.prices[2])),14.,GREEN))
                            .child((p.category!=Category::Food).then(||label("Mặc định: đường 50% · đá 50%",13.,GRAY)))
                            .child(label("Topping khách có thể chọn",14.,NAVY))
                            .child(p.toppings.iter().filter(|t|p.mask()&(1_i64<<t.id)!=0)
                                .map(|t| label(format!("{} +{}",t.name,dong(t.price)),13.,GRAY)))
                            .child(action("item-preview-back","Tiếp tục sửa",false,move||preview.set(false))).into_element(),
                        Err(_)=>card().child(label("Điền giá ba size để xem trước.",14.,NAVY))
                            .child(action("item-preview-back","Tiếp tục sửa",false,move||preview.set(false))).into_element()
                    };
                }
                let options=assigned.get(); let is_active=active.get(); let cat=category.get();
                card().child(label(if editing{"Sửa món"}else{"Thêm món"},19.,NAVY))
                    .child(view().flex_row().flex_wrap().gap(px(6.))
                        .child(action("item-save","Lưu món",true,move||{
                            let result=get_product(Vec::new()).and_then(|p|db.with(|d|d.save_product(&session.get(),editing,&p)));
                            match result{Ok(())=>{edit.set(Edit::List);query.set(String::new());filter.set(None);flash.set("Đã lưu món.".into());},Err(e)=>flash.set(e)}
                        }))
                        .child(action("item-cancel","Hủy",false,close))
                        .child(action("item-preview","Xem trước",false,move||{flash.set(String::new());preview.set(true);})))
                    .child(if let Some(id)=id {label(format!("Mã món: {id}"),13.,GRAY).into_element()}else{input_field("item-code","Mã món",code)})
                    .child(input_field("item-name","Tên món",name))
                    .child(view().flex_row().flex_wrap().gap(px(5.)).child(GROUPS.into_iter().map(move|(v,title)|
                        action(&format!("item-group-{}",group(v)),title,cat==v,move||category.set(v)))))
                    .child(view().grid().grid_cols(3).gap(px(5.)).child(input_field("item-s","Size S · ₫",small))
                        .child(input_field("item-m","Size M · ₫",medium)).child(input_field("item-l","Size L · ₫",large)))
                    .child(action("item-active",if is_active{"Đang bán · Chạm để tạm ngừng"}else{"Tạm ngừng · Chạm để bán lại"},is_active,move||active.update(|v|*v=!*v)))
                    .child(label("Topping áp dụng",15.,NAVY))
                    .child(view().flex_row().flex_wrap().gap(px(5.)).child(toppings.into_iter().map(move|t|{
                        let bit=1_i64<<t.id;
                        action(&format!("item-assign-{}",t.id),format!("{}{}",t.name,if t.active{""}else{" (tạm ngừng)"}),options&bit!=0,move||assigned.update(|v|*v^=bit))
                    }))).into_element()
            }
            Edit::Topping(id)=>{
                let enabled=active.get();
                card().child(label(if id.is_some(){"Sửa topping"}else{"Thêm topping"},19.,NAVY))
                    .child(input_field("topping-name","Tên topping",name))
                    .child(input_field("topping-price","Phụ thu · ₫",medium))
                    .child(action("topping-active",if enabled{"Đang bán · Chạm để tạm ngừng"}else{"Tạm ngừng · Chạm để bán lại"},enabled,move||active.update(|v|*v=!*v)))
                    .child(view().flex_row().gap(px(6.)).child(action("topping-save","Lưu topping",true,move||{
                        let result=number(medium.get()).and_then(|price|db.with(|d|d.save_topping(&session.get(),id,&name.get(),price,active.get())));
                        match result{Ok(())=>{edit.set(Edit::List);query.set(String::new());flash.set("Đã lưu topping.".into());},Err(e)=>flash.set(e)}
                    })).child(action("topping-cancel","Hủy",false,close))).into_element()
            }
        }
    })).into_element()
}
