use rusqlite::{Connection, params};
use crate::{menu::{Category,Drink,MENU},customize::TOPPINGS};

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Topping { pub id:u32, pub name:String, pub price:i64, pub active:bool }
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Product {
    pub code:String, pub name:String, pub category:Category, pub prices:[i64;3],
    pub active:bool, pub assigned:i64, pub toppings:Vec<Topping>,
}
impl Product {
    pub fn art(&self)->Drink {
        MENU.iter().find(|m|m.code==self.code && m.category==self.category)
            .or_else(||MENU.iter().find(|m|m.category==self.category)).copied().unwrap_or(MENU[0])
    }
    pub fn mask(&self)->i64 {
        self.toppings.iter().filter(|t|t.active && self.assigned & (1_i64<<t.id)!=0)
            .fold(0,|m,t|m|(1_i64<<t.id))
    }
}
pub const GROUPS:[(Category,&str);4]=[(Category::Coffee,"Cà phê"),(Category::Tea,"Trà trái cây"),(Category::Blend,"Đá xay"),(Category::Food,"Món ăn")];
pub fn group(c:Category)->usize { GROUPS.iter().position(|(x,_)|*x==c).unwrap() }
fn err(e:rusqlite::Error)->String { e.to_string() }

pub fn schema(db:&mut Connection)->Result<(),String>{
    let tx=db.transaction().map_err(err)?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS catalog_items(code TEXT PRIMARY KEY,name TEXT NOT NULL,category INTEGER NOT NULL CHECK(category BETWEEN 0 AND 3), small INTEGER NOT NULL,medium INTEGER NOT NULL,large INTEGER NOT NULL, active INTEGER NOT NULL, assigned INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS catalog_toppings(id INTEGER PRIMARY KEY CHECK(id BETWEEN 0 AND 61),name TEXT NOT NULL,price INTEGER NOT NULL,active INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS catalog_seed(singleton INTEGER PRIMARY KEY CHECK(singleton=1));").map_err(err)?;
    if tx.execute("INSERT OR IGNORE INTO catalog_seed VALUES(1)",[]).map_err(err)?==1 {
        for (id,(name,price)) in TOPPINGS.iter().enumerate(){
            tx.execute("INSERT INTO catalog_toppings VALUES(?1,?2,?3,1)",params![id as i64,name,price]).map_err(err)?;
        }
        for d in MENU {
            tx.execute("INSERT INTO catalog_items VALUES(?1,?2,?3,?4,?4,?5,1,?6)",params![d.code,d.name,group(d.category) as i64,d.price,d.price+8000,if d.category==Category::Food{8}else{7}]).map_err(err)?;
        }
    }
    tx.commit().map_err(err)
}
pub fn toppings(db:&Connection)->Result<Vec<Topping>,String>{
    let mut stmt=db.prepare("SELECT id,name,price,active FROM catalog_toppings ORDER BY id").map_err(err)?;
    stmt.query_map([],|r|Ok(Topping{id:r.get(0)?,name:r.get(1)?,price:r.get(2)?,active:r.get(3)?})).map_err(err)?.collect::<Result<_,_>>().map_err(err)
}
pub fn products(db:&Connection)->Result<Vec<Product>,String>{
    let all=toppings(db)?;
    let mut stmt=db.prepare("SELECT code,name,category,small,medium,large,active,assigned FROM catalog_items ORDER BY rowid").map_err(err)?;
    stmt.query_map([],|r|Ok(Product{code:r.get(0)?,name:r.get(1)?,category:GROUPS[r.get::<_,usize>(2)?].0,
        prices:[r.get(3)?,r.get(4)?,r.get(5)?],active:r.get(6)?,assigned:r.get(7)?,toppings:all.clone()}))
        .map_err(err)?.collect::<Result<_,_>>().map_err(err)
}
fn valid_name(name:&str)->bool { (1..=80).contains(&name.chars().count()) && !name.chars().any(char::is_control) }
pub fn save_product(db:&Connection,edit:bool,p:&Product)->Result<(),String>{
    if !valid_name(p.name.trim()) || p.code.is_empty() || p.code.len()>16 || !p.code.bytes().all(|c|c.is_ascii_uppercase()||c.is_ascii_digit()||c==b'-') {
        return Err("Nhập tên và mã món (A–Z, 0–9 hoặc dấu gạch).".into());
    }
    if p.prices.iter().any(|price|!(0..=10_000_000).contains(price)){return Err("Giá mỗi size phải từ 0 đến 10 triệu đồng.".into());}
    if !edit && db.query_row("SELECT EXISTS(SELECT 1 FROM catalog_items WHERE code=?1)",[&p.code],|r|r.get::<_,bool>(0)).map_err(err)? {
        return Err("Mã món đã tồn tại.".into());
    }
    let allowed=toppings(db)?.iter().fold(0_i64,|m,t|m|(1_i64<<t.id));
    if p.assigned & !allowed != 0 {return Err("Có topping không hợp lệ.".into());}
    let query=if edit {"UPDATE catalog_items SET name=?2,category=?3,small=?4,medium=?5,large=?6,active=?7,assigned=?8 WHERE code=?1"}
        else {"INSERT INTO catalog_items VALUES(?1,?2,?3,?4,?5,?6,?7,?8)"};
    if db.execute(query,params![p.code,p.name.trim(),group(p.category) as i64,p.prices[0],p.prices[1],p.prices[2],p.active,p.assigned]).map_err(err)?!=1 {
        return Err("Không tìm thấy món.".into());
    }
    Ok(())
}
pub fn save_topping(db:&Connection,id:Option<u32>,name:&str,price:i64,active:bool)->Result<(),String>{
    let name=name.trim();
    if !valid_name(name)||!(0..=10_000_000).contains(&price){return Err("Nhập tên và giá topping từ 0 đến 10 triệu đồng.".into());}
    if toppings(db)?.iter().any(|t|Some(t.id)!=id && crate::menu::folded(&t.name)==crate::menu::folded(name)){
        return Err("Tên topping đã tồn tại.".into());
    }
    let n=if let Some(id)=id {
        db.execute("UPDATE catalog_toppings SET name=?1,price=?2,active=?3 WHERE id=?4",params![name,price,active,id]).map_err(err)?
    }else{
        db.execute("INSERT INTO catalog_toppings SELECT COALESCE(MAX(id),-1)+1,?1,?2,?3 FROM catalog_toppings HAVING COALESCE(MAX(id),-1)<61",params![name,price,active]).map_err(err)?
    };
    if n!=1 {return Err("Không tìm thấy topping hoặc đã đủ 62 topping.".into());}
    Ok(())
}

#[cfg(test)]
pub fn sample(index:usize)->Product{
    let mut db=Connection::open_in_memory().unwrap();
    schema(&mut db).unwrap(); products(&db).unwrap().remove(index)
}
