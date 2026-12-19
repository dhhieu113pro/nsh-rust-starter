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
pub struct Order { pub id: i64, pub customer: String, pub item: String, pub quantity: i64, pub unit_price: i64, pub status: Status }

#[derive(Default, Clone, PartialEq, Eq)]
pub struct Draft { pub customer: String, pub item: String, pub quantity: String, pub unit_price: String }

impl From<&Order> for Draft {
    fn from(o: &Order) -> Self {
        Self { customer: o.customer.clone(), item: o.item.clone(), quantity: o.quantity.to_string(), unit_price: o.unit_price.to_string() }
    }
}

pub struct Orders(Connection);

impl Orders {
    pub fn open(path: Option<&Path>) -> Result<Self, String> {
        let conn = match path { Some(p) => Connection::open(p), None => Connection::open_in_memory() }.map_err(|e| e.to_string())?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS orders (
              id INTEGER PRIMARY KEY AUTOINCREMENT,
              customer TEXT NOT NULL CHECK(length(customer) BETWEEN 1 AND 120),
              item TEXT NOT NULL CHECK(length(item) BETWEEN 1 AND 200),
              quantity INTEGER NOT NULL CHECK(quantity BETWEEN 1 AND 9999),
              unit_price INTEGER NOT NULL CHECK(unit_price BETWEEN 0 AND 1000000000),
              status INTEGER NOT NULL DEFAULT 0 CHECK(status BETWEEN 0 AND 3)
            );",
        ).map_err(|e| e.to_string())?;
        Ok(Self(conn))
    }

    pub fn list(&self) -> Result<Vec<Order>, String> {
        let mut stmt = self.0.prepare("SELECT id, customer, item, quantity, unit_price, status FROM orders ORDER BY id DESC").map_err(|e| e.to_string())?;
        let rows = stmt.query_map([], |r| {
            let status = match r.get::<_, i64>(5)? { 0 => Status::New, 1 => Status::Preparing, 2 => Status::Delivered, _ => Status::Cancelled };
            Ok(Order { id: r.get(0)?, customer: r.get(1)?, item: r.get(2)?, quantity: r.get(3)?, unit_price: r.get(4)?, status })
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
            let n = self.0.execute("UPDATE orders SET customer=?1,item=?2,quantity=?3,unit_price=?4 WHERE id=?5", params![customer,item,q,p,id]).map_err(|e| e.to_string())?;
            if n != 1 { return Err("Không tìm thấy đơn.".into()); }
            Ok(id)
        } else {
            self.0.execute("INSERT INTO orders(customer,item,quantity,unit_price) VALUES(?1,?2,?3,?4)", params![customer,item,q,p]).map_err(|e| e.to_string())?;
            Ok(self.0.last_insert_rowid())
        }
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
        self.0.execute("UPDATE orders SET status=?1 WHERE id=?2", params![status.code(),id]).map_err(|e| e.to_string())?;
        Ok(())
    }
}

pub fn dong(n: i64) -> String {
    let s = n.to_string();
    let mut o = String::with_capacity(s.len() + s.len()/3 + 4);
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
    fn fixture() -> Draft {
        Draft { customer: "Khách thử".into(), item: "Trà đào".into(), quantity: "2".into(), unit_price: "35000".into() }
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
    fn rejects_invalid_quantities_and_missing_orders() {
        let db = Orders::open(None).unwrap();
        let mut d = fixture();
        d.quantity = "0".into();
        assert!(db.save(None, &d).is_err());
        assert!(db.list().unwrap().is_empty());
        assert!(db.set_status(32, Status::Preparing).is_err());
    }
}
