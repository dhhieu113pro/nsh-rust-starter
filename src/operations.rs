use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use crate::{auth::{self,Role,Session}, customize::CartLine, orders::Orders};

pub fn schema(db:&Connection)->Result<(),String>{
    db.execute_batch("
        CREATE TABLE IF NOT EXISTS pos_voids (
          id INTEGER PRIMARY KEY, shift_id INTEGER NOT NULL REFERENCES shifts(id),
          actor_id INTEGER NOT NULL REFERENCES local_accounts(id),
          items TEXT NOT NULL, total INTEGER NOT NULL CHECK(total>=0), reason TEXT NOT NULL,
          recorded_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        CREATE TABLE IF NOT EXISTS pos_refunds (
          order_id INTEGER PRIMARY KEY REFERENCES pos_sales(order_id),
          shift_id INTEGER NOT NULL REFERENCES shifts(id),
          actor_id INTEGER NOT NULL REFERENCES local_accounts(id),
          actor_name TEXT NOT NULL, amount INTEGER NOT NULL CHECK(amount>=0), reason TEXT NOT NULL,
          recorded_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        CREATE INDEX IF NOT EXISTS refund_shift ON pos_refunds(shift_id);
        CREATE TABLE IF NOT EXISTS pos_cash_received (
          order_id INTEGER PRIMARY KEY REFERENCES pos_sales(order_id),
          tendered INTEGER NOT NULL, change_due INTEGER NOT NULL CHECK(change_due>=0)
        );
        CREATE TABLE IF NOT EXISTS pos_card_payments (
          order_id INTEGER PRIMARY KEY REFERENCES pos_sales(order_id) ON DELETE CASCADE,
          amount INTEGER NOT NULL CHECK(amount>0)
        );
        CREATE VIEW IF NOT EXISTS pos_payments AS
          SELECT s.order_id,s.placed_at,
            CASE WHEN c.amount IS NULL THEN s.payment
                 WHEN c.amount=o.unit_price THEN 'card' ELSE 'mixed' END AS payment,
            CASE WHEN c.amount IS NOT NULL THEN o.unit_price-c.amount
                 WHEN s.payment='cash' THEN o.unit_price ELSE 0 END AS cash_amount,
            COALESCE(c.amount,0) AS card_amount
          FROM pos_sales s JOIN orders o ON o.id=s.order_id
          LEFT JOIN pos_card_payments c ON c.order_id=s.order_id;
        CREATE TABLE IF NOT EXISTS pos_shift_counts (
          shift_id INTEGER PRIMARY KEY REFERENCES shifts(id),
          opening INTEGER NOT NULL CHECK(opening>=0), cash_sales INTEGER NOT NULL,
          cash_refunds INTEGER NOT NULL, counted INTEGER NOT NULL CHECK(counted>=0)
        );
    ").map_err(sql)
}
fn sql(e:rusqlite::Error)->String{e.to_string()}
pub fn amount(raw:&str)->Result<i64,String>{
    let s=raw.trim();
    if s.is_empty()||!s.bytes().all(|b|b.is_ascii_digit()){return Err("Nhập số tiền nguyên bằng chữ số.".into());}
    s.parse::<i64>().ok().filter(|v|*v<=100_000_000_000).ok_or("Số tiền vượt giới hạn.".into())
}
fn reason(raw:&str)->Result<&str,String>{
    let s=raw.trim();
    if !(1..=200).contains(&s.chars().count()) || s.chars().any(char::is_control) {
        return Err("Nhập lý do từ 1 đến 200 ký tự.".into());
    }
    Ok(s)
}
#[derive(Clone,Debug)]
pub struct Movement{pub id:i64,pub items:String,pub total:i64,pub reason:String,pub actor:String,pub time:String}
#[derive(Clone,Debug)]
pub struct Count{pub id:i64,pub name:String,pub time:String,pub opening:i64,pub sales:i64,pub refunds:i64,pub counted:i64}
impl Count{
    pub fn expected(&self)->i64{self.opening+self.sales-self.refunds}
    pub fn difference(&self)->i64{self.counted-self.expected()}
}
fn cash(db:&Connection,shift:i64)->Result<(i64,i64),String>{
    db.query_row("SELECT
        (SELECT COALESCE(SUM(p.cash_amount),0) FROM sale_attribution a JOIN pos_payments p USING(order_id) WHERE a.shift_id=?1),
        (SELECT COALESCE(SUM(p.cash_amount),0) FROM pos_refunds r JOIN pos_payments p USING(order_id) WHERE r.shift_id=?1)",[shift],|r|Ok((r.get(0)?,r.get(1)?))).map_err(sql)
}

impl Orders{
    pub fn void_cart(&mut self,s:&Session,cart:&[CartLine],why:&str,held:Option<crate::held::HeldKey>)->Result<i64,String>{
        let why=reason(why)?;
        if cart.is_empty() || cart.len()>100 || cart.iter().any(|l|l.count==0 || l.count>99 || !l.options.valid(&l.item)){
            return Err("Giỏ hàng không hợp lệ.".into());
        }
        let items=cart.iter().map(CartLine::details).collect::<Vec<_>>().join("\n");
        let total=cart.iter().map(|l|l.options.price(&l.item)*i64::from(l.count)).sum::<i64>();
        let tx=self.0.transaction_with_behavior(TransactionBehavior::Immediate).map_err(sql)?;
        if let Some(key)=held {crate::held::consume(&tx,s,key)?;}
        let shift=auth::start_shift(&tx,s)?;
        tx.execute("INSERT INTO pos_voids(shift_id,actor_id,items,total,reason) VALUES(?1,?2,?3,?4,?5)",params![shift,s.id(),items,total,why]).map_err(sql)?;
        let id=tx.last_insert_rowid();
        tx.commit().map_err(sql)?;
        Ok(id)
    }
    pub fn refund(&mut self,s:&Session,id:i64,why:&str)->Result<(),String>{
        auth::check(&self.0,s,&[Role::Manager])?;
        let why=reason(why)?;
        let tx=self.0.transaction_with_behavior(TransactionBehavior::Immediate).map_err(sql)?;
        let total=tx.query_row("SELECT o.unit_price FROM pos_sales p JOIN orders o ON o.id=p.order_id WHERE p.order_id=?1",[id],|r|r.get::<_,i64>(0)).optional().map_err(sql)?.ok_or("Không tìm thấy đơn đã thanh toán.")?;
        let shift=auth::start_shift(&tx,s)?;
        let n=tx.execute("INSERT INTO pos_refunds(order_id,shift_id,actor_id,actor_name,amount,reason)
            VALUES(?1,?2,?3,?4,?5,?6) ON CONFLICT(order_id) DO NOTHING",params![id,shift,s.id(),s.name(),total,why]).map_err(sql)?;
        if n==0{return Err("Đơn này đã được hoàn tiền.".into());}
        tx.commit().map_err(sql)
    }
    pub fn voids(&self,s:&Session)->Result<Vec<Movement>,String>{
        self.voids_where(s,None)
    }
    pub fn voids_on(&self,s:&Session,day:&str)->Result<Vec<Movement>,String>{
        self.voids_where(s,Some(day))
    }
    fn voids_where(&self,s:&Session,day:Option<&str>)->Result<Vec<Movement>,String>{
        auth::check(&self.0,s,&Role::ALL)?;
        let mut q=self.0.prepare("SELECT v.id,v.items,v.total,v.reason,u.name,strftime('%d/%m/%Y %H:%M',v.recorded_at,'+7 hours') FROM pos_voids v
            JOIN shifts sh ON sh.id=v.shift_id JOIN local_accounts u ON u.id=v.actor_id
            WHERE (?1!='staff' OR (v.actor_id=?2 AND sh.ended_at IS NULL)) AND (?3 IS NULL OR date(v.recorded_at,'+7 hours')=?3)
            ORDER BY v.id DESC LIMIT CASE WHEN ?3 IS NULL THEN 30 ELSE -1 END").map_err(sql)?;
        q.query_map(params![s.role().key(),s.id(),day],|r|Ok(Movement{id:r.get(0)?,items:r.get(1)?,total:r.get(2)?,reason:r.get(3)?,actor:r.get(4)?,time:r.get(5)?}))
          .map_err(sql)?.collect::<Result<_,_>>().map_err(sql)
    }
    pub fn active_cash(&self,s:&Session)->Result<Option<(i64,i64)>,String>{
        auth::check(&self.0,s,&[Role::Manager,Role::Staff])?;
        let id=self.0.query_row("SELECT id FROM shifts WHERE account_id=?1 AND ended_at IS NULL",[s.id()],|r|r.get(0)).optional().map_err(sql)?;
        id.map(|i|cash(&self.0,i)).transpose()
    }
    pub fn count_and_close(&mut self,s:&Session,opening:&str,counted:&str)->Result<i64,String>{
        let (opening,counted)=(amount(opening)?,amount(counted)?);
        let tx=self.0.transaction_with_behavior(TransactionBehavior::Immediate).map_err(sql)?;
        auth::check(&tx,s,&[Role::Manager,Role::Staff])?;
        let id=tx.query_row("SELECT id FROM shifts WHERE account_id=?1 AND ended_at IS NULL",[s.id()],|r|r.get::<_,i64>(0)).optional().map_err(sql)?.ok_or("Không có ca đang mở.")?;
        let (sales,refunds)=cash(&tx,id)?;
        tx.execute("INSERT INTO pos_shift_counts(shift_id,opening,cash_sales,cash_refunds,counted) VALUES(?1,?2,?3,?4,?5)",params![id,opening,sales,refunds,counted]).map_err(sql)?;
        tx.execute("UPDATE shifts SET ended_at=CURRENT_TIMESTAMP WHERE id=?1",[id]).map_err(sql)?;
        tx.commit().map_err(sql)?;
        Ok(counted-(opening+sales-refunds))
    }
    pub fn counts(&self,s:&Session)->Result<Vec<Count>,String>{
        auth::check(&self.0,s,&Role::ALL)?;
        let mut q=self.0.prepare("SELECT c.shift_id,u.name,strftime('%d/%m/%Y %H:%M',sh.ended_at,'+7 hours'),c.opening,c.cash_sales,c.cash_refunds,c.counted
            FROM pos_shift_counts c JOIN shifts sh ON sh.id=c.shift_id JOIN local_accounts u ON u.id=sh.account_id
            WHERE (?1!='staff' OR sh.account_id=?2) ORDER BY c.shift_id DESC LIMIT 30").map_err(sql)?;
        q.query_map(params![s.role().key(),s.id()],|r|Ok(Count{id:r.get(0)?,name:r.get(1)?,time:r.get(2)?,opening:r.get(3)?,sales:r.get(4)?,refunds:r.get(5)?,counted:r.get(6)?}))
          .map_err(sql)?.collect::<Result<_,_>>().map_err(sql)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{customize::Options,orders::{Payment,Status,dong}};
    #[test]
    fn mixed_payment_discount_reprint_and_refund_balance() {
        let dir=tempfile::tempdir().unwrap();
        let path=dir.path().join("mixed.sqlite");
        let mut db=Orders::open(Some(&path)).unwrap();
        let m=db.initialize("Demo","193527").unwrap();
        let item=db.products(&m).unwrap().into_iter().find(|p|p.code=="CF02").unwrap();
        let cart=[CartLine{item,count:1,options:Options::default()}];
        let off=crate::discount::Discount::Percent(20);
        for bad in [None,Some(-1),Some(0),Some(31_200),Some(40_000)] {
            assert!(db.checkout_discounted(&m,&cart,Payment::Mixed,bad,None,off).is_err());
        }
        assert!(db.receipts(&m).unwrap().is_empty());
        let id=db.checkout_discounted(&m,&cart,Payment::Mixed,Some(12_000),None,off).unwrap();
        let card=db.checkout_custom_as(&m,&cart,Payment::Card).unwrap();
        assert_eq!(db.active_cash(&m).unwrap(),Some((12_000,0)));
        drop(db);
        let mut db=Orders::open(Some(&path)).unwrap();
        let receipt=db.paid_receipt(&m,id).unwrap();
        assert_eq!(receipt.payment,Payment::Mixed);
        assert_eq!((receipt.total,receipt.card,receipt.cash),(31_200,19_200,Some((12_000,0))));
        let paper=crate::printing::Slip::receipt(&receipt).lines().join("\n");
        assert!(paper.contains("Tiền mặt: 12.000 ₫") && paper.contains("Thẻ: 19.200 ₫"));
        let card_only=db.paid_receipt(&m,card).unwrap();
        assert_eq!((card_only.payment,card_only.card,card_only.cash),(Payment::Card,39_000,None));
        assert_eq!(db.dashboard(&m).unwrap().orders.iter().find(|o|o.id==id).unwrap().payment,Payment::Mixed);
        db.refund(&m,card,"Hoàn thẻ").unwrap();
        assert_eq!(db.active_cash(&m).unwrap(),Some((12_000,0)));
        db.refund(&m,id,"Hoàn cả hai phần").unwrap();
        assert_eq!(db.active_cash(&m).unwrap(),Some((12_000,12_000)));
        assert_eq!(db.count_and_close(&m,"0","0").unwrap(),0);
    }
    #[test]
    fn audit_and_cash_balance_persist_without_mutating_original() {
        let dir=tempfile::tempdir().unwrap();
        let path=dir.path().join("audit.sqlite");
        let mut db=Orders::open(Some(&path)).unwrap();
        let m=db.initialize("Manager","193527").unwrap();
        let a=db.create_account(&m,"Sales",Role::Staff,"283624").unwrap();
        let b=db.create_account(&m,"Accounts",Role::Accountant,"538271").unwrap();
        let s=db.login(a.id,a.role,"283624").unwrap();
        let k=db.login(b.id,b.role,"538271").unwrap();
        let item=db.products(&s).unwrap().into_iter().find(|p|p.code=="CF03").unwrap();
        let basket=[CartLine{item,count:1,options:Options::default()}];
        assert!(db.void_cart(&s,&basket,"",None).is_err());
        assert!(db.void_cart(&k,&basket,"test",None).is_err());
        db.void_cart(&s,&basket,"Khách đổi ý",None).unwrap();
        assert!(db.receipts(&s).unwrap().is_empty());
        assert!(db.checkout_tendered(&s,&basket,Payment::Cash,Some(30_000),None).is_err());
        let id=db.checkout_tendered(&s,&basket,Payment::Cash,Some(50_000),None).unwrap();
        let transfer=db.checkout_tendered(&s,&basket,Payment::Transfer,None,None).unwrap();
        let original=db.paid_receipt(&s,id).unwrap();
        assert_eq!(original.cash,Some((50_000,15_000)));
        assert!(db.set_status(id,Status::Cancelled).is_err());
        assert!(db.refund(&s,id,"denied").is_err()&&db.refund(&k,id,"denied").is_err());
        assert!(db.count_and_close(&s,"100000","").is_err());
        assert_eq!(db.active_cash(&s).unwrap(),Some((35_000,0)));
        assert_eq!(db.count_and_close(&s,"100000","134900").unwrap(),-100);
        assert!(db.count_and_close(&s,"100000","134900").is_err());
        assert!(db.count_and_close(&k,"0","0").is_err());
        assert!(db.receipts(&s).unwrap().is_empty());
        db.refund(&m,id,"returned").unwrap();
        db.refund(&m,transfer,"transferred back").unwrap();
        assert!(db.refund(&m,id,"duplicate").is_err());
        assert_eq!(db.active_cash(&m).unwrap(),Some((0,35_000)));
        assert_eq!(db.count_and_close(&m,"100000","65000").unwrap(),0);
        drop(db);
        let db=Orders::open(Some(&path)).unwrap();
        let bill=db.paid_receipt(&m,id).unwrap();
        assert_eq!(bill.total,original.total);
        assert_eq!(bill.detail_lines,original.detail_lines);
        assert_eq!(bill.cash,original.cash);
        assert_eq!(bill.refund.as_ref().unwrap().reason,"returned");
        assert!(crate::printing::Slip::receipt(&bill).lines().iter().any(|l|l=="ĐÃ HOÀN TIỀN"));
        assert_eq!(db.voids(&k).unwrap()[0].reason,"Khách đổi ý");
        let counts=db.counts(&k).unwrap();
        assert_eq!(counts[0].expected(),65_000);
        assert_eq!(counts[1].difference(),-100);
        assert_eq!(dong(-100),"-100 ₫");
    }
}
