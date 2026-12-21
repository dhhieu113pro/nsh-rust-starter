use crate::{
    auth::{self, Role, Session},
    orders::Orders,
    pos::{CartState, SalesCart},
};
use nsh_core::prelude::*;
use rand_core::RngCore;
use rusqlite::params;
use std::{collections::HashMap, path::PathBuf};
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editing_another_shops_devices_preserves_the_register() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("orders.sqlite3");
        let mut primary = Orders::open(Some(&file)).unwrap();
        let owner = crate::personal::create(&mut primary, "Mode", 1, "193527", None).unwrap();
        registry(&primary, &owner).unwrap();
        let a = "192.168.1.10:9100".parse().unwrap();
        let b = "192.168.2.11:9101".parse().unwrap();
        primary.set_wifi(&owner, "Fashion", "first").unwrap();
        primary.set_printer(&owner, Some(a)).unwrap();
        let (coffee, child) = add(&mut primary, &owner, "Coffee", 0, None).unwrap();
        let (third, other) = add(&mut primary, &owner, "Other", 12, None).unwrap();
        let mut cache = HashMap::from([(coffee, child)]);
        let read = |db: &Orders, s: &Session| Ok((db.wifi(s)?, db.printer(s)?));
        let blank = ((String::new(), String::new()), None);
        assert_eq!(
            with_settings(&primary, &owner, third, &other, &mut cache, coffee, read).unwrap(),
            blank
        );
        with_settings(
            &primary,
            &owner,
            third,
            &other,
            &mut cache,
            coffee,
            |db, s| {
                db.set_wifi(s, "Coffee guest", "second")?;
                db.set_printer(s, Some(b))
            },
        )
        .unwrap();
        assert_eq!(
            with_settings(&primary, &owner, third, &other, &mut cache, third, read).unwrap(),
            blank
        );
        assert_eq!(
            with_settings(&primary, &owner, third, &other, &mut cache, 0, read).unwrap(),
            (("Fashion".into(), "first".into()), Some(a))
        );
        assert!(with_settings(&primary, &owner, third, &other, &mut cache, -1, read).is_err());
        drop(cache);
        drop(primary);
        let primary = Orders::open(Some(&file)).unwrap();
        let owner = primary.login(owner.id(), Role::Manager, "193527").unwrap();
        let mut cache = HashMap::new();
        assert_eq!(
            with_settings(&primary, &owner, third, &other, &mut cache, coffee, read).unwrap(),
            (("Coffee guest".into(), "second".into()), Some(b))
        );
        with_settings(
            &primary,
            &owner,
            third,
            &other,
            &mut cache,
            coffee,
            |db, s| {
                db.set_wifi(s, "", "")?;
                db.set_printer(s, None)
            },
        )
        .unwrap();
        assert_eq!(
            read(&primary, &owner).unwrap(),
            (("Fashion".into(), "first".into()), Some(a))
        );
        assert_eq!(
            with_settings(&primary, &owner, third, &other, &mut cache, coffee, read).unwrap(),
            blank
        );
        assert_eq!(registry(&primary, &owner).unwrap(), 0);
    }

    #[test]
    fn shops_are_independent_after_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("orders.sqlite3");
        let mut primary = Orders::open(Some(&file)).unwrap();
        let (fashion, _) = crate::personal::demo("Mode", 1).unwrap();
        let owner =
            crate::personal::create(&mut primary, "Mode", 1, "193527", Some(&fashion)).unwrap();
        assert_eq!(registry(&primary, &owner).unwrap(), 0);
        let (coffee, _) = crate::personal::demo("Coffee", 0).unwrap();
        let (id, mut child) = add(&mut primary, &owner, "Coffee", 0, Some(&coffee)).unwrap();
        assert!(add(&mut primary, &owner, "Coffee", 1, None).is_err());
        let s = auth::linked_session(&child.0).unwrap();
        assert_eq!(login_shop_name(&primary, owner.id()), "Mode");
        let item = child.products(&s).unwrap().remove(0);
        assert_eq!(item.name, "Cà phê sữa đá");
        child
            .checkout_discounted(
                &s,
                &[crate::customize::CartLine {
                    item,
                    count: 1,
                    options: Default::default(),
                }],
                crate::orders::Payment::Transfer,
                None,
                None,
                crate::discount::Discount::None,
            )
            .unwrap();
        primary
            .0
            .execute(
                "INSERT INTO active_shop VALUES(?1,?2)",
                params![owner.id(), id],
            )
            .unwrap();
        drop(child);
        drop(primary);
        let primary = Orders::open(Some(&file)).unwrap();
        let owner = primary.login(owner.id(), Role::Manager, "193527").unwrap();
        assert_eq!(registry(&primary, &owner).unwrap(), id);
        assert_eq!(login_shop_name(&primary, owner.id()), "Coffee");
        assert_eq!(list(&primary, &owner).unwrap().len(), 2);
        assert_eq!(primary.products(&owner).unwrap()[0].name, "Áo thun");
        assert_eq!(
            crate::personal::revenue(&primary, &owner).unwrap()[0].net(),
            0
        );
        let child = open_linked(&primary, &owner, id).unwrap();
        assert_eq!(
            crate::personal::revenue(&child, &auth::linked_session(&child.0).unwrap()).unwrap()[0]
                .net(),
            29000
        );
        assert!(open_linked(&primary, &owner, id + 1).is_err());
    }
}
fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

pub struct Entry {
    pub id: i64,
    pub name: String,
    pub industry: String,
}
fn path(primary: &Orders, id: i64) -> Option<PathBuf> {
    primary
        .0
        .path()
        .filter(|s| !s.is_empty() && *s != ":memory:")
        .map(|p| PathBuf::from(p).with_file_name(format!("shop-{id}.sqlite3")))
}
fn registry(db: &Orders, s: &Session) -> Result<i64, String> {
    auth::check(&db.0, s, &[Role::Manager])?;
    db.0.execute_batch("CREATE TABLE IF NOT EXISTS linked_shops(
        id INTEGER PRIMARY KEY CHECK(id>0),owner INTEGER NOT NULL REFERENCES local_accounts(id),
        name TEXT NOT NULL,industry TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS active_shop(owner INTEGER PRIMARY KEY REFERENCES local_accounts(id), shop INTEGER NOT NULL);").map_err(err)?;
    db.0.query_row(
        "SELECT COALESCE((SELECT shop FROM active_shop WHERE owner=?),0)",
        [s.id()],
        |r| r.get(0),
    )
    .map_err(err)
}
// Existing installations may not have a linked-shop registry until first login.
pub fn login_shop_name(db: &Orders, owner: i64) -> String {
    db.0.query_row(
        "SELECT l.name FROM active_shop a JOIN linked_shops l
         ON a.shop=l.id AND a.owner=l.owner WHERE a.owner=?1",
        [owner],
        |r| r.get(0),
    )
    .unwrap_or_else(|_| Orders::read_shop(&db.0).unwrap_or_default().name)
}

fn list(db: &Orders, s: &Session) -> Result<Vec<Entry>, String> {
    auth::check(&db.0, s, &[Role::Manager])?;
    let industry =
        db.0.query_row("SELECT industry FROM personal_shop WHERE id=1", [], |r| {
            r.get(0)
        })
        .unwrap_or_else(|_| "Cửa hàng chính".to_string());
    let mut entries = vec![Entry {
        id: 0,
        name: db.shop(s)?.name,
        industry,
    }];
    let mut stmt =
        db.0.prepare("SELECT id,name,industry FROM linked_shops WHERE owner=? ORDER BY name")
            .map_err(err)?;
    for row in stmt
        .query_map([s.id()], |r| {
            Ok(Entry {
                id: r.get(0)?,
                name: r.get(1)?,
                industry: r.get(2)?,
            })
        })
        .map_err(err)?
    {
        entries.push(row.map_err(err)?);
    }
    Ok(entries)
}
fn add(
    primary: &mut Orders,
    s: &Session,
    name: &str,
    industry: usize,
    trial: Option<&Orders>,
) -> Result<(i64, Orders), String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 60 || name.chars().any(char::is_control) {
        return Err("Nhập tên cửa hàng hợp lệ.".into());
    }
    if list(primary, s)?
        .iter()
        .any(|e| e.name.trim().to_lowercase() == name.to_lowercase())
    {
        return Err("Tên cửa hàng đã có. Hãy chọn tên khác.".into());
    }
    let title = crate::personal::INDUSTRIES
        .get(industry)
        .ok_or("Chọn ngành hàng.")?
        .0;
    let id = (rand_core::OsRng.next_u64() >> 1).max(1) as i64;
    let file = path(primary, id);
    if let Some(p) = file.as_ref() {
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(p)
            .map_err(|e| e.to_string())?;
    }
    let mut child = Orders::open(file.as_deref())?;
    let tx = child.0.transaction().map_err(err)?;
    tx.execute(
        "INSERT INTO local_accounts(id,name,role,pin_hash) VALUES(1,?1,'manager','linked-owner')",
        [name],
    )
    .map_err(err)?;
    crate::personal::setup(&tx, name, industry, trial)?;
    tx.commit().map_err(err)?;
    #[cfg(target_arch="wasm32")]
    if crate::browser_storage::identity(primary).is_some(){crate::browser_storage::mark(&child,&id.to_string())?;}
    primary
        .0
        .execute(
            "INSERT INTO linked_shops VALUES(?1,?2,?3,?4)",
            params![id, s.id(), name, title],
        )
        .map_err(err)?;
    #[cfg(target_arch="wasm32")]
    if crate::browser_storage::identity(primary).is_some(){crate::browser_storage::checkpoint(&[primary,&child])?;}
    Ok((id, child))
}
fn open_linked(primary: &Orders, s: &Session, id: i64) -> Result<Orders, String> {
    if id <= 0 || !list(primary, s)?.iter().any(|e| e.id == id) {
        return Err(auth::DENIED.into());
    }
    #[cfg(target_arch="wasm32")]
    if crate::browser_storage::identity(primary).is_some(){
        let child=crate::browser_storage::open_shop(id)?;
        auth::linked_session(&child.0)?;
        return Ok(child);
    }
    let file = path(primary, id)
        .filter(|p| p.is_file())
        .ok_or("Không tìm thấy dữ liệu cửa hàng trên máy.")?;
    let child = Orders::open(Some(&file))?;
    auth::linked_session(&child.0)?;
    Ok(child)
}

// Resolve the selected shop on every operation. Never swap the live register
// or fall back to it when the requested shop cannot be opened.
fn with_settings<T>(
    primary: &Orders,
    owner: &Session,
    active: i64,
    slot: &Orders,
    cache: &mut HashMap<i64, Orders>,
    id: i64,
    op: impl FnOnce(&Orders, &Session) -> Result<T, String>,
) -> Result<T, String> {
    if !list(primary, owner)?.iter().any(|e| e.id == id) {
        return Err(auth::DENIED.into());
    }
    if id == 0 {
        return op(primary, owner);
    }
    let db = if id == active {
        slot
    } else {
        match cache.entry(id) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(open_linked(primary, owner, id)?)
            }
        }
    };
    op(db, &auth::linked_session(&db.0)?)
}

#[derive(Clone, Copy)]
pub enum ShopSettings {
    Demo(Stored<Orders>, Stored<Session>),
    Shop(Hub, i64),
}

impl ShopSettings {
    pub fn write<T>(self,op:impl FnOnce(&Orders,&Session)->Result<T,String>)->Result<T,String>{
        self.with(|db,session|{
            #[cfg(target_arch="wasm32")]
            let before=db.0.total_changes();
            let result=op(db,session);
            #[cfg(target_arch="wasm32")]
            {crate::browser_storage::finish(db,before,result)}
            #[cfg(not(target_arch="wasm32"))]
            {result}
        })
    }

    pub fn with<T>(
        self,
        op: impl FnOnce(&Orders, &Session) -> Result<T, String>,
    ) -> Result<T, String> {
        match self {
            Self::Demo(db, session) => db.with(|d| op(d, &session.get())),
            Self::Shop(hub, id) => hub.main.with(|main| {
                hub.slot.with(|slot| {
                    hub.cache.with(|cache| {
                        with_settings(
                            main,
                            &hub.owner.get(),
                            hub.active.get_untracked(),
                            slot,
                            cache,
                            id,
                            op,
                        )
                    })
                })
            }),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Hub {
    pub main: Stored<Orders>,
    pub owner: Stored<Session>,
    pub active: Signal<i64>,
    slot: Stored<Orders>,
    cache: Stored<HashMap<i64, Orders>>,
    carts: Stored<HashMap<i64, CartState>>,
    pub error: Signal<String>,
}
impl Hub {
    pub fn new(
        main: Stored<Orders>,
        owner: Session,
        cache: Stored<HashMap<i64, Orders>>,
    ) -> Result<Self, String> {
        let last = main.with(|d| registry(d, &owner))?;
        let hub = Self {
            main,
            owner: stored(owner),
            active: signal(0),
            slot: stored(Orders::open(None)?),
            cache,
            carts: stored(HashMap::new()),
            error: signal(String::new()),
        };
        if last != 0 {
            if let Err(e) = hub.activate(last) {
                hub.error.set(e);
            }
        }
        Ok(hub)
    }
    pub fn entries(self) -> Result<Vec<Entry>, String> {
        let mut entries = self.main.with(|d| list(d, &self.owner.get()))?;
        let id = self.active.get_untracked();
        if id != 0 {
            let name = self.slot.with(|d| Orders::read_shop(&d.0))?.name;
            if let Some(entry) = entries.iter_mut().find(|e| e.id == id && e.name != name) {
                self.main
                    .with(|d| {
                        crate::durable_write(d,|d|d.0.execute(
                            "UPDATE linked_shops SET name=?1 WHERE id=?2 AND owner=?3",
                            params![name, id, self.owner.get().id()],
                        ).map_err(err))
                    })?;
                entry.name = name;
            }
        }
        Ok(entries)
    }
    pub fn shop(self) -> Result<(Stored<Orders>, Session), String> {
        if self.active.get() == 0 {
            Ok((self.main, self.owner.get()))
        } else {
            Ok((self.slot, self.slot.with(|d| auth::linked_session(&d.0))?))
        }
    }
    fn activate(self, id: i64) -> Result<(), String> {
        let previous = self.active.get_untracked();
        if previous == id {
            return Ok(());
        }
        let owner = self.owner.get();
        if !self
            .main
            .with(|d| list(d, &owner))?
            .iter()
            .any(|e| e.id == id)
        {
            return Err(auth::DENIED.into());
        }
        if id != 0 && !self.cache.with(|c| c.contains_key(&id)) {
            let next = self.main.with(|d| open_linked(d, &owner, id))?;
            self.cache.with(|c| c.insert(id, next));
        }
        self.main.with(|d|crate::durable_write(d,|d|d.0.execute("INSERT INTO active_shop VALUES(?1,?2) ON CONFLICT(owner) DO UPDATE SET shop=excluded.shop",params![owner.id(),id]).map_err(err)))?;
        self.slot.with(|slot| {
            self.cache.with(|c| {
                // The inactive slot is a spare in-memory connection while the primary is open.
                let next = c.remove(&id).expect("destination prepared");
                c.insert(previous, std::mem::replace(slot, next));
            })
        });
        self.error.set(String::new());
        self.active.set(id);
        Ok(())
    }
    pub fn switch(self, id: i64, cart: SalesCart) -> Result<(), String> {
        let (db, session) = self.shop()?;
        self.entries()?;
        let old = self.active.get_untracked();
        if old == id {
            return Ok(());
        }
        self.carts.with(|c| c.insert(old, cart.snapshot()));
        cart.clear_for(db, &session);
        self.activate(id)
    }
    pub fn create(
        self,
        name: &str,
        industry: usize,
        trial: Option<&Orders>,
        cart: SalesCart,
    ) -> Result<(), String> {
        self.entries()?;
        let (id, db) = self
            .main
            .with(|d| add(d, &self.owner.get(), name, industry, trial))?;
        self.cache.with(|c| c.insert(id, db));
        self.switch(id, cart)
    }
    pub fn restore(self, cart: SalesCart) {
        if let Some(snapshot) = self.carts.with(|c| c.remove(&self.active.get_untracked())) {
            cart.restore(snapshot);
        }
    }
    pub fn leave(self) {
        let id = self.active.get_untracked();
        let _ = self.entries();
        if id != 0 {
            self.slot.with(|slot| {
                self.cache.with(|c| {
                    if let Some(spare) = c.remove(&0) {
                        c.insert(id, std::mem::replace(slot, spare));
                    }
                })
            });
        }
    }
}
