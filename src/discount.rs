use rusqlite::Connection;

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
pub(crate) enum Discount { #[default] None, Amount(i64), Percent(i64) }

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct Price { pub gross:i64,pub saved:i64,pub due:i64 }
impl Discount{
    pub fn price(self,gross:i64)->Result<Price,String>{
        if !(0..=1_000_000_000).contains(&gross){return Err("Tổng tiền vượt giới hạn.".into());}
        let saved=match self {
            Self::None=>0,
            Self::Amount(n) if (1..=gross).contains(&n)=>n,
            Self::Amount(_)=>return Err("Tiền giảm phải lớn hơn 0 và không vượt tiền hàng.".into()),
            Self::Percent(n) if (1..=100).contains(&n)=>gross*n/100,
            Self::Percent(_)=>return Err("Nhập phần trăm nguyên từ 1 đến 100.".into()),
        };
        Ok(Price{gross,saved,due:gross-saved})
    }
    pub fn label(self)->String{
        match self{Self::None=>"Giảm giá".into(),Self::Amount(n)=>format!("Giảm giá · {}",crate::orders::dong(n)),Self::Percent(n)=>format!("Giảm giá · {n}%")}
    }
    pub fn entry(self)->(bool,String){
        match self{Self::None=>(true,String::new()),Self::Amount(n)=>(false,n.to_string()),Self::Percent(n)=>(true,n.to_string())}
    }
    pub fn from_entry(percent:bool,value:&str)->Result<Self,String>{
        let n=crate::operations::amount(value)?;
        Ok(if percent{Self::Percent(n)}else{Self::Amount(n)})
    }
    pub fn fields(self)->Option<(&'static str,i64)>{
        match self{Self::None=>None,Self::Amount(n)=>Some(("amount",n)),Self::Percent(n)=>Some(("percent",n))}
    }
}

pub(crate) fn schema(db:&Connection)->Result<(),String>{
    db.execute_batch("CREATE TABLE IF NOT EXISTS pos_sale_discounts(
        order_id INTEGER PRIMARY KEY REFERENCES pos_sales(order_id) ON DELETE CASCADE,
        kind TEXT NOT NULL CHECK(kind IN ('amount','percent')),
        value INTEGER NOT NULL CHECK(value>0),
        gross INTEGER NOT NULL CHECK(gross>=0),
        saved INTEGER NOT NULL CHECK(saved>=0 AND saved<=gross),
        CHECK((kind='percent' AND value<=100 AND saved=gross*value/100) OR (kind='amount' AND saved=value))
    );").map_err(|e|e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{auth::Role,customize::{CartLine,Options},orders::{Orders,Payment},printing::Slip};
    #[test]
    fn discount_math_is_integer_and_never_negative(){
        assert_eq!(Discount::Percent(10).price(100_009).unwrap().due,90_009);
        assert_eq!(Discount::Percent(100).price(1).unwrap().due,0);
        assert!(Discount::Percent(101).price(100).is_err());
        assert!(Discount::Amount(110).price(100).is_err());
        assert!(Discount::Amount(-1).price(100).is_err());
    }
    #[test]
    fn fixed_transfer_and_fully_discounted_cash_keep_drawer_unchanged() {
        let mut db = Orders::open(None).unwrap();
        let manager = db.initialize("Manager", "193527").unwrap();
        let item = db.products(&manager).unwrap().into_iter()
            .find(|p| p.code == "CF03").unwrap();
        let cart = [CartLine { item, count: 2, options: Options::default() }];

        let transfer = db.checkout_discounted(
            &manager, &cart, Payment::Transfer, None, None, Discount::Amount(5_000),
        ).unwrap();
        let receipt = db.paid_receipt(&manager, transfer).unwrap();
        assert_eq!(receipt.total, 65_000);
        assert_eq!(receipt.discount, Some((70_000, 5_000)));
        assert_eq!(receipt.cash, None);

        let free = db.checkout_discounted(
            &manager, &cart, Payment::Cash, Some(0), None, Discount::Percent(100),
        ).unwrap();
        let receipt = db.paid_receipt(&manager, free).unwrap();
        assert_eq!(receipt.total, 0);
        assert_eq!(receipt.discount, Some((70_000, 70_000)));
        assert_eq!(receipt.cash, Some((0, 0)));
        assert_eq!(db.active_cash(&manager).unwrap(), Some((0, 0)));
    }

    #[test]
    fn receipts_refunds_and_shift_use_actual_amount(){
        let dir=tempfile::tempdir().unwrap();
        let path=dir.path().join("discount.sqlite");
        let mut db=Orders::open(Some(&path)).unwrap();
        let m=db.initialize("Manager","193527").unwrap();
        let a=db.create_account(&m,"Staff",Role::Staff,"283624").unwrap();
        let s=db.login(a.id,a.role,"283624").unwrap();
        let item=db.products(&s).unwrap().into_iter().find(|p|p.code=="CF03").unwrap();
        let cart=[CartLine{item,count:1,options:Options::default()}];
        let off=Discount::Percent(10);
        let held_id=db.hold_discounted(&s,None,"Discount draft",&cart,off).unwrap();
        let (key,_,saved,d)=db.open_held(&s,held_id).unwrap();
        assert_eq!(d,off);
        assert_eq!(db.held_list(&s).unwrap()[0].total,31_500);
        assert!(db.checkout_discounted(&s,&saved,Payment::Cash,Some(31_000),Some(key),off).is_err());
        assert!(db.open_held(&s,held_id).is_ok());
        let id=db.checkout_discounted(&s,&saved,Payment::Cash,Some(35_000),Some(key),off).unwrap();
        assert!(db.open_held(&s,held_id).is_err());
        assert_eq!(db.active_cash(&s).unwrap(),Some((31_500,0)));
        assert_eq!(db.count_and_close(&s,"0","31500").unwrap(),0);
        db.refund(&m,id,"returned").unwrap();
        assert_eq!(db.active_cash(&m).unwrap(),Some((0,31_500)));
        drop(db);
        let db=Orders::open(Some(&path)).unwrap();
        let r=db.paid_receipt(&m,id).unwrap();
        assert_eq!(r.total,31_500);
        assert_eq!(r.cash,Some((35_000,3_500)));
        assert_eq!(r.discount,Some((35_000,3_500)));
        assert!(r.refund.is_some());
        let lines=Slip::receipt(&r).lines();
        assert!(lines.iter().any(|l|l=="Tiền hàng: 35.000 ₫"));
        assert!(lines.iter().any(|l|l=="Giảm giá: 3.500 ₫"));
        assert!(lines.iter().any(|l|l=="TỔNG: 31.500 ₫"));
    }
}
