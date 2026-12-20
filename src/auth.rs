use argon2::{password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString}, Argon2};
use rand_core::OsRng;
use rusqlite::{params, Connection, OptionalExtension};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role { Manager, Staff, Accountant }
impl Role {
    pub const ALL: [Self;3] = [Self::Manager,Self::Staff,Self::Accountant];
    pub fn label(self)->&'static str {match self {Self::Manager=>"Quản lý",Self::Staff=>"Nhân viên",Self::Accountant=>"Kế toán"}}
    pub fn key(self)->&'static str {match self {Self::Manager=>"manager",Self::Staff=>"staff",Self::Accountant=>"accountant"}}
    fn parse(r:&str)->rusqlite::Result<Self>{Self::ALL.into_iter().find(|v|v.key()==r).ok_or(rusqlite::Error::InvalidQuery)}
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Account {pub id:i64,pub name:String,pub role:Role}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Session(Account);
impl Session {
    pub fn role(&self)->Role {self.0.role}
    pub fn name(&self)->&str {&self.0.name}
    pub(crate) fn id(&self)->i64 {self.0.id}
}
pub const DENIED:&str="Tài khoản này không có quyền thực hiện.";

// Linked shops authenticate only through their owner's main database.
pub(crate) fn linked_session(db:&Connection)->Result<Session,String>{
    let name=db.query_row("SELECT name FROM local_accounts WHERE id=1 AND role='manager' AND pin_hash='linked-owner'",[],|r|r.get(0))
        .map_err(|_|DENIED.to_owned())?;
    Ok(Session(Account{id:1,name,role:Role::Manager}))
}

pub fn schema(db:&Connection)->Result<(),String>{
    db.execute_batch("CREATE TABLE IF NOT EXISTS local_accounts (
      id INTEGER PRIMARY KEY, name TEXT NOT NULL, role TEXT NOT NULL CHECK(role IN ('manager','staff','accountant')),
      pin_hash TEXT NOT NULL, failures INTEGER NOT NULL DEFAULT 0, until_epoch INTEGER NOT NULL DEFAULT 0,
      UNIQUE(role,name COLLATE NOCASE)
    );
    CREATE TABLE IF NOT EXISTS shifts (
      id INTEGER PRIMARY KEY, account_id INTEGER NOT NULL REFERENCES local_accounts(id),
      started_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, ended_at TEXT
    );
    CREATE UNIQUE INDEX IF NOT EXISTS shifts_one_active ON shifts(account_id) WHERE ended_at IS NULL;
    CREATE TABLE IF NOT EXISTS sale_attribution (
      order_id INTEGER PRIMARY KEY REFERENCES pos_sales(order_id),
      account_id INTEGER NOT NULL REFERENCES local_accounts(id), shift_id INTEGER NOT NULL REFERENCES shifts(id)
    );").map_err(|e|e.to_string())
}
pub fn accounts(db:&Connection)->Result<Vec<Account>,String>{
    let mut s=db.prepare("SELECT id,name,role FROM local_accounts ORDER BY id").map_err(|e|e.to_string())?;
    let rows=s.query_map([],|r|Ok(Account{id:r.get(0)?,name:r.get(1)?,role:Role::parse(&r.get::<_,String>(2)?)?})).map_err(|e|e.to_string())?;
    rows.collect::<Result<_,_>>().map_err(|e|e.to_string())
}
fn valid_pin(pin:&str)->bool {pin.len()==6 && pin.bytes().all(|b|b.is_ascii_digit())}
fn add(db:&Connection,name:&str,role:Role,pin:&str)->Result<Account,String>{
    let name=name.trim();
    if !(1..=60).contains(&name.chars().count()){return Err("Nhập tên từ 1 đến 60 ký tự.".into());}
    if !valid_pin(pin){return Err("PIN phải có đúng 6 chữ số.".into());}
    let encoded=Argon2::default().hash_password(pin.as_bytes(),&SaltString::generate(&mut OsRng)).map_err(|_|"Không lưu được mã PIN.")?.to_string();
    db.execute("INSERT INTO local_accounts(name,role,pin_hash) VALUES(?1,?2,?3)",params![name,role.key(),encoded])
      .map_err(|e|if e.sqlite_error_code()==Some(rusqlite::ErrorCode::ConstraintViolation){"Tên đã có trong vai trò này.".into()}else{e.to_string()})?;
    Ok(Account{id:db.last_insert_rowid(),name:name.to_owned(),role})
}
pub fn initialize(db:&mut Connection,name:&str,pin:&str)->Result<Session,String>{
    initialize_shop(db,name,pin,|_|Ok(()))
}
pub fn initialize_shop(db:&mut Connection,name:&str,pin:&str,setup:impl FnOnce(&Connection)->Result<(),String>)->Result<Session,String>{
    let tx=db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).map_err(|e|e.to_string())?;
    let count:i64=tx.query_row("SELECT count(*) FROM local_accounts",[],|r|r.get(0)).map_err(|e|e.to_string())?;
    if count!=0{return Err(DENIED.into());}
    let account=add(&tx,name,Role::Manager,pin)?;
    setup(&tx)?;
    tx.commit().map_err(|e|e.to_string())?;
    Ok(Session(account))
}
pub fn check(db:&Connection,session:&Session,allowed:&[Role])->Result<(),String>{
    if !allowed.contains(&session.role()){return Err(DENIED.into());}
    let role=db.query_row("SELECT role FROM local_accounts WHERE id=?1",[session.id()],|r|r.get::<_,String>(0)).optional().map_err(|e|e.to_string())?;
    if role.as_deref()!=Some(session.role().key()){return Err(DENIED.into());}
    Ok(())
}
pub fn create(db:&Connection,session:&Session,name:&str,role:Role,pin:&str)->Result<Account,String>{
    check(db,session,&[Role::Manager])?;
    if role==Role::Manager{return Err(DENIED.into());}
    add(db,name,role,pin)
}
pub fn login(db:&Connection,id:i64,role:Role,pin:&str)->Result<Session,String>{
    if !valid_pin(pin){return Err("Nhập đủ 6 chữ số.".into());}
    let row=db.query_row("SELECT name,pin_hash,failures,until_epoch,unixepoch('now') FROM local_accounts WHERE id=?1 AND role=?2",params![id,role.key()],
       |r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?,r.get::<_,i64>(3)?,r.get::<_,i64>(4)?))).optional().map_err(|e|e.to_string())?;
    let Some((name,encoded,failures,until,now))=row else{return Err("Không tìm thấy tài khoản.".into());};
    if until>now{return Err("Đã nhập sai nhiều lần. Thử lại sau 60 giây.".into());}
    let parsed=PasswordHash::new(&encoded).map_err(|_|"Không xác thực được tài khoản.")?;
    if Argon2::default().verify_password(pin.as_bytes(),&parsed).is_err(){
        let attempts=if until>0{1}else{failures+1}; let next=if attempts>=5{now+60}else{0};
        db.execute("UPDATE local_accounts SET failures=?1,until_epoch=?2 WHERE id=?3",params![attempts,next,id]).map_err(|e|e.to_string())?;
        return Err(if next>0{"Đã nhập sai nhiều lần. Thử lại sau 60 giây.".into()}else{"Mã PIN không đúng.".into()});
    }
    db.execute("UPDATE local_accounts SET failures=0,until_epoch=0 WHERE id=?1",[id]).map_err(|e|e.to_string())?;
    Ok(Session(Account{id,name,role}))
}
pub fn start_shift(db:&Connection,session:&Session)->Result<i64,String>{
    check(db,session,&[Role::Staff,Role::Manager])?;
    db.execute("INSERT INTO shifts(account_id) VALUES(?1) ON CONFLICT(account_id) WHERE ended_at IS NULL DO NOTHING",[session.id()]).map_err(|e|e.to_string())?;
    db.query_row("SELECT id FROM shifts WHERE account_id=?1 AND ended_at IS NULL",[session.id()],|r|r.get(0)).map_err(|e|e.to_string())
}
#[cfg(test)]
pub fn end_shift(db:&Connection,session:&Session)->Result<(),String>{
    check(db,session,&[Role::Staff,Role::Manager])?;
    db.execute("UPDATE shifts SET ended_at=CURRENT_TIMESTAMP WHERE account_id=?1 AND ended_at IS NULL",[session.id()]).map(|_|()).map_err(|e|e.to_string())
}
