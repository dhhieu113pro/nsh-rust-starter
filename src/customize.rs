use crate::{catalog::Product,orders::dong};

pub const TOPPINGS: [(&str, i64); 4] = [
    ("Trân châu", 5_000), ("Thạch dừa", 5_000), ("Kem sữa", 7_000), ("Thêm trứng", 7_000),
];
pub const LEVELS: [u8; 3] = [30, 50, 100];
pub const SIZES: [&str; 3] = ["S","M","L"];

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Options {
    pub size: usize,
    pub sugar: u8,
    pub ice: u8,
    pub toppings: i64,
    pub note: String,
}
impl Default for Options {
    fn default() -> Self { Self { size: 1, sugar: 50, ice: 50, toppings: 0, note: String::new() } }
}
impl Options {
    pub fn valid(&self, item:&Product) -> bool {
        item.active && item.sells_size(self.size) && LEVELS.contains(&self.sugar) && LEVELS.contains(&self.ice)
            && (self.toppings & !item.mask()) == 0 && self.note.chars().count() <= 200
    }
    pub fn price(&self, item:&Product) -> i64 {
        item.prices[self.size] + item.toppings.iter().filter(|t|self.toppings & (1_i64<<t.id)!=0).map(|t|t.price).sum::<i64>()
    }
    pub fn unit_label(&self,item:&Product)->String {
        let name=&item.size_names[self.size];
        if SIZES.contains(&name.as_str()) || item.category.has_sugar_ice() ||
            item.size_names.iter().all(|v|v.parse::<u16>().is_ok()) {
            format!("Size {name}")
        } else {
            name.clone()
        }
    }
    pub fn base_description(&self,item:&Product)->String {
        let mut parts=vec![self.unit_label(item)];
        if item.category.has_sugar_ice() {parts.push(format!("Đường {}% · Đá {}%",self.sugar,self.ice));}
        parts.join(" · ")
    }
    pub fn topping_names(&self,item:&Product)->String {
        item.toppings.iter().filter(|t|self.toppings&(1_i64<<t.id)!=0)
            .map(|t|t.name.as_str()).collect::<Vec<_>>().join(" · ")
    }
    pub fn description(&self,item:&Product)->String {
        let base=self.base_description(item);
        let toppings=self.topping_names(item);
        if toppings.is_empty(){base}else{format!("{base} · {toppings}")}
    }
}
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CartLine { pub item: Product,pub count:u8,pub options:Options }
impl CartLine {
    pub fn details(&self)->String {
        format!("{} ×{} · {}\n{}{}",self.item.name,self.count,dong(i64::from(self.count)*self.options.price(&self.item)),
            self.options.description(&self.item),
            if self.options.note.is_empty(){String::new()}else{format!("\nGhi chú: {}",self.options.note)})
    }
}
