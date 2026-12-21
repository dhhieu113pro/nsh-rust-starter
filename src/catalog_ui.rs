use base64::Engine;
use nsh_core::element::ImageSrc;
use crate::catalog::Group;
use nsh_base::{button,input};
use nsh_core::prelude::*;
use crate::icons::Icon;
use crate::{auth::Session,catalog::{GROUPS,Product,Topping,group},menu::{Category,drink_art,folded},orders::{Orders,dong}};

const WHITE:u32=0xffffff;
const NAVY:u32=0x13253c;
const BLUE:u32=0x246bdf;
const PALE:u32=0xeaf3fa;
const GREEN:u32=0x128458;
const GRAY:u32=0x52677d;

fn label(value:impl Into<SharedString>,size:f32,color:u32)->impl IntoElement {
    text(value.into()).text_size(px(size)).text_color(crate::theme::foreground(color))
}
fn action(id:&str,name:impl Into<SharedString>,active:bool,go:impl Fn()+'static)->AnyElement{
    let name = name.into();
    button().test_id(id).accessibility_label(Some(name.clone())).min_w(px(44.)).min_h(px(44.)).px(px(6.)).rounded(px(10.)).items_center().justify_center()
        .bg(crate::theme::surface(if active{BLUE}else{PALE})).on_press(go)
        .child(crate::icons::content(id,name,if active{WHITE}else{NAVY},14.)).into_element()
}
// Keep input nodes outside search/result and preview rebuilds so typing retains focus.
fn input_field(id:&str,title:&str,value:Signal<String>)->AnyElement{
    view().min_w(px(0.)).gap(px(3.)).child(label(title.to_owned(),12.,GRAY))
        .child(input().text_color(crate::theme::foreground(0x13253c)).placeholder_color(crate::theme::hint(0x52677d)).test_id(id).value(move||value.get()).on_change(move|s:&str|value.set(s.to_owned()))
        .min_h(px(44.)).rounded(px(9.)).px(px(9.)).bg(crate::theme::surface(PALE)).text_color(crate::theme::foreground(NAVY))).into_element()
}
fn card()->View {view().gap(px(7.)).rounded(px(14.)).p(px(10.)).bg(crate::theme::surface(WHITE)).shadow_xs()}
fn catalog_row(id:&str, name:String, detail:Option<String>, price:String, active:bool, art:Option<AnyElement>, edit:impl Fn()+'static)->AnyElement {
    let status=if active {"Đang bán"} else {"Tạm ngừng"};
    button().test_id(id).accessibility_label(Some(format!("Sửa {name}, {price}, {status}").into()))
        .rounded(px(12.)).bg(crate::theme::surface(WHITE)).shadow_xs().active(|s|s.opacity(0.75)).on_press(edit)
        .child(view().w_full().flex_row().items_center().gap(px(8.)).p(px(8.)).min_h(px(56.))
            .child(art)
            .child(view().flex_1().min_w(px(0.)).gap(px(3.))
                .child(text(name).font_weight(FontWeight::BOLD).text_size(px(14.)).text_color(crate::theme::foreground(NAVY)))
                .child(detail.map(|s|label(s,12.,GRAY))))
            .child(view().items_end().gap(px(3.))
                .child(text(price).font_weight(FontWeight::BOLD).text_size(px(14.)).text_color(crate::theme::foreground(NAVY)))
                .child(label(status,12.,if active {GREEN} else {0xb34223})))
            .child(Icon::Edit.draw(BLUE,18.))).into_element()
}
fn number(s:String)->Result<i64,String>{s.trim().parse().map_err(|_|"Nhập giá bằng số nguyên VND.".to_string())}

pub fn art(p:&Product, photo:Option<SharedString>,width:Option<f32>,height:f32)->AnyElement {
    picture(p.art(),photo,width,height)
}

fn picture(fallback:crate::menu::Drink, photo:Option<SharedString>,width:Option<f32>,height:f32)->AnyElement {
    let sample=photo.as_deref().is_some_and(|s|s.starts_with("industry:"));
    let fit=if sample{ResizeMode::Contain}else{ResizeMode::Cover};
    let photo=photo.map(|src|match src.strip_prefix("industry:").and_then(|s|s.parse::<usize>().ok()){
        Some(i) if i<crate::personal::IMAGES.len()=>crate::personal::image_src(i),
        _=>src,
    });
    if let Some(code)=photo.as_deref().and_then(|s|s.strip_prefix("menu:")){
        let preset=crate::menu::MENU.iter().find(|m|m.code==code).copied().unwrap_or(fallback);
        return picture(preset,None,width,height);
    }
    let frame=view().h(px(height)).rounded(px(10.)).overflow_hidden();
    let frame=if let Some(w)=width {frame.w(px(w))} else {frame.w_full()};
    let frame=if sample{frame.bg(rgb(WHITE))}else{frame};
    if let Some(code)=photo.as_deref().and_then(|s|s.strip_prefix("art:")){
        return frame.child(svg(sample_art(code)).w_full().h(px(height)).object_fit(ResizeMode::Contain)).into_element();
    }
    if let Some(src)=photo {
        frame.child(image(ImageSrc::from(src)).w_full().h(px(height)).object_fit(fit)).into_element()
    }else{
        frame.child(svg(drink_art(fallback)).w_full().h(px(height)).object_fit(ResizeMode::Contain)).into_element()
    }
}

pub fn group_art(kind:Category,photo:Option<SharedString>,color:u32,size:f32)->AnyElement{
    if photo.is_some() {return picture(crate::menu::MENU[0],photo,Some(size*1.4),size);}
    let icon=match kind{Category::Coffee=>Icon::Cup,Category::Tea=>Icon::Leaf,Category::Blend=>Icon::Blend,Category::Food=>Icon::Food,Category::Other=>Icon::Menu};
    icon.draw(color,size.min(28.))
}

const CUP_ART:[(&str,&str);3]=[("cup-s","Ly nhỏ"),("cup-m","Ly vừa"),("cup-l","Ly lớn")];
const EXTRA_ART:[(&str,&str);4]=[("pearls","Trân châu"),("jelly","Thạch dừa"),("foam","Kem sữa"),("egg","Trứng")];

fn sample_art(code:&str)->ImageSrc{
    let shape=match code {
        "pearls"|"jelly"=>{
            let pieces=[(30,44),(50,40),(70,44),(40,28),(60,26)].into_iter().map(|(x,y)|
                if code=="pearls"{format!(r##"<circle cx="{x}" cy="{y}" r="11" fill="#56332A"/><circle cx="{}" cy="{}" r="3" fill="#C9916B"/>"##,x-3,y-4)}
                else{format!(r##"<rect x="{}" y="{}" width="19" height="18" rx="4" fill="#F4FFFA" stroke="#8DCCB9" stroke-width="2"/>"##,x-10,y-10)}
            ).collect::<String>();
            format!(r##"{pieces}<path d="M10 48H90Q84 84 50 84Q16 84 10 48" fill="#238978"/><rect x="7" y="45" width="86" height="8" rx="4" fill="#4DC5A5"/>"##)
        }
        "egg"=>r##"<path d="M21 41Q44 -8 72 28Q113 63 72 81Q34 100 16 72Q6 57 21 41" fill="white" stroke="#E7C796" stroke-width="4"/><circle cx="52" cy="53" r="21" fill="#FFAC1F"/><circle cx="46" cy="46" r="6" fill="#FFE58A"/>"##.into(),
        "foam"=>r##"<path d="M17 74Q8 61 29 52Q23 39 44 33Q56 28 49 14Q82 27 72 47Q96 53 84 75Q51 88 17 74" fill="white" stroke="#D9B885" stroke-width="4"/><path d="M29 52Q55 60 72 47M44 33Q57 37 64 31" fill="none" stroke="#EFCF9D" stroke-width="4"/>"##.into(),
        _=>{
            let (scale,color)=match code{"cup-s"=>(0.68,"#1E9E83"),"cup-m"=>(0.84,"#2881D2"),_=>(1.0,"#825BD1")};
            format!(r##"<g transform="translate(50 90) scale({scale})"><path d="M-29 -70H29L21 -2H-21Z" fill="{color}"/><rect x="-34" y="-77" width="68" height="10" rx="5" fill="#223955"/><path d="M-17 -60L-12 -10" stroke="white" opacity="0.5" stroke-width="5"/><circle cy="-36" r="10" fill="white"/></g>"##)
        }
    };
    ImageSrc::svg_markup(&format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100" viewBox="0 0 100 100">{shape}</svg>"##))
}

pub fn thumbnail(photo:SharedString,size:f32)->AnyElement{
    picture(crate::menu::MENU[0],Some(photo),Some(size),size)
}

fn photo_sheet(db:Stored<Orders>,photo:Signal<Option<SharedString>>,open:Signal<bool>,pick:impl Fn()+'static,extras:&'static [(&'static str,&'static str)])->AnyElement{
    let selected=photo.get();
    view().absolute().w_full().h_full().bg(rgba(0x10243d66))
        .child(button().flex_1().accessibility_label(Some("Đóng bảng ảnh".into())).on_press(move||open.set(false)))
        .child(view().h(px((window().height.0*0.66).min(500.))).rounded(px(18.)).bg(crate::theme::surface(WHITE)).p(px(10.)).gap(px(8.))
            .child(view().items_center().child(view().w(px(38.)).h(px(4.)).rounded(px(2.)).bg(crate::theme::surface(0xcad6e3))))
            .child(heading("Chọn ảnh có sẵn"))
            .child(scroll().flex_1().min_h(px(0.)).child(view().grid().grid_cols(if window().width.0>=690.{5}else{3}).gap(px(6.))
                .child(extras.iter().map(|&(key,name)|{
                    let src:SharedString=format!("art:{key}").into();
                    let current=selected.as_ref()==Some(&src);
                    button().test_id(&format!("preset-{key}")).accessibility_label(Some(name.into()))
                        .bg(crate::theme::surface(if current{0xe3f7ef}else{0xf5f8fc})).rounded(px(12.)).p(px(5.)).items_center()
                        .child(thumbnail(src.clone(),67.)).child(label(name,12.,NAVY))
                        .on_press(move||{photo.set(Some(src.clone()));open.set(false);})
                }))
                .child(db.with(|d|crate::personal::photo_order(d)).into_iter().map(|i|{
                    let name=crate::personal::IMAGES[i].name;
                    let key=format!("industry:{i}");
                    let current=selected.as_deref()==Some(key.as_str());
                    button().test_id(&format!("industry-photo-{i}")).accessibility_label(Some(name.into()))
                        .bg(crate::theme::surface(if current{0xe3f7ef}else{0xf5f8fc})).rounded(px(12.)).p(px(5.)).items_center()
                        .child(picture(crate::menu::MENU[0],Some(key.clone().into()),None,67.)).child(label(name,12.,NAVY))
                        .on_press(move||{photo.set(Some(key.clone().into()));open.set(false);})
                }))
                .child(crate::menu::MENU.into_iter().map(|drink|{
                    let key=format!("menu:{}",drink.code);
                    let current=selected.as_deref()==Some(key.as_str());
                    button().test_id(&format!("preset-{}",drink.code)).accessibility_label(Some(drink.name.into()))
                        .bg(crate::theme::surface(if current{0xe3f7ef}else{0xf5f8fc})).rounded(px(12.)).p(px(5.)).gap(px(4.)).items_center()
                        .on_press(move||{photo.set(Some(key.clone().into()));open.set(false);})
                        .child(picture(drink,None,None,67.))
                        .child(label(drink.name,12.,if current{GREEN}else{NAVY}))
                }))))
            .child(view().grid().grid_cols(2).gap(px(6.))
                .child(editor_action("close-photos","Quay lại",Icon::Back,false,move||open.set(false)))
                .child(editor_action("pick-photo","Tải ảnh lên",Icon::Camera,true,move||{open.set(false);pick();}))))
        .into_element()
}

fn photo_field(id:&str,photo:Signal<Option<SharedString>>,open:Signal<bool>,field:&str,title:&str,name:Signal<String>)->AnyElement{
    view().flex_row().items_center().gap(px(8.))
        .child(button().test_id(id).accessibility_label(Some("Chọn ảnh".into()))
            .bg(crate::theme::surface(PALE)).rounded(px(12.)).p(px(8.)).items_center().gap(px(4.))
            .on_press(move||open.set(true))
            .child(dynamic(move||photo.get().map(|src|thumbnail(src,64.)).unwrap_or_else(||Icon::Camera.draw(GREEN,34.))))
            .child(dynamic(move||label(if photo.get().is_some(){"Đổi ảnh"}else{"Chọn ảnh"},13.,BLUE))))
        .child(view().flex_1().gap(px(4.)).child(input_field(field,title,name))
            .child(when(move||photo.get().is_some(),move||button().test_id("clear-photo").min_h(px(40.)).justify_center()
                .on_press(move||photo.set(None)).flex_row().items_center().gap(px(4.)).child(Icon::Trash.draw(0xb42a29,15.)).child(label("Gỡ ảnh",13.,0xb42a29))))).into_element()
}

fn strong_title(title:&'static str)->impl IntoElement{
    text(title).font_weight(FontWeight::BOLD).text_size(px(20.)).text_color(crate::theme::foreground(NAVY))
}

fn heading(name:impl Into<SharedString>)->impl IntoElement {
    text(name.into()).font_weight(FontWeight::BOLD).text_size(px(15.)).text_color(crate::theme::foreground(NAVY))
}

fn editor_action(id:&str,title:&'static str,icon:Icon,primary:bool,go:impl Fn()+'static)->AnyElement{
    let color=if primary{WHITE}else{NAVY};
    let row=view().items_center().justify_center().gap(px(4.));
    let row=if window().width.0>=395.{row.flex_row()}else{row};
    button().test_id(id).accessibility_label(Some(title.into())).min_h(px(48.)).rounded(px(12.))
        .bg(crate::theme::surface(if primary{GREEN}else{WHITE})).items_center().justify_center()
        .active(|s|s.opacity(0.75)).on_press(go)
        .child(row.child(icon.draw(color,18.)).child(text(title).font_weight(FontWeight::BOLD).text_size(px(13.)).text_color(crate::theme::foreground(color)))).into_element()
}

fn option(id:&str,name:String,selected:bool,go:impl Fn()+'static)->AnyElement{
    button().test_id(id).accessibility_label(Some(name.clone().into())).min_h(px(40.)).rounded(px(10.))
        .bg(crate::theme::surface(if selected{0xe3f7ef}else{PALE})).px(px(9.)).items_center().justify_center()
        .on_press(go).child(view().flex_row().items_center().gap(px(4.))
            .child(if selected {Icon::Check.draw(GREEN,15.)} else {
                (match id {
                    "group-kind-0"=>Icon::Cup,"group-kind-1"=>Icon::Leaf,
                    "group-kind-2"=>Icon::Blend,"group-kind-3"=>Icon::Food,
                    _ if id.starts_with("item-assign-")=>Icon::Topping,
                    _ if id.ends_with("-active")=>Icon::Pause,
                    _ if id.starts_with("toggle-item-")=>Icon::Tag,
                    _=>Icon::Menu,
                }).draw(NAVY,15.)
            })
            .child(label(name,13.,if selected{GREEN}else{NAVY}))).into_element()
}

#[derive(Clone,Copy,PartialEq,Eq)] enum Tab { Items, Toppings, Groups }
#[derive(Clone,PartialEq,Eq)] enum Edit { List, Item(Option<String>), Topping(Option<u32>), Group(Option<i64>) }
pub fn screen(db:Stored<Orders>,session:Stored<Session>)->AnyElement{
    let edit=signal(Edit::List); let tab=signal(Tab::Items); let preview=signal(false);
    let filter=signal(None::<i64>); let query=signal(String::new()); let flash=signal(String::new());
    let name=signal(String::new()); let code=signal(String::new());
    let small=signal(String::new()); let medium=signal(String::new()); let large=signal(String::new());
    let category=signal(Category::Coffee); let active=signal(true); let assigned=signal(0_i64);
    let group_id=signal(0_i64);
    let photo=signal(None::<SharedString>);
    let gallery=signal(false);
    let size_names=signal(crate::catalog::size_names());
    let size_photos=signal([None::<SharedString>,None,None]);
    let size_edit=signal(None::<usize>);
    let size_name=signal(String::new());
    let size_photo=signal(None::<SharedString>);
    let size_gallery=signal(false);
    let upload=move|photo:Signal<Option<SharedString>>|{
        let mut request=nsh_core::picker::PickRequest::new(false,1);
        request.max_dimension=Some(DevicePixels(384));
        let picked=pick_images(request);
        spawn(async move {
            if let Some(file)=picked.await.into_iter().next(){
                if !matches!(file.mime.as_str(),"image/png"|"image/jpeg"|"image/webp"|"image/gif")
                    || file.data.is_empty() || file.data.len()>2_000_000 || nsh_core::picker::image_size(&file.data).is_none(){
                    flash.set("Không đọc được ảnh. Hãy chọn ảnh JPG hoặc PNG.".into());
                    return;
                }
                let encoded=base64::engine::general_purpose::STANDARD.encode(file.data.bytes());
                photo.set(Some(format!("data:{};base64,{encoded}",file.mime).into()));
                flash.set(String::new());
            }
        });
    };

    let pick=move||upload(photo);
    let sizes=signal(7u8);
    let deleting=signal(false);
    let group_form=move |row:Option<Group>|{
        gallery.set(false);photo.set(row.as_ref().and_then(|g|g.photo.clone()));
        deleting.set(false);flash.set(String::new());
        name.set(row.as_ref().map(|g|g.name.clone()).unwrap_or_default());
        category.set(row.as_ref().map_or(Category::Other,|g|g.kind));
        edit.set(Edit::Group(row.map(|g|g.id)));
    };
    let item_form=move |row:Option<Product>|{
        let id=row.as_ref().map(|p|p.code.clone()); preview.set(false); flash.set(String::new());
        code.set(id.clone().unwrap_or_default()); name.set(row.as_ref().map(|p|p.name.clone()).unwrap_or_default());
        let prices=row.as_ref().map(|p|p.prices.map(|v|v.to_string())).unwrap_or_default();
        let [s,m,l]=prices; small.set(s); medium.set(m); large.set(l);
        active.set(row.as_ref().is_none_or(|p|p.active)); assigned.set(row.as_ref().map_or(0,|p|p.assigned));
        photo.set(row.as_ref().and_then(|p|p.photo.clone()));
        size_edit.set(None);
        size_names.set(row.as_ref().map(|p|p.size_names.clone()).unwrap_or_else(crate::catalog::size_names));
        size_photos.set(row.as_ref().map(|p|p.size_photos.clone()).unwrap_or_default());
        sizes.set(row.as_ref().map_or(7,|p|p.sizes));
        gallery.set(false);
        if let Some(p)=row {group_id.set(p.group_id);category.set(p.category);}
        else {
            let groups=match db.with(|d|d.catalog_groups(&session.get())){Ok(g)=>g,Err(e)=>{flash.set(e);return;}};
            if let Some(g)=groups.iter().find(|g|Some(g.id)==filter.get()).or(groups.first()){
                group_id.set(g.id);category.set(g.kind);
                let (mask,units)=db.with(|d|crate::personal::default_units(d,g.kind,&g.name));
                sizes.set(mask);
                size_names.set(units);
            }
        }
        edit.set(Edit::Item(id));
    };
    let topping_form=move |row:Option<Topping>|{
        flash.set(String::new()); name.set(row.as_ref().map(|p|p.name.clone()).unwrap_or_default());
        gallery.set(false);photo.set(row.as_ref().and_then(|p|p.photo.clone()));
        medium.set(row.as_ref().map(|p|p.price.to_string()).unwrap_or_default());
        active.set(row.as_ref().is_none_or(|p|p.active));edit.set(Edit::Topping(row.map(|t|t.id)));
    };
    let get_product=move |toppings:Vec<Topping>|->Result<Product,String>{
        Ok(Product{code:code.get().trim().to_ascii_uppercase(),name:name.get(),category:category.get(),group_id:group_id.get(),photo:photo.get(),
        size_names:size_names.get(),size_photos:size_photos.get(),sizes:sizes.get(),prices:{
            let mut values=[0;3];
            for (i,field) in [small,medium,large].into_iter().enumerate(){
                let value=field.get();
                if value.is_empty() && sizes.get() & (1<<i)==0 {continue;}
                values[i]=number(value)?;
            }
            values
        },active:active.get(),assigned:assigned.get(),toppings})
    };
    let close=move||{edit.set(Edit::List);preview.set(false);flash.set(String::new());};
    view().flex_1().min_h(px(0.)).gap(px(6.))
    .child(when(move||!flash.get().is_empty(),move||card().child(label(flash.get(),14.,NAVY))))
    .child(dynamic(move||{
        let toppings=match db.with(|d|d.catalog_toppings(&session.get())){Ok(v)=>v,Err(e)=>return label(e,14.,NAVY).into_element()};
        let groups=match db.with(|d|d.catalog_groups(&session.get())){Ok(g)=>g,Err(e)=>return label(e,14.,NAVY).into_element()};
        match edit.get(){
            Edit::List=>{
                let current=tab.get();
                let narrow=window().width.0<455.;
                let search=view().flex_1().min_w(px(0.)).flex_row().items_center().rounded(px(10.)).bg(crate::theme::surface(PALE)).px(px(8.)).gap(px(5.))
                    .child(Icon::Search.draw(GRAY,17.))
                    .child(input().text_color(crate::theme::foreground(0x13253c)).placeholder_color(crate::theme::hint(0x52677d)).test_id("catalog-search").flex_1().min_w(px(0.)).min_h(px(44.))
                        .value(move||query.get()).on_change(move|s:&str|query.set(s.to_owned()))
                        .placeholder(match current{Tab::Toppings=>"Tìm topping",Tab::Groups=>"Tìm danh mục",Tab::Items=>"Tên, mã…" })
                        .text_size(px(14.)).text_color(crate::theme::foreground(NAVY)).placeholder_color(crate::theme::hint(GRAY)).bg(crate::theme::surface(PALE)));
                let (id,title)=match current{Tab::Items=>("item-new","Thêm sản phẩm"),Tab::Toppings=>("topping-new","Thêm topping"),Tab::Groups=>("group-new","Thêm danh mục")};
                let nav=(if narrow {view().grid().grid_cols(3)} else {view().flex_row()}).gap(px(4.))
                    .child([("catalog-items","Hàng",Tab::Items),("catalog-toppings","Topping",Tab::Toppings),("catalog-groups","Danh mục",Tab::Groups)]
                        .into_iter().map(move|(id,title,to)|action(id,title,current==to,move||{
                            tab.set(to);query.set(String::new());flash.set(String::new());
                        })));
                let fab=button().test_id(id).accessibility_label(Some(title.into()))
                        .absolute().right(px(10.)).bottom(px(10.)).w(px(54.)).h(px(54.))
                        .rounded(px(27.)).bg(crate::theme::surface(GREEN)).shadow_md()
                        .items_center().justify_center().active(|s|s.opacity(0.8)).child(Icon::Add.draw(WHITE,26.))
                        .on_press(move||match current{Tab::Items=>item_form(None),Tab::Toppings=>topping_form(None),Tab::Groups=>group_form(None)});
                let bar=(current==Tab::Items).then(||crate::icons::categories(filter,None,&groups));
                let list=dynamic(move||{
                    let q=folded(query.get().trim());
                    if current==Tab::Groups {
                        let rows=groups.iter().filter(|g|folded(&g.name).contains(&q)).cloned().collect::<Vec<_>>();
                        return view().gap(px(6.)).child(rows.is_empty().then(||label("Không tìm thấy danh mục.",14.,GRAY)))
                            .child(rows.into_iter().map(move|g|{
                                let id=format!("group-edit-{}",g.id);
                                button().test_id(&id).accessibility_label(Some(format!("Sửa {}",g.name).into())).bg(crate::theme::surface(WHITE)).rounded(px(12.))
                                    .child(view().w_full().flex_row().items_center().gap(px(10.)).p(px(14.)).child(group_art(g.kind,g.photo.clone(),GREEN,30.))
                                        .child(view().flex_1().min_w(px(0.)).child(heading(g.name.clone())))
                                        .child(label(format!("{} món",g.count),13.,GRAY)).child(Icon::Edit.draw(BLUE,18.)))
                                    .on_press(move||group_form(Some(g.clone())))
                            })).into_element();
                    }
                    if current==Tab::Toppings {
                    let rows=toppings.iter().filter(|t|folded(&t.name).contains(&q)).cloned().collect::<Vec<_>>();
                    view().gap(px(8.)).child(rows.is_empty().then(||label("Không tìm thấy topping.",14.,GRAY)))
                        .child(rows.into_iter().map(move|t|{
                            let id=format!("topping-edit-{}",t.id);
                            catalog_row(&id,t.name.clone(),None,format!("+{}",dong(t.price)),t.active,t.photo.clone().map(|src|thumbnail(src,42.)),move||topping_form(Some(t.clone())))
                        })).into_element()
                }else{
                    let rows=match db.with(|d|d.products(&session.get())){Ok(v)=>v,Err(e)=>return label(e,14.,NAVY).into_element()};
                    let c=filter.get();
                    let groups=groups.clone();
                    let rows=rows.into_iter().filter(|p|c.is_none_or(|x|x==p.group_id)&&(folded(&p.name).contains(&q)||folded(&p.code).contains(&q))).collect::<Vec<_>>();
                    view().gap(px(8.))
                        .child(rows.is_empty().then(||label("Chưa có sản phẩm phù hợp. Nhấn + để thêm.",14.,GRAY)))
                        .child(view().grid().grid_cols(if window().width.0>=1080.{3}else if window().width.0>=720.{2}else{1}).gap(px(6.)).child(rows.into_iter().map(move|p|{
                            let id=format!("item-edit-{}",p.code);
                            let art=(window().width.0>=350.).then(||art(&p,p.photo.clone(),Some(48.),42.));
                            catalog_row(&id,p.name.clone(),Some(format!("{} · {}",p.code,groups.iter().find(|g|g.id==p.group_id).map_or("",|g|g.name.as_str()))),
                                dong(p.prices[p.default_size()]),p.active,art,move||item_form(Some(p.clone())))
                        }))).into_element()
                    }
                });
                let controls=if narrow {view().gap(px(6.)).child(nav).child(view().flex_row().child(search))}
                    else {view().flex_row().gap(px(6.)).child(nav).child(search)};
                view().flex_1().min_h(px(0.)).gap(px(7.))
                    .child(view().bg(crate::theme::surface(WHITE)).rounded(px(14.)).p(px(6.)).gap(px(6.)).child(controls).child(bar))
                    .child(scroll().test_id("catalog-results").flex_1().min_h(px(0.)).child(view().pb(px(76.)).child(list))).child(fab).into_element()
            }
            Edit::Item(id)=>{
                let editing=id.is_some();
                if preview.get(){
                    return scroll().flex_1().child(match get_product(toppings.clone()){
                        Ok(p)=>card().child(label("Xem trước tại quầy",19.,NAVY))
                            .child(art(&p,p.photo.clone(),None,116.))
                            .child(label(p.name.clone(),20.,NAVY))
                            .child(label(p.size_names.iter().enumerate().filter(|(i,_)|p.sells_size(*i))
                                .map(|(i,s)|format!("{s} {}",dong(p.prices[i]))).collect::<Vec<_>>().join("  ·  "),14.,GREEN))
                            .child(p.category.has_sugar_ice().then(||label("Mặc định: đường 50% · đá 50%",13.,GRAY)))
                            .child(label("Topping khách có thể chọn",14.,NAVY))
                            .child(p.toppings.iter().filter(|t|p.mask()&(1_i64<<t.id)!=0)
                                .map(|t| label(format!("{} +{}",t.name,dong(t.price)),13.,GRAY)))
                            .child(action("item-preview-back","Tiếp tục sửa",false,move||preview.set(false))).into_element(),
                        Err(_)=>card().child(label("Điền giá cho các lựa chọn đang bán.",14.,NAVY))
                            .child(action("item-preview-back","Tiếp tục sửa",false,move||preview.set(false))).into_element()
                    }).into_element();
                }
                let options=assigned.get(); let is_active=active.get(); let selected=group_id.get();
                let fallback=category.get().artwork(&code.get_untracked());
                view().flex_1().min_h(px(0.)).w_full().max_w(px(820.)).self_center().gap(px(8.))
                    .child(view().flex_row().items_center().justify_between()
                        .child(strong_title(if editing{"Sửa sản phẩm"}else{"Thêm sản phẩm"}))
                        .child(option("item-active",if is_active{"Đang bán".into()}else{"Tạm ngừng".into()},is_active,move||active.update(|v|*v=!*v))))
                    .child(scroll().flex_1().min_h(px(0.)).child(view().gap(px(8.))
                        .child(card().child(view().flex_row().items_center().gap(px(12.))
                            .child(view().items_center().gap(px(4.))
                                .child(button().test_id("item-photo").accessibility_label(Some("Chọn ảnh món".into()))
                                    .on_press(move||gallery.set(true)).rounded(px(12.)).bg(crate::theme::surface(PALE)).items_center().justify_center()
                                    .child(dynamic(move||picture(fallback,photo.get(),Some(92.),78.))))
                                .child(view().flex_row().gap(px(4.)).items_center()
                                    .child(button().test_id("open-photos").accessibility_label(Some("Chọn ảnh".into())).min_h(px(40.))
                                        .items_center().justify_center().on_press(move||gallery.set(true))
                                        .child(view().flex_row().gap(px(4.)).items_center().child(Icon::Camera.draw(BLUE,16.))
                                            .child(dynamic(move||label(if photo.get().is_some(){"Đổi ảnh"}else{"Chọn ảnh"},13.,BLUE)))))
                                    .child(when(move||photo.get().is_some(),move||button().test_id("remove-photo")
                                        .accessibility_label(Some("Gỡ ảnh".into())).w(px(36.)).h(px(40.)).items_center().justify_center()
                                        .on_press(move||photo.set(None)).child(Icon::Trash.draw(0xb42a29,17.))))))
                            .child(view().flex_1().min_w(px(0.)).gap(px(7.))
                                .child(if let Some(id)=id {label(format!("Mã sản phẩm · {id}"),13.,GRAY).into_element()}else{input_field("item-code","Mã sản phẩm",code)})
                                .child(input_field("item-name","Tên sản phẩm",name)))))
                        .child(card().child(heading("Danh mục"))
                            .child(view().flex_row().flex_wrap().gap(px(5.)).child(groups.into_iter().map(move|g|{
                                option(&format!("item-group-{}",g.id),g.name,selected==g.id,move||{
                                    group_id.set(g.id);category.set(g.kind);
                                })
                            }))))
                        .child(card().child(heading("Đơn vị, kích cỡ & giá bán"))
                            .child(view().grid().grid_cols(if window().width.0<370.{1}else{3}).gap(px(6.))
                                .child([("item-s",small),("item-m",medium),("item-l",large)].into_iter().enumerate().map(move|(i,(id,field))|
                                    dynamic(move||{
                                        let bit=1u8<<i;
                                        let enabled=sizes.get() & bit!=0;
                                        let size=size_names.get()[i].clone();
                                        let art=size_photos.get()[i].clone();
                                        view().gap(px(4.))
                                            .child(view().flex_row().gap(px(3.))
                                            .child(view().flex_1().min_w(px(0.)).child(option(&format!("toggle-{id}"),size.clone(),enabled,move||{
                                                if sizes.get()==bit {flash.set("Giữ ít nhất một lựa chọn hoặc tạm ngừng cả món.".into());return;}
                                                flash.set(String::new());sizes.update(|v|*v^=bit);
                                            })))
                                            .child(button().test_id(&format!("edit-{id}")).accessibility_label(Some(format!("Sửa đơn vị {size}").into()))
                                                .w(px(40.)).min_h(px(40.)).rounded(px(10.)).bg(crate::theme::surface(PALE)).items_center().justify_center()
                                                .child(art.clone().map(|src|thumbnail(src,33.)).unwrap_or_else(||Icon::Edit.draw(BLUE,17.)))
                                                .on_press(move||{size_photo.set(art.clone());size_name.set(size.clone());size_edit.set(Some(i));})))
                                            .child(if enabled {crate::money::field(id,field,"0").into_element()}
                                                else {view().min_h(px(44.)).items_center().justify_center().child(label("Ngừng bán",13.,GRAY)).into_element()})
                                    })))))
                        .child(card().child(heading("Topping áp dụng"))
                            .child(view().flex_row().flex_wrap().gap(px(5.)).child(toppings.into_iter().map(move|t|{
                                let bit=1_i64<<t.id;
                                option(&format!("item-assign-{}",t.id),format!("{}{}",t.name,if t.active{""}else{" (tạm ngừng)"}),
                                    options&bit!=0,move||assigned.update(|v|*v^=bit))
                            }))))))
                    .child(view().grid().grid_cols(3).gap(px(6.))
                        .child(editor_action("item-cancel","Quay lại",Icon::Back,false,close))
                        .child(editor_action("item-preview","Xem trước",Icon::Eye,false,move||{flash.set(String::new());preview.set(true);}))
                        .child(editor_action("item-save","Lưu",Icon::Save,true,move||{
                            let result=get_product(Vec::new()).and_then(|p|db.with(|d|crate::durable_write(d,|d|d.save_product(&session.get(),editing,&p))));
                            match result{Ok(())=>{edit.set(Edit::List);query.set(String::new());filter.set(None);flash.set("Đã lưu sản phẩm.".into());},Err(e)=>flash.set(e)}
                        })))
                    .child(when(move||gallery.get(),move||photo_sheet(db,photo,gallery,pick,&[])))
                    .child(when(move||size_edit.get().is_some()&&!size_gallery.get(),move||{
                        let i=size_edit.get().unwrap();
                        view().absolute().w_full().h_full().bg(rgba(0x10243d66))
                            .child(button().flex_1().on_press(move||size_edit.set(None)))
                            .child(card().child(heading(format!("Sửa đơn vị {}",size_names.get()[i])))
                                .child(photo_field("size-photo",size_photo,size_gallery,"size-name","Tên đơn vị",size_name))
                                .child(view().grid().grid_cols(2).gap(px(6.))
                                    .child(editor_action("cancel-size","Quay lại",Icon::Back,false,move||size_edit.set(None)))
                                    .child(editor_action("apply-size","Áp dụng",Icon::Check,true,move||{
                                        let title=size_name.get().trim().to_owned();
                                        if title.is_empty() || title.chars().count()>20 || size_names.get().iter().enumerate().any(|(j,n)|j!=i&&n.to_lowercase()==title.to_lowercase()){
                                            flash.set("Tên đơn vị phải khác nhau và có từ 1 đến 20 ký tự.".into());return;
                                        }
                                        size_names.update(|a|a[i]=title);
                                        size_photos.update(|a|a[i]=size_photo.get());
                                        flash.set(String::new());size_edit.set(None);
                                    }))))
                    }))
                    .child(when(move||size_gallery.get(),move||photo_sheet(db,size_photo,size_gallery,move||upload(size_photo),&CUP_ART))).into_element()
            }
            Edit::Group(id)=>{
                let selected=category.get();
                let count=groups.iter().find(|g|Some(g.id)==id).map_or(0,|g|g.count);
                let confirm=deleting.get();
                view().flex_1().min_h(px(0.)).w_full().max_w(px(820.)).self_center().gap(px(8.))
                    .child(strong_title(if id.is_some(){"Sửa danh mục"}else{"Thêm danh mục"}))
                    .child(scroll().flex_1().child(card()
                        .child(view().flex_row().items_center().gap(px(8.))
                            .child(button().test_id("group-photo").accessibility_label(Some("Chọn ảnh danh mục".into()))
                                .bg(crate::theme::surface(PALE)).rounded(px(12.)).p(px(7.)).items_center().gap(px(4.))
                                .on_press(move||gallery.set(true))
                                .child(dynamic(move||group_art(selected,photo.get(),GREEN,62.)))
                                .child(dynamic(move||label(if photo.get().is_some(){"Đổi ảnh"}else{"Chọn ảnh"},13.,BLUE))))
                            .child(view().flex_1().gap(px(5.)).child(input_field("group-name","Tên danh mục",name))
                                .child(when(move||photo.get().is_some(),move||button().test_id("remove-group-photo")
                                    .accessibility_label(Some("Gỡ ảnh danh mục".into())).min_h(px(40.)).justify_center()
                                    .on_press(move||photo.set(None))
                                    .child(view().flex_row().items_center().gap(px(5.)).child(Icon::Trash.draw(0xb42a29,16.)).child(label("Gỡ ảnh",13.,0xb42a29)))))))

                        .child(heading("Loại món"))
                        .child(label("Chọn Khác cho sản phẩm không cần tùy chọn đường và đá.",13.,GRAY))
                        .child(view().grid().grid_cols(2).gap(px(6.)).child(GROUPS.into_iter().map(move|(kind,title)|
                            option(&format!("group-kind-{}",group(kind)),title.to_owned(),selected==kind,move||category.set(kind)))))
                        .child(id.map(|key|if count>0{
                            label(format!("Có {count} món. Chuyển các món sang danh mục khác trước khi xóa."),13.,GRAY).into_element()
                        }else{
                            button().test_id("delete-group").min_h(px(44.)).rounded(px(10.)).bg(crate::theme::surface(0xffeded))
                                .items_center().justify_center().flex_row().gap(px(5.)).child(Icon::Trash.draw(0xb42a29,17.)).child(label(if confirm{"Xác nhận xóa danh mục"}else{"Xóa danh mục"},14.,0xb42a29))
                                .on_press(move||{
                                    if !confirm {deleting.set(true);return;}
                                    match db.with(|d|crate::durable_write(d,|d|d.delete_group(&session.get(),key))){
                                        Ok(())=>{filter.set(None);close();flash.set("Đã xóa danh mục.".into());},
                                        Err(e)=>flash.set(e),
                                    }
                                }).into_element()
                        }))))
                    .child(view().grid().grid_cols(2).gap(px(6.))
                        .child(editor_action("group-back","Quay lại",Icon::Back,false,close))
                        .child(editor_action("group-save","Lưu danh mục",Icon::Save,true,move||{
                            match db.with(|d|crate::durable_write(d,|d|d.save_group(&session.get(),id,&name.get(),category.get(),photo.get().as_deref()))){
                                Ok(())=>{close();query.set(String::new());flash.set("Đã lưu danh mục.".into());},
                                Err(e)=>flash.set(e),
                            }
                        })))
                    .child(when(move||gallery.get(),move||photo_sheet(db,photo,gallery,pick,&[]))).into_element()
            }
            Edit::Topping(id)=>{
                let enabled=active.get();
                view().flex_1().min_h(px(0.)).w_full().max_w(px(820.)).self_center().gap(px(8.))
                    .child(view().flex_row().justify_between().items_center()
                        .child(strong_title(if id.is_some(){"Sửa topping"}else{"Thêm topping"}))
                        .child(option("topping-active",if enabled{"Đang bán".into()}else{"Tạm ngừng".into()},enabled,move||active.update(|v|*v=!*v))))
                    .child(scroll().flex_1().child(card()
                        .child(photo_field("topping-photo",photo,gallery,"topping-name","Tên topping",name))
                        .child(crate::money::labeled("topping-price","Phụ thu",medium))))
                    .child(view().grid().grid_cols(2).gap(px(6.))
                        .child(editor_action("topping-cancel","Quay lại",Icon::Back,false,close))
                        .child(editor_action("topping-save","Lưu topping",Icon::Save,true,move||{
                            let result=number(medium.get()).and_then(|price|db.with(|d|crate::durable_write(d,|d|d.save_topping(&session.get(),id,&name.get(),price,active.get(),photo.get().as_deref()))));
                            match result{Ok(())=>{edit.set(Edit::List);query.set(String::new());flash.set("Đã lưu topping.".into());},Err(e)=>flash.set(e)}
                        })))
                    .child(when(move||gallery.get(),move||photo_sheet(db,photo,gallery,pick,&EXTRA_ART))).into_element()
            }
        }
    })).into_element()
}
