use crate::{
    auth::{self, Role, Session},
    customize::{CartLine, Options},
    discount::Discount,
    menu::Category,
    orders::{Orders, Payment},
};
use base64::Engine;
use nsh_core::prelude::SharedString;
use rusqlite::{Connection, params, types::Value};

// Photo IDs are persisted as industry:N. Append new entries without reordering.
pub struct Sample {
    pub name: &'static str,
    price: i64,
    group: &'static str,
    unit: &'static str,
    image: &'static [u8],
}
macro_rules! sample {
    ($id:literal, $name:literal, $price:literal, $group:literal, $unit:literal) => {
        Sample {name:$name, price:$price, group:$group, unit:$unit,
            image:include_bytes!(concat!("../assets/industries/",stringify!($id),".jpg"))}
    }
}
pub static IMAGES: &[Sample] = &[
    sample!(0, "Cà phê sữa đá", 29_000, "Cà phê", "Ly"),
    sample!(1, "Matcha latte", 45_000, "Matcha", "Ly"),
    sample!(2, "Áo thun", 150_000, "Áo", "Chiếc"),
    sample!(3, "Quần jean", 350_000, "Quần", "Chiếc"),
    sample!(4, "Phở bò", 50_000, "Món chính", "Tô"),
    sample!(5, "Bánh mì", 25_000, "Bánh mì", "Ổ"),
    sample!(6, "Bánh sừng bò", 35_000, "Bánh nướng", "Cái"),
    sample!(7, "Bánh kem dâu", 55_000, "Bánh ngọt", "Cái"),
    sample!(8, "Sữa rửa mặt", 120_000, "Chăm sóc da", "100 ml"),
    sample!(9, "Son môi", 185_000, "Trang điểm", "Thỏi"),
    sample!(10, "Bó hoa hồng", 250_000, "Hoa bó", "Bó"),
    sample!(11, "Hướng dương", 120_000, "Hoa bó", "Bó"),
    sample!(12, "Táo đỏ", 45_000, "Trái cây nhập", "kg"),
    sample!(13, "Chuối", 25_000, "Trái cây Việt", "kg"),
    sample!(14, "Tai nghe", 350_000, "Âm thanh", "Bộ"),
    sample!(15, "Điện thoại", 3500_000, "Điện thoại", "Máy"),
    sample!(16, "Giày thể thao", 520_000, "Giày dép", "Đôi"),
    sample!(17, "Túi xách", 450_000, "Túi & ba lô", "Chiếc"),
    sample!(18, "Sữa tươi", 35_000, "Sữa", "Hộp"),
    sample!(19, "Gạo", 25_000, "Đồ khô", "kg"),
    sample!(20, "Sổ tay", 38_000, "Sổ & giấy", "Quyển"),
    sample!(21, "Bút chì", 6_000, "Bút viết", "Cây"),
    sample!(22, "Trà sữa", 39_000, "Trà sữa", "Ly"),
    sample!(23, "Trà đào", 35_000, "Trà trái cây", "Ly"),
    sample!(24, "Túi giấy", 10_000, "Bao bì", "Chiếc"),
    sample!(25, "Áo sơ mi trắng", 239_000, "Áo", "Chiếc"),
    sample!(26, "Đầm hai dây", 329_000, "Váy đầm", "Chiếc"),
    sample!(27, "Áo hoodie", 295_000, "Áo", "Chiếc"),
    sample!(28, "Mũ lưỡi trai", 95_000, "Phụ kiện", "Chiếc"),
    sample!(29, "Dép quai ngang", 215_000, "Giày dép", "Đôi"),
    sample!(30, "Ba lô da", 490_000, "Túi & ba lô", "Chiếc"),
    sample!(31, "Serum vitamin C", 249_000, "Chăm sóc da", "30 ml"),
    sample!(32, "Kem dưỡng ẩm", 195_000, "Chăm sóc da", "50 g"),
    sample!(33, "Kem chống nắng", 225_000, "Chống nắng", "50 ml"),
    sample!(34, "Phấn phủ", 179_000, "Trang điểm", "Hộp"),
    sample!(35, "Bó tulip hồng", 390_000, "Hoa bó", "Bó"),
    sample!(36, "Hoa ly trắng", 280_000, "Hoa bó", "Bó"),
    sample!(37, "Lan hồ điệp", 550_000, "Hoa chậu", "Chậu"),
    sample!(38, "Cúc họa mi", 165_000, "Hoa bó", "Bó"),
    sample!(39, "Nho tím", 125_000, "Trái cây nhập", "kg"),
    sample!(40, "Cam vàng", 55_000, "Trái cây nhập", "kg"),
    sample!(41, "Xoài cát", 65_000, "Trái cây Việt", "kg"),
    sample!(42, "Thanh long", 32_000, "Trái cây Việt", "kg"),
    sample!(43, "Cáp USB-C", 89_000, "Cáp & sạc", "Sợi"),
    sample!(44, "Củ sạc nhanh", 259_000, "Cáp & sạc", "Cái"),
    sample!(45, "Loa Bluetooth", 690_000, "Âm thanh", "Cái"),
    sample!(46, "Chuột không dây", 225_000, "Phụ kiện", "Cái"),
    sample!(47, "Bút bi xanh", 5_000, "Bút viết", "Cây"),
    sample!(48, "Kéo thủ công", 22_000, "Dụng cụ", "Cái"),
    sample!(49, "Máy tính bỏ túi", 125_000, "Dụng cụ", "Cái"),
    sample!(50, "Sổ vẽ lò xo", 45_000, "Sổ & giấy", "Quyển"),
    sample!(51, "Mì tôm", 6_000, "Đồ khô", "Gói"),
    sample!(52, "Dầu ăn", 54_000, "Gia vị", "1 lít"),
    sample!(53, "Nước suối", 10_000, "Nước uống", "500 ml"),
    sample!(54, "Trứng gà", 24_000, "Thực phẩm", "Hộp 6 quả"),
    sample!(55, "Cơm sườn nướng", 55_000, "Món chính", "Phần"),
    sample!(56, "Gỏi cuốn tôm", 30_000, "Món phụ", "Phần 3 cuốn"),
    sample!(57, "Cupcake sô cô la", 29_000, "Bánh ngọt", "Cái"),
    sample!(58, "Bánh mì tròn", 42_000, "Bánh mì", "Ổ"),
    sample!(59, "Cà phê đen đá", 25_000, "Cà phê", "Ly"),
    sample!(60, "Trà sữa matcha", 45_000, "Trà sữa", "Ly"),
];
pub const INDUSTRIES: [(&str, &[usize]); 13] = [
    ("Quán cà phê", &[0, 1, 59, 23, 22, 6, 57, 7, 53]),
    ("Shop quần áo", &[2, 3, 25, 26, 27, 28, 16, 17, 30]),
    ("Quán ăn", &[4, 55, 56, 5, 53, 0, 23]),
    ("Tiệm bánh", &[6, 7, 57, 58, 5, 0, 1]),
    ("Mỹ phẩm", &[8, 9, 31, 32, 33, 34]),
    ("Tiệm hoa", &[10, 11, 35, 36, 37, 38]),
    ("Trái cây", &[12, 13, 39, 40, 41, 42]),
    ("Điện tử", &[14, 15, 43, 44, 45, 46]),
    ("Giày & túi", &[16, 17, 29, 30, 28, 24]),
    ("Tạp hóa", &[18, 19, 51, 52, 53, 54, 12, 13, 24]),
    ("Văn phòng phẩm", &[20, 21, 47, 48, 49, 50, 24]),
    ("Trà sữa", &[22, 60, 23, 1, 0, 57, 6]),
    ("Khác", &[24, 20, 47, 17, 30, 28]),
];
pub fn image_src(index: usize) -> SharedString {
    static CACHE: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| {
        IMAGES
            .iter()
            .map(|sample| {
                format!(
                    "data:image/jpeg;base64,{}",
                    base64::engine::general_purpose::STANDARD.encode(sample.image)
                )
            })
            .collect()
    })[index]
        .clone()
        .into()
}
fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

pub fn photo_order(db:&Orders)->Vec<usize>{
    let title=db.0.query_row("SELECT industry FROM personal_shop WHERE id=1",[],|r|r.get::<_,String>(0)).ok();
    let first=INDUSTRIES.iter().find(|(name,_)|Some(*name)==title.as_deref())
        .map_or(&[][..],|(_,images)|*images);
    first.iter().copied().chain((0..IMAGES.len()).filter(|id|!first.contains(id))).collect()
}

fn variants(unit:&str,price:i64)->(u8,[String;3],[i64;3]) {
    let (mask,names,prices)=match unit {
        "kg" => (7, ["500 g","1 kg","2 kg"], [price/2,price,price*2]),
        "Ly" => (7, ["S · 350 ml","M · 500 ml","L · 700 ml"], [price-5_000,price,price+8_000]),
        "Quần" => (7, ["28","30","32"], [price;3]),
        "Đôi" => (7, ["38","39","40"], [price;3]),
        "Áo" => (7, ["S","M","L"], [price;3]),
        _ => (2, ["Lẻ",unit,"Combo"], [price;3]),
    };
    (mask,names.map(str::to_owned),prices)
}

pub fn default_units(db:&Orders,kind:Category,group:&str)->(u8,[String;3]) {
    let industry=db.0.query_row("SELECT industry FROM personal_shop WHERE id=1",[],|r|r.get::<_,String>(0)).ok();
    let index=INDUSTRIES.iter().position(|(name,_)|Some(*name)==industry.as_deref());
    let unit=if kind.has_sugar_ice() {"Ly"} else if kind==Category::Food {"Phần"} else {
        match (index,group) {
            (Some(1),"Quần")=>"Quần",
            (Some(1|8),"Giày dép")=>"Đôi",
            (Some(1|8),"Túi & ba lô"|"Phụ kiện")=>"Chiếc",
            (Some(1),_)=>"Áo",
            (Some(8),_)=>"Đôi",
            (Some(6),_)=>"kg",
            (Some(5),"Hoa chậu")=>"Chậu",
            (Some(5),_)=>"Bó",
            (Some(4),_)=>"Hộp",
            (Some(10),"Bút viết")=>"Cây",
            (Some(10),"Sổ & giấy")=>"Quyển",
            (Some(2),_)=>"Phần",
            _=>"Cái",
        }
    };
    let (mask,names,_)=variants(unit,0);
    (mask,names)
}

fn profile(db: &Connection, name: &str, industry: usize) -> Result<(), String> {
    let title = INDUSTRIES.get(industry).ok_or("Hãy chọn ngành hàng.")?.0;
    db.execute_batch("CREATE TABLE IF NOT EXISTS personal_shop(id INTEGER PRIMARY KEY CHECK(id=1),industry TEXT NOT NULL,created_at TEXT DEFAULT CURRENT_TIMESTAMP);").map_err(err)?;
    db.execute(
        "INSERT INTO personal_shop(id,industry) VALUES(1,?1)",
        [title],
    )
    .map_err(err)?;
    db.execute("INSERT INTO pos_shop(id,name,phone) VALUES(1,?1,'') ON CONFLICT(id) DO UPDATE SET name=excluded.name",[name.trim()]).map_err(err)?;
    Ok(())
}

// Called only while creating a first owner or on an isolated in-memory shop.
fn empty_catalog(db: &Connection) -> Result<(), String> {
    db.execute_batch(
        "DELETE FROM catalog_size_info; DELETE FROM catalog_item_info; DELETE FROM catalog_items;
        DELETE FROM catalog_groups; DELETE FROM catalog_toppings;",
    )
    .map_err(err)
}

pub fn create(
    db: &mut Orders,
    name: &str,
    industry: usize,
    pin: &str,
    trial: Option<&Orders>,
) -> Result<Session, String> {
    auth::initialize_shop(&mut db.0, name, pin, |tx| setup(tx,name,industry,trial))
}

pub(crate) fn setup(tx:&Connection,name:&str,industry:usize,trial:Option<&Orders>)->Result<(),String>{
        profile(tx, name, industry)?;
        empty_catalog(tx)?;
        if let Some(source) = trial {
            // Only copy the editable catalog, never trial orders, payments or credentials.
            for (table, columns) in [
                ("catalog_groups", "id,name,kind,photo,is_other"),
                ("catalog_toppings", "id,name,price,active,photo"),
                (
                    "catalog_items",
                    "code,name,category,small,medium,large,active,assigned",
                ),
                ("catalog_item_info", "code,group_id,photo,sizes"),
                ("catalog_size_info", "code,slot,name,photo"),
            ] {
                let mut stmt = source
                    .0
                    .prepare(&format!("SELECT {columns} FROM {table}"))
                    .map_err(err)?;
                let n = stmt.column_count();
                let slots = vec!["?"; n].join(",");
                let mut insert = tx
                    .prepare(&format!("INSERT INTO {table}({columns}) VALUES({slots})"))
                    .map_err(err)?;
                let mut rows = stmt.query([]).map_err(err)?;
                while let Some(row) = rows.next().map_err(err)? {
                    let values = (0..n)
                        .map(|i| row.get::<_, Value>(i))
                        .collect::<rusqlite::Result<Vec<_>>>()
                        .map_err(err)?;
                    insert
                        .execute(rusqlite::params_from_iter(values))
                        .map_err(err)?;
                }
            }
        } else {
            let drink = matches!(industry, 0 | 11);
            tx.execute(
                "INSERT INTO catalog_groups(id,name,kind,is_other) VALUES(0,?1,?2,?3)",
                params![
                    if drink {
                        "Đồ uống"
                    } else {
                        "Sản phẩm"
                    },
                    if drink { 0 } else { 3 },
                    !drink
                ],
            )
            .map_err(err)?;
        }
        Ok(())
}

pub fn demo(name: &str, industry: usize) -> Result<(Orders, Session), String> {
    let mut db = Orders::open(None)?;
    // Local, disposable preview. The owner creates a separate PIN on setup.
    let owner = db.initialize(name, "000000")?;
    profile(&db.0, name, industry)?;
    let ids = INDUSTRIES[industry].1;
    let extras = db.catalog_toppings(&owner)?;
    empty_catalog(&db.0)?;
    if matches!(industry, 0 | 11) {
        for t in extras {
            let art = ["art:pearls", "art:jelly", "art:foam", "art:egg"][t.id as usize];
            db.save_topping(&owner, None, &t.name, t.price, true, Some(art))?;
        }
    }
    if industry == 2 {
        db.save_topping(&owner,None,"Trứng ốp la",8_000,true,Some("art:egg"))?;
        db.save_topping(&owner,None,"Thêm thịt",20_000,true,None)?;
    }
    for &i in ids {
        let Sample {name:title, price, group, unit, ..} = IMAGES[i];
        let kind = match i {
            0 | 59 => Category::Coffee,
            1 | 22 | 23 | 60 => Category::Tea,
            4..=7 | 55..=58 => Category::Food,
            _ => Category::Other,
        };
        let groups = db.catalog_groups(&owner)?;
        let photo = format!("industry:{i}");
        let gid = if let Some(g) = groups.iter().find(|g| g.name == group) {
            g.id
        } else {
            db.save_group(&owner, None, group, kind, Some(&photo))?;
            db.catalog_groups(&owner)?.last().unwrap().id
        };
        let (sizes,names,prices)=variants(match i {
            2 | 25..=27 => "Áo",
            3 => "Quần",
            _ => unit,
        },price);
        db.save_product(
            &owner,
            false,
            &crate::catalog::Product {
                code: format!("SP{:02}", i + 1),
                name: title.into(),
                category: kind,
                group_id: gid,
                photo: Some(photo.into()),
                sizes,
                size_names: names,
                size_photos: if kind.has_sugar_ice() {
                    ["art:cup-s", "art:cup-m", "art:cup-l"].map(|s| Some(s.into()))
                } else {
                    Default::default()
                },
                prices,
                active: true,
                assigned: match (industry, i) {
                    (0 | 11, 0 | 59) => 4, // milk foam
                    (0 | 11, 23) => 2, // jelly
                    (0 | 11, 1 | 22 | 60) => 7,
                    (2, 55 | 5) => 3,
                    (2, 4) => 2,
                    _ => 0,
                },
                toppings: Vec::new(),
            },
        )?;
    }
    let products = db.products(&owner)?;
    for n in 0..9 {
        let item = products[n % products.len()].clone();
        let payment = [Payment::Cash, Payment::Transfer, Payment::Card][n % 3];
        let line = CartLine {
            item,
            count: if n % 3 == 0 { 2 } else { 1 },
            options: Options::default(),
        };
        let id = db.checkout_discounted(
            &owner,
            &[line],
            payment,
            None,
            None,
            if n == 7 {
                Discount::Percent(10)
            } else {
                Discount::None
            },
        )?;
        db.0.execute("UPDATE pos_sales SET placed_at=datetime('now','+7 hours','start of day',?1,
            CASE WHEN ?2=0 THEN printf('+%d minutes', (CAST(strftime('%H','now','+7 hours') AS INTEGER)*60+
                CAST(strftime('%M','now','+7 hours') AS INTEGER)) * ?3/3) ELSE printf('+%d hours',4+4*?3) END,
            '-7 hours') WHERE order_id=?4",params![format!("-{} days",(8-n)/3),((8-n)/3) as i64,(n%3+1) as i64,id]).map_err(err)?;
    }
    Ok((db, owner))
}

#[derive(Clone, Default, Debug)]
pub struct Day {
    pub date: String,
    pub count: i64,
    pub cash: i64,
    pub transfer: i64,
    pub card: i64,
    pub refunds: i64,
}
impl Day {
    pub fn gross(&self) -> i64 {
        self.cash + self.transfer + self.card
    }
    pub fn net(&self) -> i64 {
        self.gross() - self.refunds
    }
    pub fn label(&self) -> String {
        self.date.split('-').rev().collect::<Vec<_>>().join("/")
    }
}
pub fn revenue(db: &Orders, s: &Session) -> Result<Vec<Day>, String> {
    auth::check(&db.0, s, &[Role::Manager])?;
    let mut stmt =
        db.0.prepare(
            "WITH movements(day,n,cash,transfer,card,refund) AS (
        SELECT date('now','+7 hours'),0,0,0,0,0 UNION ALL
        SELECT date(p.placed_at,'+7 hours'),1,p.cash_amount,
           CASE WHEN p.payment='transfer' THEN o.unit_price ELSE 0 END,p.card_amount,0
        FROM pos_payments p JOIN orders o ON o.id=p.order_id UNION ALL
        SELECT date(recorded_at,'+7 hours'),0,0,0,0,amount FROM pos_refunds UNION ALL
        SELECT date(recorded_at,'+7 hours'),0,0,0,0,0 FROM pos_voids)
        SELECT day,sum(n),sum(cash),sum(transfer),sum(card),sum(refund) FROM movements
        WHERE day IS NOT NULL GROUP BY day ORDER BY day DESC",
        )
        .map_err(err)?;
    stmt.query_map([], |r| {
        Ok(Day {
            date: r.get(0)?,
            count: r.get(1)?,
            cash: r.get(2)?,
            transfer: r.get(3)?,
            card: r.get(4)?,
            refunds: r.get(5)?,
        })
    })
    .map_err(err)?
    .collect::<Result<_, _>>()
    .map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_shop_stays_empty_and_cannot_be_reset_by_setup() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("new.db");
        let mut db = Orders::open(Some(&path)).unwrap();
        assert!(create(&mut db, "An", 1, "bad", None).is_err());
        let s = create(&mut db, "An", 1, "193527", None).unwrap();
        assert!(db.products(&s).unwrap().is_empty());
        drop(db);
        let mut reopened = Orders::open(Some(&path)).unwrap();
        assert!(reopened.products(&s).unwrap().is_empty());
        assert!(reopened.catalog_toppings(&s).unwrap().is_empty());
        assert_eq!(reopened.shop(&s).unwrap().name, "An");
        assert!(create(&mut reopened, "Other", 1, "193527", None).is_err());
        assert_eq!(reopened.shop(&s).unwrap().name, "An");
    }
    #[test]
    fn editable_demo_keeps_products_without_trial_sales() {
        let (trial, s) = demo("An", 1).unwrap();
        let mut item = trial.products(&s).unwrap().remove(0);
        item.name = "Áo xanh".into();
        trial.save_product(&s, true, &item).unwrap();
        let mut db = Orders::open(None).unwrap();
        let owner = create(&mut db, "An", 1, "193527", Some(&trial)).unwrap();
        assert_eq!(db.products(&owner).unwrap()[0], item);
        assert_eq!(revenue(&db, &owner).unwrap()[0].net(), 0);
        assert!(db.receipts(&owner).unwrap().is_empty());
        let days = revenue(&trial, &s).unwrap();
        assert_eq!(days.len(), 3);
        assert_eq!(days.iter().map(|d| d.count).sum::<i64>(), 9);
        assert_eq!(days[0].net(), trial.dashboard(&s).unwrap().sales);
        for day in days {
            let receipts = trial.receipts_on(&s, &day.date).unwrap();
            assert_eq!(day.gross(), receipts.iter().map(|r| r.total).sum::<i64>());
        }
    }
    #[test]
    fn vietnam_midnight_and_later_refunds_are_separate() {
        let (mut db, s) = demo("Tiệm", 0).unwrap();
        let receipt = db.receipts(&s).unwrap().remove(0);
        db.refund(&s, receipt.id, "Thử hoàn tiền").unwrap();
        db.0.execute(
            "UPDATE pos_sales SET placed_at='2021-01-01 16:59:59' WHERE order_id=?1",
            [receipt.id],
        )
        .unwrap();
        db.0.execute(
            "UPDATE pos_refunds SET recorded_at='2021-01-01 17:00:00' WHERE order_id=?1",
            [receipt.id],
        )
        .unwrap();
        let days = revenue(&db, &s).unwrap();
        assert_eq!(
            days.iter().find(|d| d.date == "2021-01-01").unwrap().net(),
            receipt.total
        );
        assert_eq!(
            days.iter().find(|d| d.date == "2021-01-02").unwrap().net(),
            -receipt.total
        );
        assert_eq!(
            days.iter().map(|d| d.net()).sum::<i64>(),
            db.receipts(&s)
                .unwrap()
                .iter()
                .filter(|r| r.refund.is_none())
                .map(|r| r.total)
                .sum::<i64>()
        );
    }
    #[test]
    fn demo_catalog_for_every_industry() {
        for (i, (industry, items)) in INDUSTRIES.iter().enumerate() {
            let (db, owner) = demo("Tiệm", i).unwrap();
            assert!(items.len() >= 6);
            assert!(db.catalog_groups(&owner).unwrap().len() >= 2);
            assert_eq!(db.products(&owner).unwrap().len(), items.len());
            let receipts=db.receipts(&owner).unwrap();
            assert_eq!(receipts.len(),9);
            let days=revenue(&db,&owner).unwrap();
            assert_eq!(days.len(),3);
            for day in &days {
                assert_eq!(day.count,3);
                assert!(day.cash>0 && day.card>0 && day.transfer>0);
                let bills=db.receipts_on(&owner,&day.date).unwrap();
                assert_eq!(day.net(),bills.iter().map(|r|r.total).sum::<i64>());
            }
            assert_eq!(db.dashboard(&owner).unwrap().sales,days[0].net());
            let order=photo_order(&db);
            assert!(order.starts_with(items));
            assert_eq!(order.len(),IMAGES.len());
            let mut shop=Orders::open(None).unwrap();
            let session=create(&mut shop,"Tiệm riêng",i,"549036",Some(&db)).unwrap();
            assert_eq!(shop.shop(&session).unwrap().name,"Tiệm riêng");
            let products=shop.products(&session).unwrap();
            assert_eq!(products,db.products(&owner).unwrap());
            let groups=shop.catalog_groups(&session).unwrap();
            assert!(groups.iter().all(|g|g.count>0 && g.photo.is_some()));
            assert_eq!(revenue(&shop,&session).unwrap()[0].net(),0);
            assert!(shop.receipts(&session).unwrap().is_empty());
            let mut cart=Vec::new();
            for &id in *items {
                let sample=&IMAGES[id];
                let p=products.iter().find(|p|p.name==sample.name).unwrap();
                assert_eq!(p.photo.as_deref().unwrap(),format!("industry:{id}"));
                assert!(sample.image.starts_with(&[0xff,0xd8]));
                assert_eq!(p.mask(),p.assigned);
                assert!(groups.iter().any(|g|g.id==p.group_id && g.name==sample.group));
                assert_eq!(p.prices[p.default_size()],sample.price);
                if sample.unit=="kg" {
                    assert_eq!(p.size_names,["500 g","1 kg","2 kg"]);
                    assert_eq!(p.prices,[sample.price/2,sample.price,sample.price*2]);
                }
                for size in (0..3).filter(|&n|p.sells_size(n)) {
                    let options=Options{size,..Default::default()};
                    assert!(options.valid(p) && options.price(p)>0);
                    if p.sizes==2 {assert_eq!(options.unit_label(p),sample.unit);}
                    cart.push(CartLine{item:p.clone(),count:2,options});
                }
            }
            let expected=cart.iter().map(|l|2*l.options.price(&l.item)).sum::<i64>();
            shop.checkout_discounted(&session,&cart,Payment::Transfer,None,None,Discount::None).unwrap();
            let bill=shop.receipts(&session).unwrap().remove(0);
            assert_eq!(bill.total,expected);
            assert_eq!(bill.detail_lines.len(),cart.len());
            let slip=crate::printing::Slip::receipt(&bill).lines().join("\n");
            for (line,detail) in cart.iter().zip(&bill.detail_lines) {
                assert_eq!(line.options.description(&line.item),detail.options);
                let unit=line.options.unit_label(&line.item);
                assert!(slip.contains(&unit),"{industry}: {unit}");
            }
            println!("{industry} | {} groups | {} products | {} variants | {} receipts",groups.len(),products.len(),cart.len(),receipts.len());
        }
    }
}
