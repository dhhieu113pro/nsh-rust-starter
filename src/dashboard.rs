use crate::{
    auth::{self, Role, Session},
    customize::CartLine,
    discount::Discount,
    orders::{Orders,Payment},
};
use rusqlite::{Connection, params};

pub fn schema(db: &Connection) -> Result<(), String> {
    db.execute_batch(
        "
        CREATE INDEX IF NOT EXISTS sales_by_time ON pos_sales(placed_at);
        CREATE INDEX IF NOT EXISTS refunds_by_time ON pos_refunds(recorded_at);
        CREATE TABLE IF NOT EXISTS pos_active_carts (
            window_id INTEGER PRIMARY KEY,
            account_id INTEGER NOT NULL REFERENCES local_accounts(id),
            items TEXT NOT NULL, quantity INTEGER NOT NULL, due INTEGER,
            seen_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        DELETE FROM pos_active_carts WHERE seen_at < datetime('now','-45 seconds');
    ",
    )
    .map_err(|e| e.to_string())
}

#[derive(Clone, Debug, PartialEq)]
pub struct Dashboard {
    pub date: String,
    pub hour: usize,
    pub sales: i64,
    pub refunds: i64,
    pub net: [i64; 8],
    pub orders: Vec<Sale>,
    pub shifts: Vec<Shift>,
    pub carts: Vec<Cart>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sale {
    pub id: i64,
    pub time: String,
    pub seller: String,
    pub items: String,
    pub amount: i64,
    pub payment: Payment,
    pub refunded: bool,
    pub shift: Option<i64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shift {
    pub id: i64,
    pub name: String,
    pub start: String,
    pub end: Option<String>,
    pub minutes: i64,
    pub count: usize,
    pub sales: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cart {
    pub seller: String,
    pub items: String,
    pub quantity: u32,
    pub due: Option<i64>,
}

impl Orders {
    // Only a view of the live cart. It cannot be checked out or restored from here.
    pub fn publish_cart(
        &self,
        s: &Session,
        window: i64,
        lines: &[CartLine],
        discount: Discount,
    ) -> Result<(), String> {
        auth::check(&self.0, s, &[Role::Manager, Role::Staff])?;
        if lines.is_empty() {
            self.0
                .execute(
                    "DELETE FROM pos_active_carts WHERE window_id=?1 AND account_id=?2",
                    params![window, s.id()],
                )
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        let (count, gross) = crate::pos::details(lines);
        let due = discount.price(gross).ok().map(|p| p.due);
        let items = lines
            .iter()
            .map(CartLine::details)
            .collect::<Vec<_>>()
            .join("\n");
        self.0.execute("INSERT INTO pos_active_carts(window_id,account_id,items,quantity,due)
            VALUES(?1,?2,?3,?4,?5) ON CONFLICT(window_id) DO UPDATE SET
            items=excluded.items,quantity=excluded.quantity,due=excluded.due,seen_at=CURRENT_TIMESTAMP
            WHERE account_id=excluded.account_id",
            params![window,s.id(),items,count,due]).map_err(|e|e.to_string())?;
        Ok(())
    }

    pub fn dashboard(&self, s: &Session) -> Result<Dashboard, String> {
        auth::check(&self.0, s, &[Role::Manager])?;
        self.dashboard_at("now").map_err(|e| e.to_string())
    }

    fn dashboard_at(&self, now: &str) -> rusqlite::Result<Dashboard> {
        // Use the same UTC+7 business day as the receipts. One snapshot across all panels.
        let tx = self.0.unchecked_transaction()?;
        let (start,end,date,hour):(String,String,String,usize)=tx.query_row(
            "SELECT datetime(?1,'+7 hours','start of day','-7 hours'),
                    datetime(?1,'+7 hours','start of day','+1 day','-7 hours'),
                    strftime('%d/%m/%Y',?1,'+7 hours'),CAST(strftime('%H',?1,'+7 hours') AS INTEGER)",
            [now],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,crate::sql_usize(r,3)?)))?;
        let mut shifts=tx.prepare("SELECT sh.id,u.name,
                strftime(CASE WHEN sh.started_at<?1 THEN '%d/%m %H:%M' ELSE '%H:%M' END,sh.started_at,'+7 hours'),
                strftime('%H:%M',sh.ended_at,'+7 hours'),
                MAX(0,(unixepoch(COALESCE(sh.ended_at,?3))-unixepoch(sh.started_at))/60)
            FROM shifts sh JOIN local_accounts u ON u.id=sh.account_id
            WHERE sh.started_at<?2 AND (sh.ended_at IS NULL OR sh.ended_at>=?1)
            ORDER BY sh.ended_at IS NULL DESC, sh.started_at DESC,sh.id DESC")?
            .query_map(params![start,end,now],|r|Ok(Shift{
                id:r.get(0)?, name:r.get(1)?, start:r.get(2)?, end:r.get(3)?,
                minutes:r.get(4)?, count:0, sales:0,
            }))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let by_id = shifts
            .iter()
            .enumerate()
            .map(|(i, sh)| (sh.id, i))
            .collect::<std::collections::HashMap<_, _>>();
        let mut net = [0; 8];
        let mut sales = 0;
        let mut refunds = 0;
        let orders=tx.prepare("SELECT o.id,strftime('%H:%M',p.placed_at,'+7 hours'),
                COALESCE(h.cashier,u.name,'Chưa rõ'),o.item,o.unit_price,p.payment,
                r.order_id IS NOT NULL,a.shift_id,CAST(strftime('%H',p.placed_at,'+7 hours') AS INTEGER)/3
            FROM pos_payments p JOIN orders o ON o.id=p.order_id
            LEFT JOIN sale_attribution a ON a.order_id=p.order_id
            LEFT JOIN pos_bill_header h ON h.order_id=p.order_id
            LEFT JOIN local_accounts u ON u.id=a.account_id
            LEFT JOIN pos_refunds r ON r.order_id=p.order_id
            WHERE p.placed_at>=?1 AND p.placed_at<?2 ORDER BY p.placed_at DESC,p.order_id DESC")?
            .query_map([&start,&end],|r|{
                let sale=Sale{id:r.get(0)?,time:r.get(1)?,seller:r.get(2)?,items:r.get(3)?,
                    amount:r.get(4)?,payment:Payment::from_key(&r.get::<_,String>(5)?),refunded:r.get(6)?,shift:r.get(7)?};
                sales+=sale.amount;
                net[crate::sql_usize(r,8)?]+=sale.amount;
                if let Some(&i)=sale.shift.and_then(|id|by_id.get(&id)) {
                    shifts[i].count+=1;
                    shifts[i].sales+=sale.amount;
                }
                Ok(sale)
            })?.collect::<rusqlite::Result<Vec<_>>>()?;
        // A refund belongs to the hour money was returned, even for an older sale.
        let mut query = tx.prepare(
            "SELECT CAST(strftime('%H',recorded_at,'+7 hours') AS INTEGER)/3,SUM(amount)
            FROM pos_refunds WHERE recorded_at>=?1 AND recorded_at<?2 GROUP BY 1",
        )?;
        let mut rows = query.query([&start, &end])?;
        while let Some(row) = rows.next()? {
            let amount: i64 = row.get(1)?;
            refunds += amount;
            net[crate::sql_usize(row,0)?] -= amount;
        }
        let carts = tx
            .prepare(
                "SELECT u.name,c.items,c.quantity,c.due FROM pos_active_carts c
            JOIN local_accounts u ON u.id=c.account_id WHERE c.seen_at>=datetime(?1,'-45 seconds')
            ORDER BY c.window_id",
            )?
            .query_map([now], |r| {
                Ok(Cart {
                    seller: r.get(0)?,
                    items: r.get(1)?,
                    quantity: r.get(2)?,
                    due: r.get(3)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(Dashboard {
            date,
            hour,
            sales,
            refunds,
            net,
            orders,
            shifts,
            carts,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{customize::Options, orders::Payment};

    #[test]
    fn business_day_uses_sale_and_refund_times_independently() {
        let mut db = Orders::open(None).unwrap();
        let m = db.initialize("Mai", "193527").unwrap();
        let a = db.create_account(&m, "Lan", Role::Staff, "283624").unwrap();
        let s = db.login(a.id, a.role, "283624").unwrap();
        let item = db
            .products(&s)
            .unwrap()
            .into_iter()
            .find(|p| p.code == "CF03")
            .unwrap();
        let cart = [CartLine {
            item,
            count: 1,
            options: Options::default(),
        }];
        let previous = db.checkout_custom_as(&s, &cart, Payment::Cash).unwrap();
        let first = db
            .checkout_discounted(
                &s,
                &cart,
                Payment::Transfer,
                None,
                None,
                Discount::Percent(10),
            )
            .unwrap();
        let last = db.checkout_custom_as(&s, &cart, Payment::Cash).unwrap();
        let next = db.checkout_custom_as(&s, &cart, Payment::Cash).unwrap();
        db.end_shift(&s).unwrap();
        db.refund(&m, previous, "Returned today").unwrap();
        db.refund(&m, last, "Returned today").unwrap();
        for (id, at) in [
            (previous, "2026-12-19 16:59:59"),
            (first, "2026-12-19 17:00:00"),
            (last, "2026-12-20 16:59:59"),
            (next, "2026-12-20 17:00:00"),
        ] {
            db.0.execute(
                "UPDATE pos_sales SET placed_at=? WHERE order_id=?",
                params![at, id],
            )
            .unwrap();
        }
        db.0.execute_batch(
            "UPDATE pos_refunds SET recorded_at='2026-12-20 16:59:59';
            UPDATE shifts SET started_at='2026-12-19 16:00:00',
            ended_at=CASE WHEN ended_at IS NULL THEN NULL ELSE '2026-12-20 17:02:00' END;",
        )
        .unwrap();
        let d = db.dashboard_at("2026-12-20 16:59:59").unwrap();
        assert_eq!(d.date, "20/12/2026");
        assert_eq!(d.orders.len(), 2);
        assert_eq!(d.orders[0].id, last);
        assert!(d.orders[0].refunded);
        assert_eq!(d.orders[1].payment,Payment::Transfer);
        assert_eq!(d.sales, 66_500);
        assert_eq!(d.refunds, 70_000);
        assert_eq!(d.net, [31_500, 0, 0, 0, 0, 0, 0, -35_000]);
        assert_eq!(d.shifts.len(), 2);
        assert!(d.shifts[0].end.is_none());
        assert_eq!(d.shifts[0].minutes, 24 * 60 + 59);
        assert_eq!(d.shifts[1].minutes, 25 * 60 + 2);
        assert_eq!(d.shifts[1].name, "Lan");
        assert_eq!(d.shifts[1].start, "19/12 23:00");
        assert_eq!(d.shifts[1].count, 2);
        assert_eq!(d.shifts[1].sales, 66_500);
    }

    #[test]
    fn live_cart_is_read_only_scoped_and_expires() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("shop.db");
        let mut db = Orders::open(Some(&path)).unwrap();
        let m = db.initialize("Mai", "193527").unwrap();
        let a = db.create_account(&m, "Lan", Role::Staff, "283624").unwrap();
        let s = db.login(a.id, a.role, "283624").unwrap();
        let b = db
            .create_account(&m, "Bao", Role::Accountant, "538271")
            .unwrap();
        let k = db.login(b.id, b.role, "538271").unwrap();
        let other = Orders::open(Some(&path)).unwrap();
        let item = db
            .products(&s)
            .unwrap()
            .into_iter()
            .find(|p| p.code == "CF03")
            .unwrap();
        let cart = [CartLine {
            item,
            count: 2,
            options: Options::default(),
        }];
        assert!(db.dashboard(&s).is_err() && db.dashboard(&k).is_err());
        assert!(db.publish_cart(&k, 1, &cart, Discount::None).is_err());
        db.publish_cart(&s, 1, &cart, Discount::Amount(5_000))
            .unwrap();
        db.publish_cart(&s, 2, &cart, Discount::None).unwrap();
        let d = other.dashboard(&m).unwrap();
        assert_eq!(d.carts.len(), 2);
        assert_eq!(d.carts[0].due, Some(65_000));
        assert_eq!(d.carts[0].seller, "Lan");
        assert_eq!(d.sales, 0);
        assert!(d.orders.is_empty() && d.shifts.is_empty());
        db.publish_cart(&s, 1, &[], Discount::None).unwrap();
        assert_eq!(other.dashboard(&m).unwrap().carts.len(), 1);
        db.0.execute(
            "UPDATE pos_active_carts SET seen_at=datetime('now','-46 seconds')",
            [],
        )
        .unwrap();
        assert!(other.dashboard(&m).unwrap().carts.is_empty());
    }
}
