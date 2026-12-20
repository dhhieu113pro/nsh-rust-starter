use crate::discount::Discount;
use crate::{auth::{self,Role,Session}, customize::CartLine, orders::Orders};
use rusqlite::{Connection,OptionalExtension,params};

fn sql(err:rusqlite::Error)->String{err.to_string()}
const CHANGED:&str="Đơn giữ đã thay đổi. Mở danh sách đơn giữ để kiểm tra lại.";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct HeldKey{pub id:i64, rev:i64}
pub(crate) struct HeldRow{
    pub id:i64,pub name:String,pub time:String,pub count:u32,pub total:i64,
}

pub(crate) fn schema(db:&Connection)->Result<(),String>{
    db.execute_batch("CREATE TABLE IF NOT EXISTS pos_held (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        account_id INTEGER NOT NULL REFERENCES local_accounts(id),
        revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
        label TEXT NOT NULL CHECK(length(label)<=60), cart_json TEXT NOT NULL,
        item_count INTEGER NOT NULL CHECK(item_count>0),
        total INTEGER NOT NULL CHECK(total>=0),
        updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
    ); CREATE INDEX IF NOT EXISTS pos_held_account ON pos_held(account_id, id);").map_err(sql)
}
fn totals(cart:&[CartLine])->Result<(u32,i64),String>{
    if cart.is_empty(){return Err("Giỏ hàng đang trống.".into());}
    if cart.len()>100||cart.iter().any(|l|
        !(1..=99).contains(&l.count)||
        l.item.prices.iter().any(|p|!(0..=1_000_000_000).contains(p))||
        l.item.toppings.iter().any(|t|t.id>=62||!(0..=1_000_000_000).contains(&t.price))||
        !l.options.valid(&l.item))
    {return Err("Giỏ hàng không hợp lệ.".into());}
    Ok(cart.iter().fold((0,0),|(count,total),l|(count+u32::from(l.count),total+i64::from(l.count)*l.options.price(&l.item))))
}
// Must run inside the sale/void write transaction. A stale window may not
// consume a newer revision or sell an already closed draft a second time.
pub(crate) fn consume(db:&Connection,s:&Session,key:HeldKey)->Result<(),String>{
    if db.execute("DELETE FROM pos_held WHERE id=?1 AND revision=?2 AND account_id=?3",
        params![key.id,key.rev,s.id()]).map_err(sql)?!=1 {return Err(CHANGED.into());}
    Ok(())
}

#[derive(serde::Serialize,serde::Deserialize)]
#[serde(untagged)]
enum SavedCart { WithDiscount { cart:Vec<CartLine>, discount:Discount }, Legacy(Vec<CartLine>) }

impl Orders{
    pub(crate) fn next_hold_name(&self,s:&Session)->Result<String,String>{
        auth::check(&self.0,s,&[Role::Manager,Role::Staff])?;
        self.0.query_row("SELECT COALESCE((SELECT seq FROM sqlite_sequence WHERE name='pos_held'),0)+1",
            [],|r|Ok(format!("Giữ Đơn #{}",r.get::<_,i64>(0)?))).map_err(sql)
    }
    #[cfg(test)]
    pub(crate) fn hold(&self,s:&Session,key:Option<HeldKey>,label:&str,cart:&[CartLine])->Result<i64,String>{
        self.hold_discounted(s,key,label,cart,Discount::None)
    }
    pub(crate) fn hold_discounted(&self,s:&Session,key:Option<HeldKey>,label:&str,cart:&[CartLine],discount:Discount)->Result<i64,String>{
        auth::check(&self.0,s,&[Role::Manager,Role::Staff])?;
        let label=label.trim();
        if label.chars().count()>60||label.chars().any(char::is_control){return Err("Tên đơn giữ tối đa 60 ký tự.".into());}
        let (count,gross)=totals(cart)?;
        let total=discount.price(gross)?.due;
        let json=serde_json::to_string(&SavedCart::WithDiscount{cart:cart.to_vec(),discount}).map_err(|_|"Không lưu được giỏ.")?;
        if let Some(key)=key {
            let n=self.0.execute("UPDATE pos_held SET label=?1,cart_json=?2,item_count=?3,total=?4,
                revision=revision+1,updated_at=CURRENT_TIMESTAMP WHERE id=?5 AND account_id=?6 AND revision=?7",
                params![label,json,count,total,key.id,s.id(),key.rev]).map_err(sql)?;
            if n!=1{return Err(CHANGED.into());}
            Ok(key.id)
        }else{
            self.0.execute("INSERT INTO pos_held(account_id,label,cart_json,item_count,total) VALUES(?1,?2,?3,?4,?5)",
                params![s.id(),label,json,count,total]).map_err(sql)?;
            Ok(self.0.last_insert_rowid())
        }
    }
    pub(crate) fn held_list(&self,s:&Session)->Result<Vec<HeldRow>,String>{
        auth::check(&self.0,s,&[Role::Manager,Role::Staff])?;
        let mut query=self.0.prepare("SELECT id,COALESCE(NULLIF(label,''),'Giữ Đơn #'||id),strftime('%d/%m %H:%M',updated_at,'+7 hours'),item_count,total
            FROM pos_held WHERE account_id=?1 ORDER BY updated_at DESC,id DESC").map_err(sql)?;
        query.query_map([s.id()],|r|Ok(HeldRow{id:r.get(0)?,name:r.get(1)?,time:r.get(2)?,count:r.get(3)?,total:r.get(4)?}))
            .map_err(sql)?.collect::<Result<_,_>>().map_err(sql)
    }
    pub(crate) fn open_held(&self,s:&Session,id:i64)->Result<(HeldKey,String,Vec<CartLine>,Discount),String>{
        auth::check(&self.0,s,&[Role::Manager,Role::Staff])?;
        let (rev,label,json)=self.0.query_row("SELECT revision,label,cart_json FROM pos_held WHERE id=?1 AND account_id=?2",params![id,s.id()],
            |r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?))).optional().map_err(sql)?.ok_or(CHANGED)?;
        let data:SavedCart=serde_json::from_str(&json).map_err(|_|"Không đọc được giỏ đã lưu.")?;
        let (cart,discount)=match data{SavedCart::Legacy(cart)=>(cart,Discount::None),SavedCart::WithDiscount{cart,discount}=>(cart,discount)};
        let (_,gross)=totals(&cart)?;
        discount.price(gross)?;
        Ok((HeldKey{id,rev},if label.is_empty(){format!("Giữ Đơn #{id}")}else{label},cart,discount))
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::{customize::Options,orders::Payment};
    #[test]
    fn held_cart_survives_reopen_and_cannot_be_consumed_twice(){
        let tmp=tempfile::tempdir().unwrap();let path=tmp.path().join("held.sqlite");
        let mut db=Orders::open(Some(&path)).unwrap();
        let manager=db.initialize("Manager","193527").unwrap();
        let acct=db.create_account(&manager,"Lan",Role::Staff,"283624").unwrap();
        let staff=db.login(acct.id,acct.role,"283624").unwrap();
        let item=db.products(&staff).unwrap().into_iter().find(|p|p.code=="CF02").unwrap();
        let cart=vec![CartLine{item,count:2,options:Options{size:2,sugar:30,ice:100,toppings:1,note:"Ít bọt".into()}}];
        let id=db.hold(&staff,None,"Khách Lan",&cart).unwrap();
        // Older installs persisted a bare JSON array; reopen it without a discount.
        db.0.execute("UPDATE pos_held SET cart_json=?1 WHERE id=?2",
            params![serde_json::to_string(&cart).unwrap(),id]).unwrap();
        assert!(db.held_list(&manager).unwrap().is_empty());
        assert!(db.open_held(&manager,id).is_err());
        assert!(db.receipts(&staff).unwrap().is_empty());
        assert_eq!(db.active_cash(&staff).unwrap(),None);
        drop(db);
        let mut db=Orders::open(Some(&path)).unwrap();
        let (old,label,saved,_)=db.open_held(&staff,id).unwrap();
        assert_eq!(label,"Khách Lan");assert_eq!(saved,cart);
        db.hold(&staff,Some(old),"Đã cập nhật",&saved).unwrap();
        assert!(db.checkout_tendered(&staff,&saved,Payment::Cash,None,Some(old)).is_err());
        let (key,_,saved,_)=db.open_held(&staff,id).unwrap();
        assert!(db.checkout_tendered(&staff,&saved,Payment::Cash,Some(1),Some(key)).is_err());
        let mut changed=saved[0].item.clone(); changed.prices[2]+=1_000;
        db.save_product(&manager,true,&changed).unwrap();
        let err=db.checkout_tendered(&staff,&saved,Payment::Cash,None,Some(key)).unwrap_err();
        assert!(err.contains(&saved[0].item.name));
        assert_eq!(db.open_held(&staff,id).unwrap().2,cart);
        db.save_product(&manager,true,&saved[0].item).unwrap();
        db.checkout_tendered(&staff,&saved,Payment::Cash,None,Some(key)).unwrap();
        assert!(db.checkout_tendered(&staff,&saved,Payment::Cash,None,Some(key)).is_err());
        assert_eq!(db.receipts(&staff).unwrap().len(),1);
        assert_eq!(db.next_hold_name(&staff).unwrap(),"Giữ Đơn #2");
        let second=db.hold(&staff,None,"Đơn hủy",&cart).unwrap();
        let (key,_,_,_) = db.open_held(&staff,second).unwrap();
        assert!(db.void_cart(&staff,&cart,"",Some(key)).is_err());
        db.void_cart(&staff,&cart,"Khách đổi ý",Some(key)).unwrap();
        assert!(db.held_list(&staff).unwrap().is_empty());
        assert_eq!(db.receipts(&staff).unwrap().len(),1);
    }
}
