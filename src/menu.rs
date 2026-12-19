use nsh_core::element::ImageSrc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category { Coffee, Tea, Blend }

#[derive(Clone, Copy)]
pub struct Drink {
    pub code: &'static str,
    pub name: &'static str,
    pub price: i64,
    pub category: Category,
    pub light: &'static str,
    pub base: &'static str,
    pub top: &'static str,
}

use Category::*;
pub const MENU: [Drink; 9] = [
    Drink { code:"CF01", name:"Cà phê sữa đá", price:29000, category:Coffee, light:"#F9EDE1", base:"#9D5429", top:"#643218" },
    Drink { code:"CF02", name:"Bạc xỉu dừa", price:39000, category:Coffee, light:"#F1EADD", base:"#F3D6A4", top:"#A86A37" },
    Drink { code:"CF03", name:"Cà phê muối", price:35000, category:Coffee, light:"#F8E9DC", base:"#653E2D", top:"#D99D62" },
    Drink { code:"CF04", name:"Cà phê trứng", price:45000, category:Coffee, light:"#FFF0D4", base:"#845135", top:"#F4BF61" },
    Drink { code:"CF05", name:"Cold brew cam", price:49000, category:Coffee, light:"#FFECD8", base:"#783820", top:"#DC8536" },
    Drink { code:"DX01", name:"Matcha espresso", price:55000, category:Blend, light:"#ECF3DD", base:"#6E8D42", top:"#AFB873" },
    Drink { code:"TR01", name:"Trà đào cam sả", price:49000, category:Tea, light:"#FFF0D5", base:"#E5A047", top:"#FBCD6A" },
    Drink { code:"TR02", name:"Trà chanh dây", price:35000, category:Tea, light:"#FFF5CE", base:"#D78E21", top:"#EDD963" },
    Drink { code:"DX02", name:"Sinh tố bơ", price:49000, category:Blend, light:"#EEF4DC", base:"#80984C", top:"#CAD687" },
];

/// Original vector art, embedded in the native application (no external assets).
pub fn drink_art(drink: Drink) -> ImageSrc {
    let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="180" height="128" viewBox="0 0 180 128">
      <defs>
        <linearGradient id="ground" x2="0" y2="1"><stop stop-color="#FFFFFF"/><stop offset="1" stop-color="{wash}"/></linearGradient>
        <linearGradient id="drink" x1="0" y1="0" x2="1" y2="1"><stop stop-color="{top}"/><stop offset=".62" stop-color="{base}"/><stop offset="1" stop-color="{top}"/></linearGradient>
        <linearGradient id="glass"><stop stop-color="#fff" stop-opacity=".68"/><stop offset=".32" stop-color="#fff" stop-opacity=".15"/><stop offset=".76" stop-color="#fff" stop-opacity=".02"/><stop offset="1" stop-color="#fff" stop-opacity=".63"/></linearGradient>
        <clipPath id="inside"><path d="M60 42 Q90 35 120 42 L112 109 Q90 119 68 109Z"/></clipPath>
      </defs>
      <rect width="180" height="128" rx="15" fill="url(#ground)"/>
      <circle cx="90" cy="59" r="43" fill="{wash}" opacity=".68"/>
      <ellipse cx="90" cy="113" rx="39" ry="9" fill="{base}" opacity=".14"/>
      <path d="M58 40 Q90 31 122 40 L114 111 Q90 122 66 111Z" fill="#fff" opacity=".84"/>
      <g clip-path="url(#inside)">
        <rect x="55" y="40" width="73" height="74" fill="url(#drink)"/>
        <path d="M58 67 Q73 60 87 67 T124 64 L124 54 Q107 53 90 57 T58 55Z" fill="{top}" opacity=".8"/>
        <g fill="#fff9e9" opacity=".49"><rect x="71" y="44" width="13" height="13" rx="3" transform="rotate(-13 77 50)"/><rect x="91" y="50" width="13" height="12" rx="3" transform="rotate(17 97 54)"/><rect x="100" y="39" width="12" height="13" rx="3" transform="rotate(-14 106 46)"/></g>
        <rect x="59" y="39" width="62" height="76" fill="url(#glass)"/>
      </g>
      <ellipse cx="90" cy="41" rx="30" ry="7" fill="{top}" opacity=".68" stroke="#fff" stroke-opacity=".84" stroke-width="2"/>
      <path d="M104 47L114 19L122 16" fill="none" stroke="#f5fff9" stroke-width="4" stroke-linecap="round"/>
      <path d="M68 55L73 103" fill="none" stroke="#fff" stroke-opacity=".45" stroke-width="2" stroke-linecap="round"/>
      </svg>"##,wash=drink.light,base=drink.base,top=drink.top);
    ImageSrc::svg_markup(&svg)
}

pub fn folded(t: &str) -> String {
    t.chars().flat_map(|c| c.to_lowercase()).map(|c| match c {
        'à'|'á'|'ả'|'ã'|'ạ'|'ă'|'ằ'|'ắ'|'ẳ'|'ẵ'|'ặ'|'â'|'ầ'|'ấ'|'ẩ'|'ẫ'|'ậ' => 'a',
        'è'|'é'|'ẻ'|'ẽ'|'ẹ'|'ê'|'ề'|'ế'|'ể'|'ễ'|'ệ' => 'e',
        'ì'|'í'|'ỉ'|'ĩ'|'ị' => 'i',
        'ò'|'ó'|'ỏ'|'õ'|'ọ'|'ô'|'ồ'|'ố'|'ổ'|'ỗ'|'ộ'|'ơ'|'ờ'|'ớ'|'ở'|'ỡ'|'ợ' => 'o',
        'ù'|'ú'|'ủ'|'ũ'|'ụ'|'ư'|'ừ'|'ứ'|'ử'|'ữ'|'ự' => 'u',
        'ỳ'|'ý'|'ỷ'|'ỹ'|'ỵ' => 'y',
        'đ' => 'd', _ => c,
    }).collect()
}
