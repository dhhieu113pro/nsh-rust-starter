use crate::discount::Discount;
use crate::customize::{CartLine, Options, SIZES};
use crate::catalog::{self,Product,Topping};
use crate::auth::{self,Account,Role,Session};
use std::path::Path;
use rusqlite::{params, Connection, OptionalExtension};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status { New, Preparing, Delivered, Cancelled }

impl Status {
    pub const ALL: [Self; 4] = [Self::New, Self::Preparing, Self::Delivered, Self::Cancelled];
    pub fn label(self) -> &'static str {
        match self { Self::New => "Mới", Self::Preparing => "Đang xử lý", Self::Delivered => "Đã giao", Self::Cancelled => "Đã huỷ" }
    }
    fn code(self) -> i64 {
        match self { Self::New => 0, Self::Preparing => 1, Self::Delivered => 2, Self::Cancelled => 3 }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order { pub id: i64, pub customer: String, pub item: String, pub quantity: i64, pub unit_price: i64, pub status: Status, pub payment: Option<Payment> }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Payment { Cash, Transfer, Card, Mixed }
impl Payment {
    pub fn label(self) -> &'static str { match self {
        Self::Cash=>"Tiền mặt", Self::Transfer=>"Chuyển khoản / QR",
        Self::Card=>"Thẻ", Self::Mixed=>"Tiền mặt + thẻ",
    }}
    // pos_sales has a legacy two-value CHECK. pos_payments resolves the card breakdown.
    fn key(self) -> &'static str { if self==Self::Cash {"cash"}else{"transfer"} }
    pub(crate) fn from_key(key:&str)->Self {
        match key {"cash"=>Self::Cash,"card"=>Self::Card,"mixed"=>Self::Mixed,_=>Self::Transfer}
    }
    pub fn card_amount(self,total:i64,cash:Option<i64>)->Result<i64,String>{
        match self {
            Self::Mixed=>cash.filter(|n|(1..total).contains(n)).map(|n|total-n)
                .ok_or_else(||"Tiền mặt phải lớn hơn 0 và nhỏ hơn tổng cần thu.".into()),
            Self::Card if total<=0=>Err("Không thể quẹt thẻ cho đơn 0 ₫.".into()),
            Self::Card=>Ok(total),
            _=>Ok(0),
        }
    }
}

pub struct SaleLine<'a> { pub code: &'a str, pub name: &'a str, pub quantity: i64, pub price: i64 }


#[derive(Default, Clone, PartialEq, Eq)]
pub struct Draft { pub customer: String, pub item: String, pub quantity: String, pub unit_price: String }

impl From<&Order> for Draft {
    fn from(o: &Order) -> Self {
        Self { customer: o.customer.clone(), item: o.item.clone(), quantity: o.quantity.to_string(), unit_price: o.unit_price.to_string() }
    }
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Shop { pub name:String, pub phone:String }
impl Default for Shop {
    fn default()->Self{Self{name:"Sổ Đơn · Quầy cà phê".into(),phone:String::new()}}
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Refund { pub reason:String,pub actor:String,pub time:String }
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Receipt { pub discount:Option<(i64,i64)>, pub refund:Option<Refund>, pub cash:Option<(i64,i64)>, pub card:i64, pub id:i64,pub items:String,pub total:i64,pub payment:Payment,pub staff:Option<String>, pub detail_lines:Vec<ReceiptItem>, pub shop:Shop, pub time:String }

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ReceiptItem {
    pub name:String, pub qty:i64, pub price:i64, pub options:String, pub note:String,
}
impl ReceiptItem {
    pub fn summary(&self)->String {
        let mut s=format!("{} ×{} · {}\n{}",self.name,self.qty,dong(self.qty*self.price),self.options);
        if !self.note.is_empty(){s.push_str("\nGhi chú: ");s.push_str(&self.note);}
        s
    }
}
impl From<&CartLine> for ReceiptItem {
    fn from(line:&CartLine)->Self {
        Self{name:line.item.name.clone(),qty:line.count.into(),price:line.options.price(&line.item),
            options:line.options.description(&line.item),note:line.options.note.clone()}
    }
}

pub struct Orders(pub(crate) Connection);

impl Orders {
    pub fn open(path: Option<&Path>) -> Result<Self, String> {
        let mut conn = match path { Some(p) => Connection::open(p), None => Connection::open_in_memory() }.map_err(|e| e.to_string())?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS orders (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              customer TEXT NOT NULL CHECK(length(customer) BETWEEN 1 AND 120),
              item TEXT NOT NULL CHECK(length(item) BETWEEN 1 AND 200),
              quantity INTEGER NOT NULL CHECK(quantity BETWEEN 1 AND 9999),
              unit_price INTEGER NOT NULL CHECK(unit_price BETWEEN 0 AND 1000000000),
              status INTEGER NOT NULL DEFAULT 0 CHECK(status BETWEEN 0 AND 3)
            );
            CREATE TABLE IF NOT EXISTS pos_sales (
              order_id INTEGER PRIMARY KEY REFERENCES orders(id) ON DELETE CASCADE,
              payment TEXT NOT NULL CHECK(payment IN ('cash','transfer')),
              placed_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
            );
            CREATE TABLE IF NOT EXISTS pos_items (
              order_id INTEGER NOT NULL REFERENCES pos_sales(order_id) ON DELETE CASCADE,
              code TEXT NOT NULL,
              name TEXT NOT NULL,
              quantity INTEGER NOT NULL CHECK(quantity BETWEEN 1 AND 99),
              unit_price INTEGER NOT NULL CHECK(unit_price >= 0),
              PRIMARY KEY(order_id, code)
            );
            CREATE TABLE IF NOT EXISTS pos_custom_lines (
              order_id INTEGER NOT NULL REFERENCES pos_sales(order_id) ON DELETE CASCADE,
              line_no INTEGER NOT NULL,
              code TEXT NOT NULL, name TEXT NOT NULL,
              quantity INTEGER NOT NULL CHECK(quantity BETWEEN 1 AND 99),
              unit_price INTEGER NOT NULL CHECK(unit_price >= 0),
              size TEXT NOT NULL CHECK(size IN ('S','M','L')),
              sugar INTEGER CHECK(sugar IN (30,50,100)),
              ice INTEGER CHECK(ice IN (30,50,100)),
              toppings INTEGER NOT NULL,
              description TEXT NOT NULL,
              note TEXT NOT NULL CHECK(length(note) <= 200),
              PRIMARY KEY(order_id,line_no)
            );
            CREATE TABLE IF NOT EXISTS pos_printer (
              id INTEGER PRIMARY KEY CHECK(id=1),
              ipv4 TEXT NOT NULL,
              port INTEGER NOT NULL CHECK(port BETWEEN 1 AND 65535)
            );
            CREATE TABLE IF NOT EXISTS pos_wifi (
              id INTEGER PRIMARY KEY CHECK(id=1),
              ssid TEXT NOT NULL,
              password TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS pos_shop (
              id INTEGER PRIMARY KEY CHECK(id=1),
              name TEXT NOT NULL CHECK(length(name) BETWEEN 1 AND 80),
              phone TEXT NOT NULL CHECK(length(phone)<=26)
            );
            CREATE TABLE IF NOT EXISTS pos_bill_header (
              order_id INTEGER PRIMARY KEY REFERENCES pos_sales(order_id) ON DELETE CASCADE,
              shop_name TEXT NOT NULL,
              phone TEXT NOT NULL,
              cashier TEXT NOT NULL
            );
            PRAGMA foreign_keys=ON;",
        ).map_err(|e| e.to_string())?;
        auth::schema(&conn)?;
        catalog::schema(&mut conn)?;
        crate::operations::schema(&conn)?;
        crate::discount::schema(&conn)?;
        crate::held::schema(&conn)?;
        crate::dashboard::schema(&conn)?;
        Ok(Self(conn))
    }

    pub fn list(&self) -> Result<Vec<Order>, String> {
        let mut stmt = self.0.prepare("SELECT o.id,customer,item,quantity,unit_price,status,p.payment FROM orders o LEFT JOIN pos_payments p ON p.order_id=o.id ORDER BY o.id DESC").map_err(|e| e.to_string())?;
        let rows = stmt.query_map([], |r| {
            let status = match r.get::<_, i64>(5)? { 0 => Status::New, 1 => Status::Preparing, 2 => Status::Delivered, _ => Status::Cancelled };
            Ok(Order { id: r.get(0)?, customer: r.get(1)?, item: r.get(2)?, quantity: r.get(3)?, unit_price: r.get(4)?, status, payment: r.get::<_, Option<String>>(6)?.as_deref().map(Payment::from_key) })
        }).map_err(|e| e.to_string())?;
        rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
    }

    pub fn save(&self, id: Option<i64>, draft: &Draft) -> Result<i64, String> {
        let customer = draft.customer.trim();
        let item = draft.item.trim();
        if !(1..=120).contains(&customer.chars().count()) { return Err("Nhập tên khách hàng (tối đa 120 ký tự).".into()); }
        if !(1..=200).contains(&item.chars().count()) { return Err("Nhập tên mặt hàng (tối đa 200 ký tự).".into()); }
        let q = draft.quantity.trim().parse::<i64>().ok().filter(|n| (1..=9999).contains(n)).ok_or("Số lượng phải từ 1 đến 9.999.")?;
        let p = draft.unit_price.trim().parse::<i64>().ok().filter(|n| (0..=1_000_000_000).contains(n)).ok_or("Nhập đơn giá bằng số nguyên, từ 0 đến 1 tỷ đồng.")?;
        if let Some(id) = id {
            let n = self.0.execute("UPDATE orders SET customer=?1,item=?2,quantity=?3,unit_price=?4 WHERE id=?5 AND NOT EXISTS (SELECT 1 FROM pos_sales WHERE order_id=?5)", params![customer,item,q,p,id]).map_err(|e| e.to_string())?;
            if n != 1 { return Err("Không tìm thấy đơn.".into()); }
            Ok(id)
        } else {
            self.0.execute("INSERT INTO orders(customer,item,quantity,unit_price) VALUES(?1,?2,?3,?4)", params![customer,item,q,p]).map_err(|e| e.to_string())?;
            Ok(self.0.last_insert_rowid())
        }
    }

    pub fn products(&self,s:&Session)->Result<Vec<Product>,String>{
        auth::check(&self.0,s,&[Role::Manager,Role::Staff])?;
        let mut rows=catalog::products(&self.0)?;
        if s.role()!=Role::Manager {rows.retain(|p|p.active);}
        Ok(rows)
    }
    pub fn catalog_toppings(&self,s:&Session)->Result<Vec<Topping>,String>{
        auth::check(&self.0,s,&[Role::Manager])?;
        catalog::toppings(&self.0)
    }
    pub fn save_product(&self,s:&Session,edit:bool,product:&Product)->Result<(),String>{
        auth::check(&self.0,s,&[Role::Manager])?;
        catalog::save_product(&self.0,edit,product)
    }
    pub fn save_topping(&self,s:&Session,id:Option<u32>,name:&str,price:i64,active:bool,photo:Option<&str>)->Result<(),String>{
        auth::check(&self.0,s,&[Role::Manager])?;
        catalog::save_topping(&self.0,id,name,price,active,photo)
    }

    pub fn accounts(&self)->Result<Vec<Account>,String>{auth::accounts(&self.0)}
    pub fn initialize(&mut self,name:&str,pin:&str)->Result<Session,String>{auth::initialize(&mut self.0,name,pin)}
    pub fn create_account(&self,s:&Session,name:&str,role:Role,pin:&str)->Result<Account,String>{auth::create(&self.0,s,name,role,pin)}
    pub fn login(&self,id:i64,role:Role,pin:&str)->Result<Session,String>{auth::login(&self.0,id,role,pin)}
    #[cfg(test)]
    pub fn end_shift(&self,s:&Session)->Result<(),String>{auth::end_shift(&self.0,s)}

    pub(crate) fn read_shop(db:&Connection)->Result<Shop,String>{
        let shop=db.query_row("SELECT name,phone FROM pos_shop WHERE id=1",[],|r|
            Ok(Shop{name:r.get(0)?,phone:r.get(1)?})).optional().map_err(|e|e.to_string())?;
        Ok(shop.unwrap_or_default())
    }

    pub fn shop(&self,s:&Session)->Result<Shop,String>{
        auth::check(&self.0,s,&[Role::Manager,Role::Staff])?;
        Self::read_shop(&self.0)
    }
    pub fn wifi(&self,s:&Session)->Result<(String,String),String>{
        auth::check(&self.0,s,&[Role::Manager])?;
        self.0.query_row("SELECT ssid,password FROM pos_wifi WHERE id=1",[],|r|
            Ok((r.get(0)?,r.get(1)?))).optional().map(Option::unwrap_or_default)
            .map_err(|_|"Không đọc được thông tin Wi-Fi.".into())
    }
    pub fn set_wifi(&self,s:&Session,ssid:&str,password:&str)->Result<(),String>{
        auth::check(&self.0,s,&[Role::Manager])?;
        if ssid.trim().is_empty() {
            if !password.is_empty(){return Err("Nhập tên Wi-Fi trước khi lưu mật khẩu.".into());}
            self.0.execute("DELETE FROM pos_wifi",[]).map_err(|_|"Không xóa được Wi-Fi.")?;
            return Ok(());
        }
        if ssid.len()>32 || ssid.chars().any(char::is_control) {
            return Err("Tên Wi-Fi không hợp lệ hoặc vượt quá 32 byte.".into());
        }
        if password.chars().count()>128 || password.chars().any(char::is_control) {
            return Err("Mật khẩu không hợp lệ hoặc vượt quá 128 ký tự.".into());
        }
        self.0.execute("INSERT INTO pos_wifi(id,ssid,password) VALUES(1,?1,?2)
            ON CONFLICT(id) DO UPDATE SET ssid=excluded.ssid,password=excluded.password",
            params![ssid,password]).map_err(|_|"Không lưu được Wi-Fi.")?;
        Ok(())
    }

    pub fn set_shop(&self,s:&Session,name:&str,phone:&str)->Result<(),String>{
        auth::check(&self.0,s,&[Role::Manager])?;
        let (name,phone)=(name.trim(),phone.trim());
        if !(1..=80).contains(&name.chars().count()) || name.chars().any(char::is_control) {
            return Err("Nhập tên cửa hàng (1–80 ký tự).".into());
        }
        if !phone.is_empty() && (phone.len()>26 || !phone.bytes().all(|b|b.is_ascii_digit() || b"+ ().-".contains(&b))
            || !(6..=16).contains(&phone.bytes().filter(u8::is_ascii_digit).count())) {
            return Err("Số điện thoại cửa hàng không hợp lệ.".into());
        }
        self.0.execute("INSERT INTO pos_shop(id,name,phone) VALUES(1,?1,?2)
            ON CONFLICT(id) DO UPDATE SET name=excluded.name,phone=excluded.phone",
            params![name,phone]).map_err(|e|e.to_string())?;
        Ok(())
    }
    pub fn quote_header(&self,s:&Session)->Result<(Shop,String),String>{
        let shop=self.shop(s)?;
        let time=self.0.query_row("SELECT strftime('%d/%m/%Y %H:%M:%S','now','+7 hours')",[],|r|r.get(0))
            .map_err(|e|e.to_string())?;
        Ok((shop,time))
    }

    pub fn printer(&self,s:&Session)->Result<Option<std::net::SocketAddrV4>,String>{
        auth::check(&self.0,s,&[Role::Manager,Role::Staff])?;
        let row=self.0.query_row("SELECT ipv4,port FROM pos_printer WHERE id=1",[],|r|
            Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?))).optional().map_err(|e|e.to_string())?;
        row.map(|(ip,port)|crate::printing::endpoint(&ip,&port.to_string())).transpose()
    }

    pub fn set_printer(&self,s:&Session,endpoint:Option<std::net::SocketAddrV4>)->Result<(),String>{
        auth::check(&self.0,s,&[Role::Manager])?;
        if let Some(a)=endpoint {
            crate::printing::endpoint(&a.ip().to_string(),&a.port().to_string())?;
            self.0.execute("INSERT OR REPLACE INTO pos_printer(id,ipv4,port) VALUES(1,?1,?2)",
                params![a.ip().to_string(),i64::from(a.port())]).map_err(|e|e.to_string())?;
        } else { self.0.execute("DELETE FROM pos_printer WHERE id=1",[]).map_err(|e|e.to_string())?; }
        Ok(())
    }

    pub fn receipts(&self,s:&Session)->Result<Vec<Receipt>,String>{self.receipts_where(s,None,None)}
    pub fn receipts_on(&self,s:&Session,day:&str)->Result<Vec<Receipt>,String>{self.receipts_where(s,None,Some(day))}

    pub fn paid_receipt(&self,s:&Session,id:i64)->Result<Receipt,String>{
        auth::check(&self.0,s,&[Role::Manager,Role::Staff])?;
        self.receipts_where(s,Some(id),None)?.pop().ok_or("Không tìm thấy phiếu đã thanh toán.".into())
    }

    fn receipts_where(&self,s:&Session,only_id:Option<i64>,day:Option<&str>)->Result<Vec<Receipt>,String>{
        auth::check(&self.0,s,&Role::ALL)?;
        let current=Self::read_shop(&self.0)?;
        let mut q=self.0.prepare("SELECT o.id,o.item,o.unit_price,p.payment,COALESCE(h.cashier,u.name),
            h.shop_name,h.phone,strftime('%d/%m/%Y %H:%M:%S',p.placed_at,'+7 hours'), rf.reason,rf.actor_name,strftime('%d/%m/%Y %H:%M',rf.recorded_at,'+7 hours'), c.tendered,c.change_due,d.gross,d.saved
            ,p.card_amount FROM pos_payments p JOIN orders o ON o.id=p.order_id
            LEFT JOIN pos_sale_discounts d ON d.order_id=p.order_id
            LEFT JOIN pos_refunds rf ON rf.order_id=p.order_id
            LEFT JOIN pos_cash_received c ON c.order_id=p.order_id
            LEFT JOIN pos_bill_header h ON h.order_id=p.order_id
            LEFT JOIN sale_attribution a ON a.order_id=p.order_id
            LEFT JOIN local_accounts u ON u.id=a.account_id
            LEFT JOIN shifts sh ON sh.id=a.shift_id
            WHERE (?1 != 'staff' OR (a.account_id=?2 AND sh.ended_at IS NULL)) AND (?3 IS NULL OR o.id=?3)
            AND (?4 IS NULL OR date(p.placed_at,'+7 hours')=?4)
            ORDER BY o.id DESC").map_err(|e|e.to_string())?;
        let rows=q.query_map(params![s.role().key(),s.id(),only_id,day],|r|Ok(Receipt{
            id:r.get(0)?,items:r.get(1)?,total:r.get(2)?,
            payment:Payment::from_key(&r.get::<_,String>(3)?),card:r.get(15)?,
            staff:r.get(4)?,detail_lines:Vec::new(),
            refund:match r.get::<_,Option<String>>(8)?{Some(reason)=>Some(Refund{reason,actor:r.get(9)?,time:r.get(10)?}),None=>None},
            cash:match r.get::<_,Option<i64>>(11)?{Some(tendered)=>Some((tendered,r.get(12)?)),None=>None},
            discount:match r.get::<_,Option<i64>>(13)?{Some(gross)=>Some((gross,r.get(14)?)),None=>None},
            shop:Shop{name:r.get::<_,Option<String>>(5)?.unwrap_or_else(||current.name.clone()),
                phone:r.get::<_,Option<String>>(6)?.unwrap_or_else(||current.phone.clone())},
            time:r.get::<_,Option<String>>(7)?.unwrap_or_else(||"Không rõ".into())
        })).map_err(|e|e.to_string())?;
        let mut result=rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())?;
        let mut detail=self.0.prepare("SELECT name,quantity,unit_price,description,note FROM pos_custom_lines WHERE order_id=?1 ORDER BY line_no").map_err(|e|e.to_string())?;
        for receipt in &mut result {
            receipt.detail_lines=detail.query_map([receipt.id],|r|{
                let (name,qty,price,opts,note):(String,i64,i64,String,String)=(r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?);
                Ok(ReceiptItem{name,qty,price,options:opts,note})
            }).map_err(|e|e.to_string())?.collect::<Result<_,_>>().map_err(|e|e.to_string())?;
        }
        Ok(result)
    }

    #[cfg(test)]
    pub fn checkout_custom_as(&mut self,s:&Session,cart:&[CartLine],payment:Payment)->Result<i64,String>{
        self.checkout_tendered(s,cart,payment,None,None)
    }
    #[cfg(test)]
    pub fn checkout_tendered(&mut self,s:&Session,cart:&[CartLine],payment:Payment,tendered:Option<i64>,held:Option<crate::held::HeldKey>)->Result<i64,String>{
        self.checkout_discounted(s,cart,payment,tendered,held,Discount::None)
    }
    pub(crate) fn checkout_discounted(&mut self,s:&Session,cart:&[CartLine],payment:Payment,tendered:Option<i64>,
        held:Option<crate::held::HeldKey>,discount:Discount)->Result<i64,String>{
        auth::check(&self.0,s,&[Role::Manager,Role::Staff])?;
        if cart.len()>100 || cart.iter().any(|l|!l.options.valid(&l.item)) {
            return Err("Tùy chọn món không hợp lệ.".into());
        }
        let current=catalog::load_products(&self.0,false)?;
        for line in cart {
            let Some(now)=current.iter().find(|p|p.code==line.item.code) else {
                return Err(format!("{} không còn bán. Hãy đổi món hoặc hủy đơn.",line.item.name));
            };
            if !now.sells_size(line.options.size) {
                return Err(format!("{} đã ngừng bán size {}. Hãy chọn lại size.",now.name,line.item.size_names[line.options.size]));
            }
            if !line.options.valid(now) || now.name!=line.item.name || now.category!=line.item.category
                || line.options.price(now)!=line.options.price(&line.item)
                || line.options.description(now)!=line.options.description(&line.item)
            {
                return Err(format!("{} đã đổi giá hoặc tùy chọn. Sửa lại món trước khi thu tiền.",line.item.name));
            }
        }
        let lines=cart.iter().map(|l| SaleLine {code:&l.item.code,name:&l.item.name,
            quantity:i64::from(l.count),price:l.options.price(&l.item)}).collect::<Vec<_>>();
        self.checkout_impl(&lines,payment,Some(s),Some(cart),tendered,held,discount)
    }

    #[cfg(test)]
    pub fn checkout_as(&mut self,s:&Session,lines:&[SaleLine<'_>],payment:Payment)->Result<i64,String>{
        auth::check(&self.0,s,&[Role::Manager,Role::Staff])?;
        self.checkout_impl(lines,payment,Some(s),None,None,None,Discount::None)
    }
    #[cfg(test)]
    fn checkout(&mut self,lines:&[SaleLine<'_>],payment:Payment)->Result<i64,String>{
        self.checkout_impl(lines,payment,None,None,None,None,Discount::None)
    }
    fn checkout_impl(&mut self, lines: &[SaleLine<'_>], payment: Payment, session:Option<&Session>, custom:Option<&[CartLine]>, tendered:Option<i64>, held:Option<crate::held::HeldKey>, discount:Discount) -> Result<i64, String> {
        if lines.is_empty() { return Err("Giỏ hàng đang trống.".into()); }
        let mut total = 0_i64;
        for line in lines {
            if !(1..=99).contains(&line.quantity) || line.price < 0 {
                return Err("Số lượng hoặc đơn giá không hợp lệ.".into());
            }
            total = total.checked_add(line.price.checked_mul(line.quantity).ok_or("Tổng tiền quá lớn.")?).ok_or("Tổng tiền quá lớn.")?;
        }
        let price=discount.price(total)?;
        let total=price.due;
        let card=payment.card_amount(total,tendered)?;
        let cash_received=match payment{
            Payment::Cash=>{
                let received=tendered.unwrap_or(total);
                if !(total..=100_000_000_000).contains(&received){return Err("Tiền khách đưa chưa đủ hoặc vượt giới hạn.".into());}
                Some((received,received-total))
            },
            Payment::Mixed=>Some((total-card,0)),
            Payment::Card|Payment::Transfer=>None,
        };
        let summary = lines.iter().map(|l| format!("{} ×{}", l.name, l.quantity)).collect::<Vec<_>>().join(", ");
        let summary: String = if summary.chars().count() > 199 { summary.chars().take(199).chain(std::iter::once('…')).collect() } else { summary };
        let tx = self.0.transaction().map_err(|e| e.to_string())?;
        tx.execute("INSERT INTO orders(customer,item,quantity,unit_price,status) VALUES(?1,?2,1,?3,2)", params!["Khách tại quầy",summary,total]).map_err(|e| e.to_string())?;
        let id = tx.last_insert_rowid();
        tx.execute("INSERT INTO pos_sales(order_id,payment) VALUES(?1,?2)", params![id,payment.key()]).map_err(|e| e.to_string())?;
        if card>0 {
            tx.execute("INSERT INTO pos_card_payments(order_id,amount) VALUES(?1,?2)",params![id,card]).map_err(|e|e.to_string())?;
        }
        if let Some((kind,value))=discount.fields(){
            tx.execute("INSERT INTO pos_sale_discounts(order_id,kind,value,gross,saved) VALUES(?1,?2,?3,?4,?5)",
                params![id,kind,value,price.gross,price.saved]).map_err(|e|e.to_string())?;
        }
        if let Some((received,change))=cash_received{
            tx.execute("INSERT INTO pos_cash_received(order_id,tendered,change_due) VALUES(?1,?2,?3)",params![id,received,change]).map_err(|e|e.to_string())?;
        }
        if let Some(cart)=custom {
            let mut insert=tx.prepare("INSERT INTO pos_custom_lines
                (order_id,line_no,code,name,quantity,unit_price,size,sugar,ice,toppings,description,note)
                VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)").map_err(|e|e.to_string())?;
            for (i,(line, cart)) in lines.iter().zip(cart).enumerate() {
                let opts:&Options=&cart.options;
                let drink=cart.item.category.has_sugar_ice();
                insert.execute(params![id,i as i64,line.code,line.name,line.quantity,line.price,SIZES[opts.size],
                    drink.then_some(opts.sugar),drink.then_some(opts.ice),opts.toppings,opts.description(&cart.item),opts.note.trim()])
                    .map_err(|e|e.to_string())?;
            }
        } else {
            let mut insert = tx.prepare("INSERT INTO pos_items(order_id,code,name,quantity,unit_price) VALUES(?1,?2,?3,?4,?5)").map_err(|e| e.to_string())?;
            for line in lines { insert.execute(params![id,line.code,line.name,line.quantity,line.price]).map_err(|e| e.to_string())?; }
        }
        if let Some(s)=session {
            if let Some(key)=held {crate::held::consume(&tx,s,key)?;}
            let shop=Self::read_shop(&tx)?;
            tx.execute("INSERT INTO pos_bill_header(order_id,shop_name,phone,cashier) VALUES(?1,?2,?3,?4)",
                params![id,shop.name,shop.phone,s.name()]).map_err(|e|e.to_string())?;
            let shift=auth::start_shift(&tx,s)?;
            tx.execute("INSERT INTO sale_attribution(order_id,account_id,shift_id) VALUES(?1,?2,?3)",params![id,s.id(),shift]).map_err(|e|e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(id)
    }

    pub fn save_with_status(&mut self, id: Option<i64>, draft: &Draft, status: Status) -> Result<i64, String> {
        self.0.execute_batch("BEGIN IMMEDIATE").map_err(|e| e.to_string())?;
        let result = self.save(id, draft).and_then(|saved| {
            if id.is_some() { self.set_status(saved, status)?; }
            Ok(saved)
        });
        match result {
            Ok(saved) => match self.0.execute_batch("COMMIT") {
                Ok(()) => Ok(saved),
                Err(e) => { let _ = self.0.execute_batch("ROLLBACK"); Err(e.to_string()) }
            },
            Err(e) => { let _ = self.0.execute_batch("ROLLBACK"); Err(e) }
        }
    }

    pub fn set_status(&self, id: i64, status: Status) -> Result<(), String> {
        let current = self.0.query_row("SELECT status FROM orders WHERE id = ?1", [id], |r| r.get::<_, i64>(0)).optional().map_err(|e| e.to_string())?;
        if current.is_none() { return Err("Không tìm thấy đơn.".into()); }
        let changed=self.0.execute("UPDATE orders SET status=?1 WHERE id=?2 AND NOT EXISTS (SELECT 1 FROM pos_sales WHERE order_id=?2)", params![status.code(),id]).map_err(|e| e.to_string())?;
        if changed==0{return Err("Không sửa trạng thái của hóa đơn đã thu tiền.".into());}
        Ok(())
    }
}

pub fn dong(n: i64) -> String {
    let s = n.unsigned_abs().to_string();
    let mut o = String::with_capacity(s.len() + s.len()/3 + 4);
    if n < 0 { o.push('-'); }
    for (i,c) in s.chars().enumerate() {
        if i > 0 && (s.len()-i)%3 == 0 { o.push('.'); }
        o.push(c);
    }
    o.push_str(" ₫");
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::Category;
    fn fixture() -> Draft {
        Draft { customer: "Khách thử".into(), item: "Trà đào".into(), quantity: "2".into(), unit_price: "35000".into() }
    }
    #[test]
    fn wifi_is_private_to_manager_and_persists_per_shop() {
        let tmp=tempfile::tempdir().unwrap();
        let path=tmp.path().join("wifi.sqlite");
        let mut db=Orders::open(Some(&path)).unwrap();
        let owner=db.initialize("An","193527").unwrap();
        let staff=db.create_account(&owner,"Lan",Role::Staff,"283624").unwrap();
        let staff=db.login(staff.id,Role::Staff,"283624").unwrap();
        assert!(db.wifi(&staff).is_err());
        assert!(db.set_wifi(&staff,"other","").is_err());
        db.set_wifi(&owner,"Cà phê"," abc! ").unwrap();
        assert!(db.set_wifi(&owner,"","bad").is_err());
        drop(db);
        let db=Orders::open(Some(&path)).unwrap();
        assert_eq!(db.wifi(&owner).unwrap(),("Cà phê".into()," abc! ".into()));
        db.set_wifi(&owner,"Guest","").unwrap();
        assert_eq!(db.wifi(&owner).unwrap(),("Guest".into(),String::new()));
        db.set_wifi(&owner,"","").unwrap();
        assert_eq!(db.wifi(&owner).unwrap(),Default::default());
    }

    #[test]
    fn catalog_is_manager_only_and_receipt_is_a_snapshot() {
        let tmp=tempfile::tempdir().unwrap();
        let path=tmp.path().join("catalog.sqlite");
        let mut db=Orders::open(Some(&path)).unwrap();
        let manager=db.initialize("Quản lý","193527").unwrap();
        let user=db.create_account(&manager,"Lan",Role::Staff,"283624").unwrap();
        let staff=db.login(user.id,Role::Staff,"283624").unwrap();
        let user=db.create_account(&manager,"Minh",Role::Accountant,"538271").unwrap();
        let accountant=db.login(user.id,Role::Accountant,"538271").unwrap();
        assert!(db.catalog_toppings(&staff).is_err());
        assert!(db.products(&accountant).is_err());
        assert!(db.save_topping(&staff,None,"Thạch lá dứa",6000,true,None).is_err());
        db.save_topping(&manager,None,"Thạch lá dứa",6000,true,Some("menu:CF01")).unwrap();
        assert_eq!(db.catalog_toppings(&manager).unwrap()[4].photo.as_deref(),Some("menu:CF01"));
        assert!(db.save_topping(&manager,None,"thach la dua",6000,true,None).is_err());
        let mut product=Product{code:"TR99".into(),name:"Trà sen lá dứa".into(),category:Category::Tea,group_id:1,photo:None,
            prices:[24_000,29_000,37_000],sizes:7,size_names:catalog::size_names(),size_photos:Default::default(),active:true,assigned:1<<4,toppings:Vec::new()};
        assert!(db.save_product(&staff,false,&product).is_err());
        db.save_product(&manager,false,&product).unwrap();
        assert!(db.save_product(&manager,false,&product).is_err());
        let ordered=db.products(&staff).unwrap().into_iter().find(|p|p.code=="TR99").unwrap();
        let line=CartLine{item:ordered,count:1,options:Options{size:2,toppings:1<<4,..Options::default()}};
        let id=db.checkout_custom_as(&staff,std::slice::from_ref(&line),Payment::Cash).unwrap();
        db.save_topping(&manager,Some(4),"Thạch mới",8000,false,None).unwrap();
        assert!(db.checkout_custom_as(&staff,&[line],Payment::Cash).is_err());
        product.active=false;
        db.save_product(&manager,true,&product).unwrap();
        drop(db);
        let db=Orders::open(Some(&path)).unwrap();
        let manager=db.login(1,Role::Manager,"193527").unwrap();
        let staff=db.login(staff.id(),Role::Staff,"283624").unwrap();
        assert_eq!(db.products(&staff).unwrap().len(),10);
        assert_eq!(db.products(&manager).unwrap().len(),11);
        let bill=db.paid_receipt(&manager,id).unwrap();
        assert_eq!(bill.total,43_000);
        assert!(bill.detail_lines[0].summary().contains("Thạch lá dứa"));
        assert!(!bill.detail_lines[0].summary().contains("Thạch mới"));
    }

    #[test]
    fn create_edit_deliver_and_reopen_sqlite() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("orders.sqlite3");
        {
            let db = Orders::open(Some(&path)).unwrap();
            let id = db.save(None, &fixture()).unwrap();
            let mut updated = fixture();
            updated.quantity = "3".into();
            let mut db = db;
            db.save_with_status(Some(id), &updated, Status::Delivered).unwrap();
        }
        let db = Orders::open(Some(&path)).unwrap();
        let all = db.list().unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].quantity, 3);
        assert_eq!(all[0].status, Status::Delivered);
        assert_eq!(dong(all[0].quantity * all[0].unit_price), "105.000 ₫");
    }
    #[test]
    fn checkout_persists_lines_payment_and_total_as_one_sale() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("orders.sqlite3");
        let mut db = Orders::open(Some(&path)).unwrap();
        let a = SaleLine{code:"A",name:"Cà phê",quantity:2,price:29000};
        let b = SaleLine{code:"B",name:"Bạc xỉu",quantity:1,price:39000};
        let id = db.checkout(&[a,b],Payment::Transfer).unwrap();
        drop(db);
        let db = Orders::open(Some(&path)).unwrap();
        let orders = db.list().unwrap();
        assert_eq!(orders[0].unit_price,97000);
        assert_eq!(orders[0].payment,Some(Payment::Transfer));
        let count: i64 = db.0.query_row("SELECT count(*) FROM pos_items WHERE order_id=?1",[id],|r|r.get(0)).unwrap();
        assert_eq!(count,2);
        assert!(db.save(Some(id),&fixture()).is_err());
    }
    #[test]
    fn repeated_item_code_rolls_back_the_sale() {
        let mut db = Orders::open(None).unwrap();
        let a = SaleLine{code:"A",name:"Cà phê",quantity:2,price:29000};
        let duplicate = SaleLine{code:"A",name:"Cà phê",quantity:1,price:29000};
        assert!(db.checkout(&[a,duplicate],Payment::Cash).is_err());
        assert!(db.list().unwrap().is_empty());
    }

    #[test]
    fn role_scope_and_totals_survive_reopen() {
        let dir=tempfile::tempdir().unwrap(); let path=dir.path().join("roles.sqlite");
        let mut db=Orders::open(Some(&path)).unwrap();
        let manager=db.initialize("Quan Ly","193527").unwrap();
        assert!(db.initialize("Other","193528").is_err());
        let a=db.create_account(&manager,"Lan",Role::Staff,"283624").unwrap();
        let b=db.create_account(&manager,"Bao",Role::Staff,"372819").unwrap();
        let k=db.create_account(&manager,"Minh",Role::Accountant,"538271").unwrap();
        assert!(db.login(a.id,Role::Accountant,"283624").is_err());
        assert!(db.login(a.id,Role::Staff,"000000").is_err());
        let sa=db.login(a.id,a.role,"283624").unwrap(); let sb=db.login(b.id,b.role,"372819").unwrap();
        let sk=db.login(k.id,k.role,"538271").unwrap();
        let sale=|price|SaleLine{code:"CF03",name:"Tra",quantity:1,price};
        assert_eq!(db.checkout_as(&sk,&[sale(1)],Payment::Cash).unwrap_err(),auth::DENIED);
        assert_eq!(db.create_account(&sa,"Fake",Role::Accountant,"538272").unwrap_err(),auth::DENIED);
        db.checkout_as(&sa,&[sale(74000)],Payment::Transfer).unwrap();
        db.checkout_as(&sb,&[sale(35000)],Payment::Cash).unwrap();
        let unpaid=db.save(None,&fixture()).unwrap(); db.set_status(unpaid,Status::Delivered).unwrap();
        drop(db);
        let db=Orders::open(Some(&path)).unwrap();
        let sa=db.login(a.id,a.role,"283624").unwrap();
        let sk=db.login(k.id,k.role,"538271").unwrap();
        assert_eq!(db.receipts(&sa).unwrap().iter().map(|r|r.total).sum::<i64>(),74000);
        assert_eq!(db.receipts(&sk).unwrap().iter().map(|r|r.total).sum::<i64>(),109000);
        assert!(db.end_shift(&sk).is_err()); db.end_shift(&sa).unwrap();
        assert!(db.receipts(&sa).unwrap().is_empty());
        assert_eq!(db.receipts(&sk).unwrap().len(),2);
    }
    #[test]
    fn locks_repeated_wrong_pins_and_does_not_store_plaintext() {
        let mut db=Orders::open(None).unwrap();let m=db.initialize("Manager","193527").unwrap();
        for _ in 0..5 {assert!(db.login(m.id(),Role::Manager,"000000").is_err());}
        assert!(db.login(m.id(),Role::Manager,"193527").unwrap_err().contains("60 giây"));
        let stored:String=db.0.query_row("SELECT pin_hash FROM local_accounts WHERE id=?1",[m.id()],|r|r.get(0)).unwrap();
        assert!(stored.starts_with("$argon2id$"));assert_ne!(stored,"193527");
    }

    #[test]
    fn keeps_variants_and_customer_notes_after_sqlite_reopen() {
        let dir=tempfile::tempdir().unwrap();
        let path=dir.path().join("options.sqlite");
        let mut db=Orders::open(Some(&path)).unwrap();
        let manager=db.initialize("Manager","193527").unwrap();
        let legacy=SaleLine {code:"CF02",name:"Bạc xỉu dừa",quantity:1,price:39000};
        let legacy_id=db.checkout(&[legacy],Payment::Cash).unwrap();
        let normal=Options::default();
        assert_eq!((normal.sugar,normal.ice,normal.size),(50,50,1));
        let custom=Options {size:2,sugar:30,ice:100,toppings:1,note:"Để riêng topping".into()};
        let food=crate::menu::MENU.iter().position(|m|m.category==Category::Food).unwrap();
        let food_opts=Options {toppings:8,note:"Không thêm hành".into(),..Options::default()};
        let cart=[CartLine{item:catalog::sample(1),count:1,options:normal},CartLine{item:catalog::sample(1),count:1,options:custom},
            CartLine{item:catalog::sample(food),count:1,options:food_opts}];
        let id=db.checkout_custom_as(&manager,&cart,Payment::Transfer).unwrap();
        let bad=CartLine {item:catalog::sample(food),count:1,options:Options{toppings:1,..Options::default()}};
        assert!(db.checkout_custom_as(&manager,&[bad],Payment::Cash).is_err());
        drop(db);
        let db=Orders::open(Some(&path)).unwrap();
        let rows=db.receipts(&db.login(manager.id(),Role::Manager,"193527").unwrap()).unwrap();
        assert_eq!(rows.len(),2);
        assert_eq!((rows[0].id,rows[0].total),(id,123_000));
        assert_eq!(rows[0].detail_lines.len(),3);
        assert!(rows[0].detail_lines[0].summary().contains("Size M · Đường 50% · Đá 50%"));
        assert!(rows[0].detail_lines[1].summary().contains("Size L · Đường 30% · Đá 100% · Trân châu\nGhi chú: Để riêng topping"));
        assert!(rows[0].detail_lines[2].summary().contains("Thêm trứng\nGhi chú: Không thêm hành"));
        assert!(!rows[0].detail_lines[2].summary().contains("Đường"));
        assert_eq!(rows[1].id,legacy_id);
        assert!(rows[1].detail_lines.is_empty());
    }

    #[test]
    fn reprint_retains_shop_phone_cashier_and_original_payment_time() {
        let dir=tempfile::tempdir().unwrap();
        let path=dir.path().join("receipt.sqlite");
        let mut db=Orders::open(Some(&path)).unwrap();
        let manager=db.initialize("Chủ quán","193527").unwrap();
        let cashier=db.create_account(&manager,"Lan",Role::Staff,"283624").unwrap();
        let staff=db.login(cashier.id,Role::Staff,"283624").unwrap();
        db.set_shop(&manager,"Quán Trà Mây","0000000000").unwrap();
        let cart=[CartLine {item:catalog::sample(1),count:1,options:Options::default()}];
        let id=db.checkout_custom_as(&staff,&cart,Payment::Transfer).unwrap();
        db.0.execute("UPDATE pos_sales SET placed_at='2026-12-19 18:05:06' WHERE order_id=?1",[id]).unwrap();
        db.set_shop(&manager,"Tên cửa hàng mới","0000000001").unwrap();
        drop(db);
        let db=Orders::open(Some(&path)).unwrap();
        let manager=db.login(manager.id(),Role::Manager,"193527").unwrap();
        let receipt=db.paid_receipt(&manager,id).unwrap();
        assert_eq!(receipt.shop.name,"Quán Trà Mây");
        assert_eq!(receipt.shop.phone,"0000000000");
        assert_eq!(receipt.staff.as_deref(),Some("Lan"));
        assert_eq!(receipt.time,"20/12/2026 01:05:06");
        assert_eq!(db.receipts(&manager).unwrap().len(),1);
    }

    #[test]
    fn rejects_invalid_quantities_and_missing_orders() {
        let db = Orders::open(None).unwrap();
        let mut d = fixture();
        d.quantity = "0".into();
        assert!(db.save(None, &d).is_err());
        assert!(db.list().unwrap().is_empty());
        assert!(db.set_status(32, Status::Preparing).is_err());
    }
}
