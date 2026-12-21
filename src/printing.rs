use std::{collections::HashMap, io::Write, net::{Ipv4Addr, Shutdown, SocketAddrV4, TcpStream}, sync::OnceLock, time::Duration};

use crate::{customize::CartLine, orders::{Receipt, Shop, dong}};

const COLS: usize = 30;
const WIDTH: usize = 384;
const STRIDE: usize = WIDTH / 8;
const CELL_W: usize = 12;
const CELL_H: usize = 25;
const LINE_H: usize = 28;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style { Brand, Title, Center, Body, Caption, Item, Detail, Amount, Total, Rule }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub style: Style,
    pub left: String,
    pub right: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slip {
    pub title: &'static str,
    pub rows: Vec<Row>,
}

use crate::orders::ReceiptItem;
use Style::*;

impl Slip {
    fn row(&mut self, style:Style, left:impl Into<String>, right:impl Into<String>) {
        self.rows.push(Row{style,left:left.into(),right:right.into()});
    }
    fn line(&mut self,style:Style,s:impl Into<String>) {self.row(style,s,"");}
    fn amount(&mut self,label:&str,n:i64){self.row(Amount,label,dong(n));}

    #[cfg(any(test, target_arch = "wasm32"))]
    pub fn lines(&self)->Vec<String>{
        self.rows.iter().map(|r|if r.right.is_empty(){r.left.clone()}else{format!("{} {}",r.left,r.right)}).collect()
    }

    #[cfg(test)]
    pub fn quote(cart:&[CartLine],staff:&str,total:i64,shop:&Shop,time:&str)->Self {
        Self::quote_priced(cart,staff,crate::discount::Price{gross:total,saved:0,due:total},shop,time)
    }

    pub fn quote_priced(cart:&[CartLine],staff:&str,price:crate::discount::Price,shop:&Shop,time:&str)->Self{
        let mut slip=Self::header(shop,None,staff,time);
        slip.line(Title,"CHƯA THANH TOÁN");
        slip.items(cart.iter().map(ReceiptItem::from),"");
        slip.totals(price.due,(price.saved>0).then_some((price.gross,price.saved)));
        slip.line(Rule,"");
        slip.line(Center,"Vui lòng kiểm tra lại đơn.");
        slip
    }

    pub fn receipt(receipt:&Receipt)->Self {
        let mut slip=Self::header(&receipt.shop,Some(receipt.id),receipt.staff.as_deref().unwrap_or("Chưa gán nhân viên"),&receipt.time);
        if receipt.refund.is_some(){slip.line(Title,"ĐÃ HOÀN TIỀN");}
        slip.items(receipt.detail_lines.iter().cloned(),&receipt.items);
        slip.totals(receipt.total,receipt.discount);
        slip.row(Body,"Thanh toán",receipt.payment.label());
        if receipt.card>0 {
            if receipt.total>receipt.card {slip.amount("Tiền mặt:",receipt.total-receipt.card);}
            slip.amount("Thẻ:",receipt.card);
        } else if let Some((received,change))=receipt.cash {
            slip.amount("Khách đưa:",received);
            slip.amount("Tiền thối:",change);
        }
        if let Some(refund)=&receipt.refund {
            slip.amount("Đã hoàn:",receipt.total);
            slip.line(Detail,refund.time.clone());
        }
        slip.line(Rule,"");
        slip.line(Title,"Cảm ơn quý khách!");
        slip.line(Center,"Phiếu thu, không phải hóa đơn điện tử thuế.");
        slip
    }

    fn header(shop:&Shop,id:Option<i64>,staff:&str,time:&str)->Self {
        let title=if id.is_some() {"PHIẾU ĐÃ THANH TOÁN"} else {"PHIẾU TẠM TÍNH"};
        let mut slip=Self{title,rows:Vec::new()};
        slip.line(Brand,shop.name.clone());
        if !shop.phone.is_empty(){slip.line(Center,format!("ĐT: {}",shop.phone));}
        slip.line(Title,title);
        if let Some(id)=id {slip.line(Title,format!("Mã đơn #{id:04}"));}
        slip.line(Body,format!("Ngày giờ: {time}"));
        slip.line(Body,format!("Nhân viên: {staff}"));
        slip
    }

    fn items(&mut self,items:impl Iterator<Item=ReceiptItem>,fallback:&str){
        self.line(Rule,"");
        self.row(Caption,"MÓN · SL × ĐƠN GIÁ","THÀNH TIỀN");
        let mut empty=true;
        for (i,item) in items.enumerate(){
            empty=false;
            self.line(Item,format!("{}. {}",i+1,item.name));
            self.row(Amount,format!("{} × {}",item.qty,dong(item.price)),dong(item.qty*item.price));
            self.line(Detail,item.options);
            if !item.note.is_empty(){self.line(Detail,format!("Ghi chú: {}",item.note));}
        }
        if empty {self.line(Body,fallback);}
        self.line(Rule,"");
    }
    fn totals(&mut self,total:i64,discount:Option<(i64,i64)>){
        if let Some((gross,saved))=discount {
            self.amount("Tiền hàng:",gross);
            self.amount("Giảm giá:",saved);
        }
        self.row(Total,"TỔNG:",dong(total));
    }

    fn raster(&self) -> (usize, Vec<u8>) {
        let mut bytes=vec![0u8; STRIDE*12];
        let glyphs=glyphs();
        for row in &self.rows {
            if row.style==Rule {
                bytes.extend(vec![0;STRIDE*10]);
                bytes.extend((0..STRIDE).map(|i|if (2..STRIDE-2).contains(&i){0xfc}else{0}));
                bytes.extend(vec![0;STRIDE*10]);
                continue;
            }
            let bold=matches!(row.style,Style::Brand|Title|Item|Total|Caption);
            let centered=matches!(row.style,Style::Brand|Title|Center);
            let mut lines=wrap(&row.left);
            if !row.right.is_empty() {
                let w=row.right.chars().count();
                let last=lines.last_mut().unwrap();
                if last.chars().count()+w<COLS {
                    last.push_str(&" ".repeat(COLS-w-last.chars().count()));
                    last.push_str(&row.right);
                } else {
                    lines.push(format!("{:>COLS$}",row.right));
                }
            }
            if matches!(row.style,Item|Title|Total){bytes.extend(vec![0;STRIDE*6]);}
            for s in lines {
                let width=s.chars().count()*CELL_W;
                let sx=if row.style==Style::Brand && width<=180 {2}else{1};
                let sy=if matches!(row.style,Style::Brand|Total){2}else{1};
                let start=if centered {(WIDTH-width*sx)/2}else{12};
                let offset=bytes.len();
                bytes.resize(offset+LINE_H*sy*STRIDE,0);
                for (i,ch) in s.chars().enumerate(){
                    let glyph=glyphs.get(&ch).unwrap_or(&glyphs[&'?']);
                    for (y,bits) in glyph.iter().enumerate(){
                        for x in 0..CELL_W {
                            if bits & (1 << (CELL_W-1-x)) == 0 {continue;}
                            let col=start+(i*CELL_W+x)*sx;
                            for dy in 0..sy {
                                for px in col..col+sx+usize::from(bold) {
                                    bytes[offset+(y*sy+dy)*STRIDE+px/8] |= 0x80 >> (px%8);
                                }
                            }
                        }
                    }
                }
            }
        }
        bytes.extend(vec![0;STRIDE*12]);
        (bytes.len()/STRIDE,bytes)
    }

    pub fn simulated_strips(&self) -> Vec<(String,usize)> {
        use std::fmt::Write as _;
        let (_, pixels)=self.raster();
        pixels.chunks(STRIDE*224).map(|strip| {
            let h=strip.len()/STRIDE;
            let mut commands=String::new();
            for (y,row) in strip.chunks_exact(STRIDE).enumerate() {
                let mut x=0;
                while x<WIDTH {
                    if row[x/8] & (0x80>>(x%8))==0 {x+=1;continue;}
                    let start=x;
                    while x<WIDTH && row[x/8] & (0x80>>(x%8))!=0 {x+=1;}
                    let n=x-start;
                    let _=write!(commands,"M{start} {y}h{n}v1h-{n}z");
                }
            }
            (format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{WIDTH}\" height=\"{h}\" viewBox=\"0 0 {WIDTH} {h}\"><rect width=\"100%\" height=\"100%\" fill=\"white\"/><path fill=\"#13253c\" d=\"{commands}\"/></svg>"),h)
        }).collect()
    }

    /// Raster, not raw customer text; notes can never insert printer control codes.
    pub fn escpos(&self) -> Vec<u8> {
        let (h, raster) = self.raster();
        let mut job = Vec::with_capacity(raster.len()+2+((h+191)/192)*8+3);
        job.extend(b"\x1b@");
        for band in raster.chunks(STRIDE*192) {
            job.extend([0x1d,0x76,0x30,0,STRIDE as u8,0,(band.len()/STRIDE) as u8,0]);
            job.extend(band);
        }
        // Feed only. No cash drawer pulse or automatic cutter command.
        job.extend(b"\n\n\n");
        job
    }
}

fn wrap(input: &str) -> Vec<String> {
    let mut lines=Vec::new();
    for paragraph in input.lines() {
        let mut line=String::new();
        for word in paragraph.split_whitespace() {
            let word=word.chars().filter(|c|!c.is_control()).collect::<Vec<_>>();
            if word.is_empty(){continue}
            if !line.is_empty() && line.chars().count()+1+word.len()>COLS { lines.push(std::mem::take(&mut line)); }
            if !line.is_empty(){line.push(' ');}
            for ch in word {
                if line.chars().count()==COLS { lines.push(std::mem::take(&mut line)); }
                line.push(ch);
            }
        }
        lines.push(line);
    }
    lines
}

fn glyphs() -> &'static HashMap<char,[u16;CELL_H]> {
    static GLYPHS: OnceLock<HashMap<char,[u16;CELL_H]>> = OnceLock::new();
    GLYPHS.get_or_init(||include_str!("receipt_glyphs.txt").lines().map(|line| {
        let (cp,bits)=line.split_once(':').unwrap();
        let ch=char::from_u32(u32::from_str_radix(cp,16).unwrap()).unwrap();
        let rows=std::array::from_fn(|i|u16::from_str_radix(&bits[3*i..3*i+3],16).unwrap());
        (ch,rows)
    }).collect())
}

pub fn endpoint(ip: &str, port: &str) -> Result<SocketAddrV4,String> {
    let ip: Ipv4Addr=ip.trim().parse().map_err(|_|"Nhập địa chỉ IPv4 của máy in, ví dụ 192.168.1.100.")?;
    if !ip.is_private() { return Err("Chỉ nhận địa chỉ IPv4 nội bộ (LAN).".into()); }
    let port=port.trim().parse::<u16>().ok().filter(|&n|n!=0).ok_or("Cổng không hợp lệ.")?;
    Ok(SocketAddrV4::new(ip,port))
}

pub fn transmit(endpoint: SocketAddrV4, job: &[u8]) -> Result<(),String> {
    let mut tcp=TcpStream::connect_timeout(&endpoint.into(),Duration::from_millis(1500))
        .map_err(|_|"Không kết nối được máy in. Kiểm tra Wi-Fi, IP và cổng.")?;
    tcp.set_write_timeout(Some(Duration::from_secs(2))).map_err(|_|"Không thiết lập được máy in.")?;
    tcp.write_all(job).and_then(|_|tcp.shutdown(Shutdown::Write))
        .map_err(|_|"Gửi không hoàn tất. Kiểm tra máy in trước khi thử lại.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{auth::Role, customize::Options, orders::{Orders,Payment}};
    use std::{io::Read,net::TcpListener};

    #[test]
    fn preview_quote_and_paid_receipt_keep_distinct_state() {
        let mut db=Orders::open(None).unwrap();
        let manager=db.initialize("Quản lý","193527").unwrap();
        let staff=db.create_account(&manager,"Lan",Role::Staff,"283624").unwrap();
        let accountant=db.create_account(&manager,"Minh",Role::Accountant,"538271").unwrap();
        let staff=db.login(staff.id,staff.role,"283624").unwrap();
        let accountant=db.login(accountant.id,accountant.role,"538271").unwrap();
        let item=CartLine {item:crate::catalog::sample(1),count:1,options:Options { note:"Để riêng topping".into(),..Options::default() }};
        let name="Quán Trà Mây";
        let phone="0000000000";
        assert!(db.set_shop(&staff,name,phone).is_err());
        assert!(db.set_shop(&manager,name,"012abc345").is_err());
        db.set_shop(&manager,name,phone).unwrap();
        let (shop,ts)=db.quote_header(&staff).unwrap();
        let quote=Slip::quote(std::slice::from_ref(&item),staff.name(),39_000,&shop,&ts);
        assert!(quote.lines().contains(&"CHƯA THANH TOÁN".into()));
        let bytes=quote.escpos();
        assert!(db.receipts(&manager).unwrap().is_empty());
        assert!(!quote.simulated_strips().is_empty());
        assert!(!bytes.windows("Để riêng".len()).any(|w|w=="Để riêng".as_bytes()));
        assert_ne!(glyphs()[&'Đ'],glyphs()[&'D']);
        let id=db.checkout_custom_as(&staff,&[item],Payment::Transfer).unwrap();
        assert!(db.paid_receipt(&accountant,id).is_err());
        db.set_shop(&manager,"Quán mới","0000000001").unwrap();
        let original=db.paid_receipt(&staff,id).unwrap();
        assert_ne!(original.time,"Không rõ");
        assert_eq!(original.time.len(),19);
        let bill=Slip::receipt(&original);
        assert!(bill.lines().contains(&name.into()));
        assert!(bill.lines().contains(&format!("ĐT: {phone}")));
        assert!(bill.lines().contains(&"Nhân viên: Lan".into()));
        assert!(bill.lines().contains(&"PHIẾU ĐÃ THANH TOÁN".into()));
        assert!(bill.lines().contains(&"Mã đơn #0001".into()));
        assert!(bill.lines().contains(&"Ghi chú: Để riêng topping".into()));
        assert_ne!(bill.escpos(),bytes);
        assert_eq!(db.receipts(&manager).unwrap().len(),1);
        assert_eq!(db.printer(&staff).unwrap(),None);
        assert!(db.set_printer(&staff,Some(endpoint("192.168.1.100","9100").unwrap())).is_err());
        assert!(db.set_printer(&accountant,None).is_err());
        let saved=endpoint("192.168.1.100","9100").unwrap();
        db.set_printer(&manager,Some(saved)).unwrap();
        assert_eq!(db.printer(&staff).unwrap(),Some(saved));
        db.set_printer(&manager,None).unwrap();
        assert_eq!(db.printer(&staff).unwrap(),None);
        assert!(endpoint("1.1.1.1","9100").is_err());
        assert!(endpoint("demo.test","9100").is_err());
        assert!(endpoint("192.168.1.100","0").is_err());
    }

    #[test]
    fn manual_job_reaches_tcp_printer_double_as_complete_58mm_raster() {
        let test_printer=TcpListener::bind("127.0.0.1:0").unwrap();
        let std::net::SocketAddr::V4(addr)=test_printer.local_addr().unwrap() else {panic!()};
        let job=Slip::quote(&[],"Phạm Hồng Đào",0,&Shop::default(),"19/12/2026 10:51:00").escpos();
        transmit(addr,&job).unwrap();
        let mut bytes=Vec::new();
        let tcp=test_printer.accept().unwrap().0;
        tcp.take(1024*1024).read_to_end(&mut bytes).unwrap();
        assert_eq!(job,bytes);
        assert_eq!(&bytes[..2],b"\x1b@");
        let mut pos=2;
        while pos<bytes.len()-3 {
            assert_eq!(&bytes[pos..pos+6],&[0x1d,0x76,0x30,0,48,0]);
            let row_count=u16::from_le_bytes([bytes[pos+6],bytes[pos+7]]) as usize;
            assert!((1..=192).contains(&row_count));
            pos+=8+STRIDE*row_count;
        }
        assert_eq!(&bytes[pos..],b"\n\n\n");
    }
}
