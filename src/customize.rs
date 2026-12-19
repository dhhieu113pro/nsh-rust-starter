use crate::menu::{Category, MENU};
use crate::orders::dong;

pub const TOPPINGS: [(&str, i64); 4] = [
    ("Trân châu", 5_000), ("Thạch dừa", 5_000), ("Kem sữa", 7_000), ("Thêm trứng", 7_000),
];
pub const LEVELS: [u8; 3] = [30, 50, 100];
pub const SIZES: [(&str, i64); 3] = [("S", 0), ("M", 0), ("L", 8_000)];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    pub size: usize,
    pub sugar: u8,
    pub ice: u8,
    pub toppings: u8,
    pub note: String,
}

impl Default for Options {
    fn default() -> Self { Self { size: 1, sugar: 50, ice: 50, toppings: 0, note: String::new() } }
}

impl Options {
    pub fn allowed(item: usize) -> u8 {
        if MENU[item].category == Category::Food { 0b1000 } else { 0b0111 }
    }
    pub fn valid(&self, item: usize) -> bool {
        self.size < SIZES.len() && LEVELS.contains(&self.sugar) && LEVELS.contains(&self.ice)
            && (self.toppings & !Self::allowed(item)) == 0 && self.note.chars().count() <= 200
    }
    pub fn price(&self, item: usize) -> i64 {
        MENU[item].price + SIZES[self.size].1 + TOPPINGS.iter().enumerate()
            .filter(|(i, _)| self.toppings & (1 << i) != 0).map(|(_, (_, price))| price).sum::<i64>()
    }
    pub fn description(&self, item: usize) -> String {
        let mut parts = vec![format!("Size {}", SIZES[self.size].0)];
        if MENU[item].category != Category::Food {
            parts.push(format!("Đường {}% · Đá {}%", self.sugar, self.ice));
        }
        parts.extend(TOPPINGS.iter().enumerate().filter(|(i, _)| self.toppings & (1 << i) != 0)
            .map(|(_, (name, _))| (*name).to_string()));
        parts.join(" · ")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CartLine { pub item: usize, pub count: u8, pub options: Options }

impl CartLine {
    pub fn details(&self) -> String {
        format!("{} ×{} · {}\n{}{}", MENU[self.item].name, self.count,
            dong(i64::from(self.count) * self.options.price(self.item)), self.options.description(self.item),
            if self.options.note.is_empty() { String::new() } else { format!("\nGhi chú: {}", self.options.note) })
    }
}
