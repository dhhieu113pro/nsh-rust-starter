use rusqlite::{Connection, params};
use crate::{menu::{Category,Drink,MENU},customize::TOPPINGS};
use crate::{orders::Orders,auth::{self,Role,Session}};
use nsh_core::prelude::SharedString;

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Group {
    pub id:i64, pub name:String, pub kind:Category, pub count:usize, pub photo:Option<SharedString>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Topping { pub id:u32, pub name:String, pub price:i64, pub active:bool, #[serde(skip)] pub photo:Option<SharedString> }
pub fn size_names()->[String;3]{crate::customize::SIZES.map(str::to_owned)}
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Product {
    #[serde(default="all_sizes")] pub sizes:u8,
    #[serde(default="size_names")] pub size_names:[String;3],
    #[serde(skip)] pub size_photos:[Option<SharedString>;3],
    #[serde(default)] pub group_id:i64,
    #[serde(skip)] pub photo:Option<SharedString>,
    pub code:String, pub name:String, pub category:Category, pub prices:[i64;3],
    pub active:bool, pub assigned:i64, pub toppings:Vec<Topping>,
}
fn all_sizes()->u8 { 0b111 }
impl Product {
    pub fn sells_size(&self,index:usize)->bool {
        index < self.prices.len() && self.sizes & (1 << index) != 0
    }
    pub fn default_size(&self)->usize {
        [1,0,2].into_iter().find(|&i|self.sells_size(i)).unwrap_or(1)
    }
    pub fn art(&self)->Drink {
        self.category.artwork(&self.code)
    }
    pub fn mask(&self)->i64 {
        self.toppings.iter().filter(|t|t.active && self.assigned & (1_i64<<t.id)!=0)
            .fold(0,|m,t|m|(1_i64<<t.id))
    }
}
pub const GROUPS:[(Category,&str);5]=[(Category::Coffee,"Cà phê"),(Category::Tea,"Trà trái cây"),(Category::Blend,"Đá xay"),(Category::Food,"Món ăn"),(Category::Other,"Khác")];
// Older installations constrain both category and kind to 0..3. Other shares
// the non-drink recipe with Food but retains its own identity on the group.
fn recipe(c:Category)->i64 {group(if c==Category::Other{Category::Food}else{c}) as i64}
pub fn group(c:Category)->usize { GROUPS.iter().position(|(x,_)|*x==c).unwrap() }
fn err(e:rusqlite::Error)->String { e.to_string() }

pub fn schema(db:&mut Connection)->Result<(),String>{
    let tx=db.transaction().map_err(err)?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS catalog_items(code TEXT PRIMARY KEY,name TEXT NOT NULL,category INTEGER NOT NULL CHECK(category BETWEEN 0 AND 3), small INTEGER NOT NULL,medium INTEGER NOT NULL,large INTEGER NOT NULL, active INTEGER NOT NULL, assigned INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS catalog_toppings(id INTEGER PRIMARY KEY CHECK(id BETWEEN 0 AND 61),name TEXT NOT NULL,price INTEGER NOT NULL,active INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS catalog_seed(singleton INTEGER PRIMARY KEY CHECK(singleton=1));").map_err(err)?;
    if tx.execute("INSERT OR IGNORE INTO catalog_seed VALUES(1)",[]).map_err(err)?==1 {
        for (id,(name,price)) in TOPPINGS.iter().enumerate(){
            tx.execute("INSERT INTO catalog_toppings(id,name,price,active) VALUES(?1,?2,?3,1)",params![id as i64,name,price]).map_err(err)?;
        }
        for d in MENU {
            tx.execute("INSERT INTO catalog_items VALUES(?1,?2,?3,?4,?4,?5,1,?6)",params![d.code,d.name,group(d.category) as i64,d.price,d.price+8000,if d.category==Category::Food{8}else{7}]).map_err(err)?;
        }
    }
    tx.execute_batch("CREATE TABLE IF NOT EXISTS catalog_size_info(
        code TEXT NOT NULL REFERENCES catalog_items(code) ON DELETE CASCADE,
        slot INTEGER NOT NULL CHECK(slot BETWEEN 0 AND 2),name TEXT NOT NULL,photo TEXT,
        PRIMARY KEY(code,slot));").map_err(err)?;
    if !tx.query_row("SELECT EXISTS(SELECT 1 FROM pragma_table_info('catalog_toppings') WHERE name='photo')",[],|r|r.get::<_,bool>(0)).map_err(err)? {
        tx.execute("ALTER TABLE catalog_toppings ADD COLUMN photo TEXT",[]).map_err(err)?;
    }
    tx.execute_batch("CREATE TABLE IF NOT EXISTS catalog_groups(
        id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, kind INTEGER NOT NULL CHECK(kind BETWEEN 0 AND 3));
        CREATE TABLE IF NOT EXISTS catalog_item_info(
        code TEXT PRIMARY KEY REFERENCES catalog_items(code) ON DELETE CASCADE,
        group_id INTEGER NOT NULL REFERENCES catalog_groups(id), photo TEXT);
        CREATE INDEX IF NOT EXISTS catalog_by_group ON catalog_item_info(group_id);").map_err(err)?;
    if !tx.query_row("SELECT EXISTS(SELECT 1 FROM pragma_table_info('catalog_groups') WHERE name='is_other')",[],|r|r.get::<_,bool>(0)).map_err(err)? {
        tx.execute("ALTER TABLE catalog_groups ADD COLUMN is_other INTEGER NOT NULL DEFAULT 0 CHECK(is_other IN (0,1))",[]).map_err(err)?;
    }
    if !tx.query_row("SELECT EXISTS(SELECT 1 FROM pragma_table_info('catalog_groups') WHERE name='photo')",[],|r|r.get::<_,bool>(0)).map_err(err)? {
        tx.execute("ALTER TABLE catalog_groups ADD COLUMN photo TEXT",[]).map_err(err)?;
    }
    if !tx.query_row("SELECT EXISTS(SELECT 1 FROM pragma_table_info('catalog_item_info') WHERE name='sizes')",[],|r|r.get::<_,bool>(0)).map_err(err)? {
        tx.execute("ALTER TABLE catalog_item_info ADD COLUMN sizes INTEGER NOT NULL DEFAULT 7 CHECK(sizes BETWEEN 1 AND 7)",[]).map_err(err)?;
    }
    if !tx.query_row("SELECT EXISTS(SELECT 1 FROM catalog_groups)",[],|r|r.get::<_,bool>(0)).map_err(err)? {
        for (i,(_,title)) in GROUPS.iter().take(4).enumerate() {
            tx.execute("INSERT INTO catalog_groups(id,name,kind) VALUES(?1,?2,?1)",params![i as i64,title]).map_err(err)?;
        }
        tx.execute("INSERT INTO catalog_item_info(code,group_id) SELECT code,category FROM catalog_items",[]).map_err(err)?;
    }
    tx.commit().map_err(err)
}

fn groups(db:&Connection)->Result<Vec<Group>,String>{
    let mut stmt=db.prepare("SELECT g.id,g.name,CASE WHEN g.is_other THEN 4 ELSE g.kind END,COUNT(i.code),g.photo FROM catalog_groups g
        LEFT JOIN catalog_item_info i ON i.group_id=g.id GROUP BY g.id ORDER BY g.id").map_err(err)?;
    stmt.query_map([],|r|Ok(Group{id:r.get(0)?,name:r.get(1)?,kind:GROUPS[crate::sql_usize(r,2)?].0,count:crate::sql_usize(r,3)?,photo:r.get::<_,Option<String>>(4)?.map(Into::into)}))
        .map_err(err)?.collect::<Result<_,_>>().map_err(err)
}

impl Orders {
    pub fn catalog_groups(&self,s:&Session)->Result<Vec<Group>,String>{
        auth::check(&self.0,s,&[Role::Manager,Role::Staff])?;
        groups(&self.0)
    }

    pub fn save_group(&mut self,s:&Session,id:Option<i64>,name:&str,kind:Category,photo:Option<&str>)->Result<(),String>{
        auth::check(&self.0,s,&[Role::Manager])?;
        let name=name.trim();
        if !valid_name(name)||name.chars().count()>32 {return Err("Nhập tên danh mục từ 1 đến 32 ký tự.".into());}
        let tx=self.0.transaction().map_err(err)?;
        if groups(&tx)?.iter().any(|g|Some(g.id)!=id && crate::menu::folded(&g.name)==crate::menu::folded(name)){
            return Err("Tên danh mục đã tồn tại.".into());
        }
        let other=kind==Category::Other;
        let kind=recipe(kind);
        if let Some(id)=id {
            if tx.execute("UPDATE catalog_groups SET name=?1,kind=?2,photo=?4,is_other=?5 WHERE id=?3",params![name,kind,id,photo,other]).map_err(err)?!=1{
                return Err("Danh mục không còn tồn tại.".into());
            }
            tx.execute("UPDATE catalog_items SET category=?1 WHERE code IN (SELECT code FROM catalog_item_info WHERE group_id=?2)",params![kind,id]).map_err(err)?;
        }else{
            tx.execute("INSERT INTO catalog_groups(name,kind,photo,is_other) VALUES(?1,?2,?3,?4)",params![name,kind,photo,other]).map_err(err)?;
        }
        tx.commit().map_err(err)
    }

    pub fn delete_group(&mut self,s:&Session,id:i64)->Result<(),String>{
        auth::check(&self.0,s,&[Role::Manager])?;
        let changed=self.0.execute("DELETE FROM catalog_groups WHERE id=?1
            AND NOT EXISTS(SELECT 1 FROM catalog_item_info WHERE group_id=?1)
            AND (SELECT count(*) FROM catalog_groups)>1",[id]).map_err(err)?;
        if changed==1 {Ok(())}else{Err("Chỉ xóa được danh mục trống và phải giữ ít nhất một danh mục.".into())}
    }
}
pub fn toppings(db:&Connection)->Result<Vec<Topping>,String>{
    load_toppings(db,true)
}
fn load_toppings(db:&Connection,photos:bool)->Result<Vec<Topping>,String>{
    let mut stmt=db.prepare("SELECT id,name,price,active,CASE WHEN ?1 THEN photo END FROM catalog_toppings ORDER BY id").map_err(err)?;
    stmt.query_map([photos],|r|Ok(Topping{id:r.get(0)?,name:r.get(1)?,price:r.get(2)?,active:r.get(3)?,photo:r.get::<_,Option<String>>(4)?.map(Into::into)})).map_err(err)?.collect::<Result<_,_>>().map_err(err)
}
pub fn products(db:&Connection)->Result<Vec<Product>,String>{
    load_products(db,true)
}
pub fn load_products(db:&Connection,photos:bool)->Result<Vec<Product>,String>{
    let all=load_toppings(db,photos)?;
    let mut variants=std::collections::HashMap::<String,([String;3],[Option<SharedString>;3])>::new();
    let mut sizes=db.prepare("SELECT code,slot,name,CASE WHEN ?1 THEN photo END FROM catalog_size_info").map_err(err)?;
    let mut rows=sizes.query([photos]).map_err(err)?;
    while let Some(row)=rows.next().map_err(err)? {
        let slot=crate::sql_usize(row,1).map_err(err)?;
        let (names,images)=variants.entry(row.get(0).map_err(err)?).or_insert_with(||(size_names(),Default::default()));
        names[slot]=row.get(2).map_err(err)?;
        images[slot]=row.get::<_,Option<String>>(3).map_err(err)?.map(Into::into);
    }
    let mut stmt=db.prepare("SELECT p.code,p.name,CASE WHEN g.is_other THEN 4 ELSE g.kind END,small,medium,large,active,assigned,i.group_id,CASE WHEN ?1 THEN i.photo END,i.sizes
        FROM catalog_items p JOIN catalog_item_info i ON i.code=p.code JOIN catalog_groups g ON g.id=i.group_id ORDER BY p.rowid").map_err(err)?;
    stmt.query_map([photos],|r|{
        let code:String=r.get(0)?;
        let (size_names,size_photos)=variants.remove(&code).unwrap_or_else(||(size_names(),Default::default()));
        Ok(Product{code,size_names,size_photos,name:r.get(1)?,category:GROUPS[crate::sql_usize(r,2)?].0,
        group_id:r.get(8)?,photo:r.get::<_,Option<String>>(9)?.map(Into::into),sizes:r.get(10)?,
        prices:[r.get(3)?,r.get(4)?,r.get(5)?],active:r.get(6)?,assigned:r.get(7)?,toppings:all.clone()})})
        .map_err(err)?.collect::<Result<_,_>>().map_err(err)
}
fn valid_name(name:&str)->bool { (1..=80).contains(&name.chars().count()) && !name.chars().any(char::is_control) }
pub fn save_product(db:&Connection,edit:bool,p:&Product)->Result<(),String>{
    if !(1..=all_sizes()).contains(&p.sizes){return Err("Chọn ít nhất một size. Để ngừng bán cả món, chọn Tạm ngừng.".into());}
    let tx=db.unchecked_transaction().map_err(err)?;
    let db=&*tx;
    if !db.query_row("SELECT EXISTS(SELECT 1 FROM catalog_groups WHERE id=?1 AND kind=?2 AND is_other=?3)",
        params![p.group_id,recipe(p.category),p.category==Category::Other],|r|r.get::<_,bool>(0)).map_err(err)? {
        return Err("Danh mục đã thay đổi. Vui lòng chọn lại.".into());
    }
    if !valid_name(p.name.trim()) || p.code.is_empty() || p.code.len()>16 || !p.code.bytes().all(|c|c.is_ascii_uppercase()||c.is_ascii_digit()||c==b'-') {
        return Err("Nhập tên và mã món (A–Z, 0–9 hoặc dấu gạch).".into());
    }
    if p.prices.iter().any(|price|!(0..=10_000_000).contains(price)){return Err("Giá mỗi size phải từ 0 đến 10 triệu đồng.".into());}
    if !edit && db.query_row("SELECT EXISTS(SELECT 1 FROM catalog_items WHERE code=?1)",[&p.code],|r|r.get::<_,bool>(0)).map_err(err)? {
        return Err("Mã món đã tồn tại.".into());
    }
    let allowed=load_toppings(db,false)?.iter().fold(0_i64,|m,t|m|(1_i64<<t.id));
    if p.assigned & !allowed != 0 {return Err("Có topping không hợp lệ.".into());}
    let query=if edit {"UPDATE catalog_items SET name=?2,category=?3,small=?4,medium=?5,large=?6,active=?7,assigned=?8 WHERE code=?1"}
        else {"INSERT INTO catalog_items VALUES(?1,?2,?3,?4,?5,?6,?7,?8)"};
    if db.execute(query,params![p.code,p.name.trim(),recipe(p.category),p.prices[0],p.prices[1],p.prices[2],p.active,p.assigned]).map_err(err)?!=1 {
        return Err("Không tìm thấy món.".into());
    }
    db.execute("INSERT INTO catalog_item_info(code,group_id,photo,sizes) VALUES(?1,?2,?3,?4)
        ON CONFLICT(code) DO UPDATE SET group_id=excluded.group_id,photo=excluded.photo,sizes=excluded.sizes",
        params![p.code,p.group_id,p.photo.as_deref(),p.sizes]).map_err(err)?;
    for (i,name) in p.size_names.iter().enumerate(){
        if !valid_name(name.trim()) || name.trim().chars().count()>20 ||
            p.size_names[..i].iter().any(|n|n.trim().to_lowercase()==name.trim().to_lowercase()){
            return Err("Tên size phải khác nhau và có từ 1 đến 20 ký tự.".into());
        }
        db.execute("INSERT INTO catalog_size_info(code,slot,name,photo) VALUES(?1,?2,?3,?4)
            ON CONFLICT(code,slot) DO UPDATE SET name=excluded.name,photo=excluded.photo",
            params![p.code,i as i64,name.trim(),p.size_photos[i].as_deref()]).map_err(err)?;
    }
    tx.commit().map_err(err)
}
pub fn save_topping(db:&Connection,id:Option<u32>,name:&str,price:i64,active:bool,photo:Option<&str>)->Result<(),String>{
    let name=name.trim();
    if !valid_name(name)||!(0..=10_000_000).contains(&price){return Err("Nhập tên và giá topping từ 0 đến 10 triệu đồng.".into());}
    if load_toppings(db,false)?.iter().any(|t|Some(t.id)!=id && crate::menu::folded(&t.name)==crate::menu::folded(name)){
        return Err("Tên topping đã tồn tại.".into());
    }
    let n=if let Some(id)=id {
        db.execute("UPDATE catalog_toppings SET name=?1,price=?2,active=?3,photo=?5 WHERE id=?4",params![name,price,active,id,photo]).map_err(err)?
    }else{
        db.execute("INSERT INTO catalog_toppings(id,name,price,active,photo) SELECT COALESCE(MAX(id),-1)+1,?1,?2,?3,?4 FROM catalog_toppings HAVING COALESCE(MAX(id),-1)<61",params![name,price,active,photo]).map_err(err)?
    };
    if n!=1 {return Err("Không tìm thấy topping hoặc đã đủ 62 topping.".into());}
    Ok(())
}

#[cfg(test)]
pub fn sample(index:usize)->Product{
    let mut db=Connection::open_in_memory().unwrap();
    schema(&mut db).unwrap(); products(&db).unwrap().remove(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_group_preserves_its_type_without_drink_options() {
        let mut db=Orders::open(None).unwrap();
        let manager=db.initialize("Demo","193527").unwrap();
        db.save_group(&manager,None,"Quà tặng",Category::Other,None).unwrap();
        let group=db.catalog_groups(&manager).unwrap().pop().unwrap();
        assert_eq!(group.kind,Category::Other);
        let mut item=db.products(&manager).unwrap().remove(0);
        item.group_id=group.id;
        item.category=group.kind;
        db.save_product(&manager,true,&item).unwrap();
        let saved=db.products(&manager).unwrap().remove(0);
        assert_eq!(saved.category,Category::Other);
        assert_eq!(crate::customize::Options::default().description(&saved),"Size M");
        db.save_group(&manager,Some(group.id),"Quà",Category::Food,None).unwrap();
        assert_eq!(db.products(&manager).unwrap()[0].category,Category::Food);
    }

    #[test]
    fn size_availability_blocks_old_carts_and_keeps_prices() {
        use crate::{customize::{CartLine,Options},orders::Payment,discount::Discount};
        let mut db=Orders::open(None).unwrap();
        let manager=db.initialize("Demo","193527").unwrap();
        let mut item=db.products(&manager).unwrap().remove(0);
        assert_eq!(item.default_size(),1);
        let old=CartLine{item:item.clone(),options:Options::default(),count:1};
        item.sizes=0;
        assert!(db.save_product(&manager,true,&item).is_err());
        item.sizes=5;
        assert_eq!(item.default_size(),0);
        item.sizes=4;
        item.size_names[2]="Ly lớn".into();
        item.size_photos[2]=Some("art:cup-l".into());
        item.photo=Some("menu:CF02".into());
        db.save_product(&manager,true,&item).unwrap();
        let saved=db.products(&manager).unwrap().remove(0);
        assert_eq!(saved,item);
        assert_eq!(saved.default_size(),2);
        assert!(db.checkout_discounted(&manager,&[old],Payment::Transfer,None,None,Discount::None).unwrap_err().contains("size M"));
        let line=CartLine{item:saved,options:Options{size:2,..Options::default()},count:1};
        db.checkout_discounted(&manager,&[line],Payment::Transfer,None,None,Discount::None).unwrap();
        assert_eq!(db.receipts(&manager).unwrap()[0].total,item.prices[2]);
        assert!(db.receipts(&manager).unwrap()[0].detail_lines[0].summary().contains("Size Ly lớn"));
    }

    #[test]
    fn groups_and_photos_survive_reopen_and_do_not_enter_held_json() {
        let dir=tempfile::tempdir().unwrap();
        let path=dir.path().join("groups.sqlite");
        let mut db=Orders::open(Some(&path)).unwrap();
        let manager=db.initialize("Demo","193527").unwrap();
        let account=db.create_account(&manager,"Lan",Role::Staff,"283624").unwrap();
        let staff=db.login(account.id,account.role,"283624").unwrap();
        assert!(db.save_group(&staff,None,"Trà đào",Category::Tea,None).is_err());
        db.save_group(&manager,None,"Trà đào",Category::Tea,None).unwrap();
        assert!(db.save_group(&manager,None,"trà đào",Category::Tea,None).is_err());
        let id=db.catalog_groups(&manager).unwrap().last().unwrap().id;
        let mut item=db.products(&manager).unwrap().remove(0);
        let old=item.group_id;
        item.group_id=id;
        item.sizes=5;
        item.size_names[0]="Nhỏ".into();
        item.size_photos[0]=Some("art:cup-s".into());
        item.category=Category::Tea;
        item.photo=Some("data:image/png;base64,iVBORw0KGgo=".into());
        db.save_product(&manager,true,&item).unwrap();
        assert!(db.delete_group(&manager,id).is_err());
        db.save_group(&manager,Some(id),"Trà nhà làm",Category::Tea,Some("menu:CF02")).unwrap();
        drop(db);
        let mut db=Orders::open(Some(&path)).unwrap();
        let mut saved=db.products(&staff).unwrap().remove(0);
        assert_eq!(item,saved);
        assert!(!serde_json::to_string(&saved).unwrap().contains("data:image"));
        let g=db.catalog_groups(&manager).unwrap().pop().unwrap();
        assert_eq!(g.photo.as_deref(),Some("menu:CF02"));
        assert_eq!((g.name.as_str(),g.count),("Trà nhà làm",1));
        saved.group_id=old;
        saved.category=Category::Coffee;
        saved.photo=None;
        db.save_product(&manager,true,&saved).unwrap();
        assert!(db.products(&staff).unwrap()[0].photo.is_none());
        assert!(db.delete_group(&staff,id).is_err());
        db.delete_group(&manager,id).unwrap();
        assert_eq!(db.catalog_groups(&manager).unwrap().len(),4);
    }
}
