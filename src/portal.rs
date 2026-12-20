use nsh_base::{button,input};
use nsh_core::prelude::*;
use crate::auth::{Account,Role,Session};
use crate::orders::{dong,Orders,Payment};

const BG:u32=0xeaf3fa; const WHITE:u32=0xffffff; const NAVY:u32=0x13253c;
const MUTED:u32=0x52677d; const GREEN:u32=0x128458; const ACTIVE:u32=0xe9faf2;

fn line(t:impl Into<SharedString>,size:f32,c:u32)->impl IntoElement{
    text(t.into()).text_size(px(size)).text_color(rgb(c))
}
fn strong(t:impl Into<SharedString>,size:f32,c:u32)->impl IntoElement{
    text(t.into()).text_size(px(size)).text_color(rgb(c)).font_weight(FontWeight::BOLD)
}
fn action(id:&str,title:impl Into<SharedString>,active:bool,f:impl Fn()+'static)->AnyElement{
    button().test_id(id).min_h(px(44.)).p(px(10.)).rounded(px(13.)).items_center().justify_center()
        .bg(rgb(if active{GREEN}else{WHITE})).shadow_xs().active(|s|s.opacity(0.75)).on_press(f)
        .child(strong(title,14.,if active{WHITE}else{NAVY})).into_element()
}
fn paper() -> View { view().w_full().max_w(px(640.)).self_center().p(px(14.)).gap(px(10.)).rounded(px(21.)).bg(rgb(0xf8fcff)) }
fn base(content:impl IntoElement)->AnyElement{
    view().flex_1().p_safe_area().bg(rgb(BG)).text_color(rgb(NAVY)).child(scroll().flex_1().child(view().p(px(10.)).child(content))).into_element()
}
fn field(id:&str,placeholder:&str,value:Signal<String>)->impl IntoElement{
    input().test_id(id).value(move||value.get()).placeholder(placeholder.to_owned()).on_change(move|v:&str|value.set(v.to_owned()))
        .text_size(px(16.)).min_h(px(44.)).px(px(12.)).rounded(px(12.)).bg(rgb(WHITE)).text_color(rgb(NAVY))
}
fn pinpad(pin:Signal<String>)->impl IntoElement{
    view().gap(px(8.))
        .child(view().flex_row().gap(px(5.)).child((0..6).map(|i|{
            view().flex_1().min_h(px(36.)).rounded(px(10.)).bg(rgb(WHITE)).items_center().justify_center()
                .child(text(move||if pin.get().len()>i {"●"}else{"○"}).text_size(px(18.)).text_color(rgb(NAVY)))
        })))
        .child(view().grid().grid_cols(3).gap(px(6.)).child(
            ["1","2","3","4","5","6","7","8","9","Xóa","0","⌫"].into_iter().map(move |key|{
                action(&format!("pin-{key}"),key,false,move||pin.update(|data|match key{
                   "Xóa"=>data.clear(),"⌫"=>{data.pop();},_=>{if data.len()<6{data.push_str(key);}}
                }))
            })))
}
fn role_cards(roles:&[Role],current:Role,select:impl Fn(Role)+Clone+'static)->impl IntoElement{
    view().grid().grid_cols(roles.len() as u16).gap(px(6.)).child(roles.iter().copied().map(|r|{
        let select=select.clone();let (icon,what)=match r{
            Role::Manager=>("⚿","Quản trị"),
            Role::Staff=>("♙","Bán hàng"),
            Role::Accountant=>("▤","Đối soát"),
        };
        button().test_id(&format!("role-{}",r.key())).min_h(px(75.)).p(px(7.)).rounded(px(13.))
            .bg(rgb(if r==current{ACTIVE}else{WHITE})).border(px(1.)).border_color(rgb(if r==current{0x31a46f}else{0xe3edf4}))
            .on_press(move||select(r))
            .child(view().gap(px(3.)).child(strong(icon,15.,GREEN)).child(strong(r.label(),13.,NAVY)).child(line(what,11.,MUTED)))
    }))
}
fn error_label(e:Signal<String>)->AnyElement{
    when(move||!e.get().is_empty(),move||line(e.get(),13.,0xa92222)).into_element()
}

pub fn root(db:Stored<Orders>)->AnyElement{
    let who=signal(None::<Session>);
    view().flex_1().child(dynamic(move||match who.get(){
        Some(s)=>signed_in(db,s,who),
        None=>login(db,who),
    })).into_element()
}

fn login(db:Stored<Orders>,who:Signal<Option<Session>>)->AnyElement{
    let error=signal(String::new());
    let list=match db.with(|db|db.accounts()){Ok(l)=>l,Err(e)=>return base(paper().child(line(e,14.,NAVY)))};
    let accounts=stored(list.clone());let setup=list.is_empty();
    let role=signal(if setup{Role::Manager}else{Role::Staff});
    let picked=signal(None::<i64>);
    let typed=signal(String::new());let staged=signal(String::new());let confirm=signal(false);
    let name=signal(String::new());
    base(paper().child(view().items_center().gap(px(5.)).child(view().bg(rgb(GREEN)).w(px(44.)).h(px(44.)).rounded(px(14.)).items_center().justify_center().child(strong("☕",23.,WHITE)))
      .child(strong("Sổ Đơn · Quầy cà phê",22.,NAVY)).child(line(if setup{"Thiết lập trên thiết bị này"}else{"Đăng nhập ca làm việc"},13.,MUTED)))
      .child(if setup{
          view().gap(px(6.)).child(strong("Tạo tài khoản quản lý",16.,NAVY)).child(field("manager-name","Tên quản lý",name)).into_element()
      }else{
          view().gap(px(6.)).child(dynamic(move||role_cards(&Role::ALL,role.get(),move|r|{
              role.set(r);picked.set(None);typed.set(String::new());error.set(String::new());
          }))).child(dynamic(move||{
              let l=accounts.get().into_iter().filter(|a|a.role==role.get()).collect::<Vec<_>>();
              if l.is_empty(){return line("Chưa có tài khoản cho vai trò này.",13.,MUTED).into_element();}
              let selected=picked.get().or(l.first().map(|a|a.id));
              view().flex_row().flex_wrap().gap(px(5.)).child(l.into_iter().map(|a|action(&format!("account-{}",a.id),a.name,selected==Some(a.id),move||{picked.set(Some(a.id));typed.set(String::new());error.set(String::new());}))).into_element()
          })).into_element()
      })
      .child(text(move||if setup&&confirm.get(){"Nhập lại mã PIN"}else{"Mã đăng nhập · 6 chữ số"}).text_size(px(14.)).font_weight(FontWeight::BOLD))
      .child(pinpad(typed)).child(error_label(error))
      .child(dynamic(move||action("login-submit",if !setup{"Đăng nhập"}else if confirm.get(){"Tạo và đăng nhập"}else{"Tiếp tục"},true,move||{
         let raw=typed.get();error.set(String::new());
         if raw.len()!=6{error.set("Nhập đủ 6 chữ số.".into());return;}
         if setup&&!confirm.get(){staged.set(raw);typed.set(String::new());confirm.set(true);return;}
         if setup&&raw!=staged.get(){staged.set(String::new());typed.set(String::new());confirm.set(false);error.set("Hai mã PIN không khớp. Nhập lại.".into());return;}
         let result=if setup{db.with(|d|d.initialize(&name.get(),&raw))}else{
              let r=role.get();let selected=picked.get().or_else(||accounts.get().iter().find(|a|a.role==r).map(|a|a.id));
              selected.ok_or_else(||"Chưa có tài khoản cho vai trò này.".into()).and_then(|id|db.with(|d|d.login(id,r,&raw)))
         };
         typed.set(String::new());staged.set(String::new());confirm.set(false);
         match result{Ok(s)=>who.set(Some(s)),Err(e)=>error.set(e)}
      }))))
}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Page{Home,Pos,Accounts,Reports,Printer,Catalog}

fn signed_in(db:Stored<Orders>,s:Session,who:Signal<Option<Session>>)->AnyElement{
    let role=s.role(); let state=stored(s);
    let page=signal(match role{Role::Manager=>Page::Home,Role::Staff=>Page::Pos,Role::Accountant=>Page::Reports});
    view().flex_1().child(dynamic(move||match page.get(){
        Page::Pos=>crate::pos::front(db,state,move||who.set(None),move||page.set(Page::Home)),
        p=>{
            let current=state.get();
            let details=match p {
                Page::Accounts if role==Role::Manager=>admin(db,state),
                Page::Catalog if role==Role::Manager=>crate::catalog_ui::screen(db,state),
                Page::Printer if role==Role::Manager=>crate::print_ui::settings(db,state),
                Page::Home if role==Role::Manager=>view().gap(px(8.))
                    .child(action("admin-accounts","Quản lý tài khoản",true,move||page.set(Page::Accounts)))
                    .child(action("manager-pos","Mở quầy bán hàng",false,move||page.set(Page::Pos)))
                    .child(action("manager-report","Xem đối soát",false,move||page.set(Page::Reports)))
                    .child(action("manager-catalog","Quản lý thực đơn",true,move||page.set(Page::Catalog)))
                    .child(action("manager-printer","Cửa hàng & máy in",false,move||page.set(Page::Printer))).into_element(),
                Page::Reports=>report(db,state,None),
                _=>line("Tài khoản này không có quyền thực hiện.",14.,NAVY).into_element(),
            };
            base(paper().child(strong(format!("{} · {}",current.role().label(),current.name()),22.,NAVY))
                .child(details)
                .child((role==Role::Manager&&p!=Page::Home).then(||action("manager-home","Về quản lý",false,move||page.set(Page::Home))))
                .child(action("logout","Đăng xuất",false,move||who.set(None))))
        }
    })).into_element()
}

fn admin(db:Stored<Orders>,session:Stored<Session>)->AnyElement{
    let list=signal(db.with(|d|d.accounts()).unwrap_or_default());let msg=signal(String::new());
    let role=signal(Role::Staff);let name=signal(String::new());let typed=signal(String::new());let staged=signal(String::new());let confirm=signal(false);
    view().gap(px(8.)).child(strong("Quản lý tài khoản",19.,NAVY))
     .child(dynamic(move||view().gap(px(4.)).child(list.get().into_iter().map(|a:Account|line(format!("{} · {}",a.name,a.role.label()),13.,MUTED)))))
     .child(field("new-account-name","Tên tài khoản mới",name))
     .child(dynamic(move||role_cards(&[Role::Staff,Role::Accountant],role.get(),move|r|{role.set(r);staged.set(String::new());typed.set(String::new());confirm.set(false);})))
     .child(text(move||if confirm.get(){"Nhập lại PIN mới"}else{"PIN cho tài khoản"}).text_size(px(14.)))
     .child(pinpad(typed)).child(error_label(msg))
     .child(dynamic(move||action("create-account",if confirm.get(){"Lưu tài khoản"}else{"Tiếp tục"},true,move||{
        let raw=typed.get();
        if raw.len()!=6{msg.set("Nhập đủ 6 chữ số.".into());return;}
        if !confirm.get(){staged.set(raw);typed.set(String::new());confirm.set(true);msg.set(String::new());return;}
        if raw!=staged.get(){msg.set("Hai mã PIN không khớp.".into());}
        else{match db.with(|d|d.create_account(&session.get(),&name.get(),role.get(),&raw)){
            Ok(a)=>{msg.set(format!("Đã tạo {}",a.name));name.set(String::new());if let Ok(l)=db.with(|d|d.accounts()){list.set(l);}},
            Err(e)=>msg.set(e),
        }}
        staged.set(String::new());typed.set(String::new());confirm.set(false);
     }))).into_element()
}

pub fn report(db:Stored<Orders>,session:Stored<Session>,print:Option<(Signal<Option<crate::printing::Slip>>,crate::print_ui::PrintState)>)->AnyElement{
    let role=session.get().role();let refresh=signal(0_u32);
    let refunding=signal(None::<i64>);let why=signal(String::new());let msg=signal(String::new());
    let closing=signal(false);let opening=signal("0".to_owned());let counted=signal(String::new());
    dynamic(move||{
       let _=refresh.get();
       match db.with(|d|d.receipts(&session.get())){
           Err(e)=>line(e,14.,NAVY).into_element(),
           Ok(rows)=>{
               let transfer=rows.iter().filter(|r|r.payment==Payment::Transfer).map(|r|r.total).sum::<i64>();
               let cash=rows.iter().filter(|r|r.payment==Payment::Cash).map(|r|r.total).sum::<i64>();
               let refunded=rows.iter().filter(|r|r.refund.is_some()).map(|r|r.total).sum::<i64>();
               let can_close=role!=Role::Accountant;
               let active=if can_close{db.with(|d|d.active_cash(&session.get()))}else{Ok(None)};
               let counts=db.with(|d|d.counts(&session.get()));
               let voids=db.with(|d|d.voids(&session.get()));
               view().gap(px(9.)).child(strong(if role==Role::Staff{"Doanh thu ca của tôi"}else{"Đối soát thanh toán"},21.,NAVY))
                .child(line(if role==Role::Staff{"Chỉ hóa đơn của ca đang mở"}else{"Hóa đơn đã thu tiền và nhật ký điều chỉnh"},13.,MUTED))
                .child(view().rounded(px(16.)).bg(rgb(WHITE)).p(px(12.)).gap(px(5.))
                    .child(strong(format!("Tổng thu: {}",dong(cash+transfer)),22.,GREEN))
                    .child(line(format!("{} hóa đơn",rows.len()),13.,NAVY))
                    .child(line(format!("Tiền mặt: {}",dong(cash)),13.,NAVY))
                    .child(line(format!("Chuyển khoản: {}",dong(transfer)),13.,NAVY))
                    .child(line(format!("Đã hoàn: {}",dong(refunded)),13.,MUTED))
                    .child(strong(format!("Thu ròng: {}",dong(cash+transfer-refunded)),14.,NAVY)))
                .child(when(move||!msg.get().is_empty(),move||line(msg.get(),14.,NAVY)))
                .child(match active{
                    Err(e)=>line(e,13.,NAVY).into_element(),
                    Ok(None)=>line(if can_close{"Không có ca đang mở."}else{"Chế độ xem."},13.,MUTED).into_element(),
                    Ok(Some((sales,refunds)))=>view().gap(px(6.)).rounded(px(13.)).bg(rgb(WHITE)).p(px(9.))
                        .child(action("end-shift","Kết ca",false,move||{
                            opening.set("0".into());counted.set(String::new());msg.set(String::new());closing.set(true);
                        }))
                        .child(when(move||closing.get(),move||view().gap(px(6.))
                            .child(line(format!("Tiền bán: {} · Tiền hoàn: {}",dong(sales),dong(refunds)),13.,NAVY))
                            .child(line("Tiền lẻ đầu ca (₫)",13.,NAVY))
                            .child(field("cash-opening","Tiền lẻ đầu ca",opening))
                            .child(line("Tiền đếm thực tế (₫)",13.,NAVY))
                            .child(field("cash-counted","Tiền đếm thực tế",counted))
                            .child(dynamic(move|| {
                                let expected=crate::operations::amount(&opening.get()).map(|start|start+sales-refunds);
                                let output=match (expected,crate::operations::amount(&counted.get())){
                                    (Ok(value),Ok(real))=>format!("Dự kiến: {} · Chênh lệch: {}",dong(value),dong(real-value)),
                                    (Ok(value),Err(_))=>format!("Dự kiến: {} · Nhập tiền đếm để so sánh",dong(value)),
                                    _=>"Nhập tiền lẻ đầu ca hợp lệ.".into(),
                                };
                                strong(output,14.,NAVY)
                            }))
                            .child(action("confirm-end-shift","Lưu đối soát và kết ca",true,move||
                                match db.with(|d|d.count_and_close(&session.get(),&opening.get(),&counted.get())){
                                    Ok(delta)=>{closing.set(false);msg.set(format!("Đã kết ca · Chênh lệch: {}",dong(delta)));refresh.update(|v|*v+=1);},
                                    Err(e)=>msg.set(e),
                                }))
                            .child(action("cancel-end-shift","Quay lại",false,move||closing.set(false)))))
                        .into_element(),
                })
                .child(rows.into_iter().map(|o|{
                    let id=o.id;let payment=o.payment;
                    let slip=print.map(|_|crate::printing::Slip::receipt(&o));
                    let can_refund=role==Role::Manager&&o.refund.is_none();
                    view().rounded(px(12.)).bg(rgb(WHITE)).p(px(10.)).gap(px(4.))
                    .child(strong(format!("#{:04} · {}",id,dong(o.total)),15.,NAVY))
                    .child(o.discount.map(|(gross,saved)|line(format!("Tiền hàng: {} · Giảm: {}",dong(gross),dong(saved)),12.,MUTED)))
                    .child(o.detail_lines.is_empty().then(||line(o.items,13.,NAVY)))
                    .child(o.detail_lines.into_iter().map(|item|line(item,13.,NAVY)))
                    .child(line(format!("{} · {}",payment.label(),o.staff.as_deref().unwrap_or("Chưa gán nhân viên")),12.,MUTED))
                    .child(o.cash.map(|(received,change)|line(format!("Khách đưa: {} · Tiền thối: {}",dong(received),dong(change)),12.,MUTED)))
                    .child(o.refund.map(|r|strong(format!("Đã hoàn tiền · {} · {} · {}",r.actor,r.time,r.reason),13.,0x963b17)))
                    .child(slip.zip(print).map(|(data,(show,printer))|{
                        let copy=data.clone();
                        view().flex_row().flex_wrap().gap(px(6.))
                            .child(action(&format!("reprint-{id}"),"In hóa đơn",false,move||printer.send(db,session,copy.clone())))
                            .child(action(&format!("receipt-preview-{id}"),"Xem hóa đơn",false,move||show.set(Some(data.clone()))))
                    }))
                    .child(can_refund.then(||action(&format!("refund-{id}"),"Hoàn toàn bộ",false,move||{
                        why.set(String::new());msg.set(String::new());refunding.set(Some(id));
                    })))
                    .child(when(move||refunding.get()==Some(id),move||view().gap(px(5.))
                        .child(line(if payment==Payment::Cash{
                            "Chỉ xác nhận sau khi đã trả tiền mặt. Khoản chi tính vào ca của bạn."
                        }else{"Chỉ xác nhận sau khi đã chuyển trả tiền. App không tự chuyển khoản."},13.,NAVY))
                        .child(field("refund-reason","Lý do hoàn tiền",why))
                        .child(action("confirm-refund","Đã trả tiền, lưu hoàn tiền",true,move||
                            match db.with(|d|d.refund(&session.get(),id,&why.get())){
                                Ok(())=>{refunding.set(None);msg.set(format!("Đã lưu hoàn tiền đơn #{id:04}."));refresh.update(|v|*v+=1);},
                                Err(e)=>msg.set(e),
                            }))
                        .child(action("cancel-refund","Quay lại",false,move||refunding.set(None)))))
                }))
                .child(match voids{
                    Err(e)=>line(e,13.,NAVY).into_element(),
                    Ok(rows)=>view().gap(px(5.)).child(strong("Đơn đã hủy · 30 gần nhất",16.,NAVY))
                        .child(rows.into_iter().map(|v|view().rounded(px(10.)).p(px(8.)).bg(rgb(WHITE))
                            .child(strong(format!("Đơn tạm #{:04} · {}",v.id,dong(v.total)),13.,NAVY))
                            .child(line(format!("{} · {} · {}",v.actor,v.time,v.reason),12.,MUTED))
                            .child(line(v.items,12.,NAVY)))).into_element(),
                })
                .child(match counts{
                    Err(e)=>line(e,13.,NAVY).into_element(),
                    Ok(rows)=>view().gap(px(5.)).child(strong("Nhật ký kết ca · 30 gần nhất",16.,NAVY))
                        .child(rows.into_iter().map(|c|view().rounded(px(10.)).p(px(8.)).bg(rgb(WHITE))
                            .child(strong(format!("Ca #{} · {} · {}",c.id,c.name,c.time),13.,NAVY))
                            .child(line(format!("Đầu ca: {} · Bán: {} · Hoàn: {}",dong(c.opening),dong(c.sales),dong(c.refunds)),12.,NAVY))
                            .child(line(format!("Dự kiến: {} · Đếm: {}",dong(c.expected()),dong(c.counted)),12.,NAVY))
                            .child(strong(format!("Chênh lệch: {}",dong(c.difference())),13.,NAVY)))).into_element(),
                }).into_element()
           }
       }
    })
}
