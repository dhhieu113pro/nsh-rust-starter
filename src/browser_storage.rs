// Browser persistence adapter for the shared register. The old demo's
// IndexedDB and SQLite snapshot keys are never read, overwritten or removed.
use crate::{auth::Role, orders::Orders};
use base64::{Engine, engine::general_purpose::STANDARD};
use js_sys::{Array, Function, Reflect};
use nsh_core::prelude::*;
use rusqlite::{MAIN_DB, ffi, serialize::OwnedData};
use serde::{Deserialize, Serialize};
use std::{cell::Cell, collections::BTreeMap, ptr::NonNull};
use wasm_bindgen::{JsCast, JsValue};

const KEY: &str = "vie-pos:nsh:owner:v1";
const RESTORE: &str = "vie-pos:nsh:owner:restore";
const MAX_FILE: usize = 3 * 1024 * 1024;
const APP_ID: i64 = 0x56494550;
const UNAVAILABLE: &str = "Không lưu được trên trình duyệt. Bản đã lưu trước đó không bị ghi đè. Tải lại để mở lại bản đã lưu.";
const CORRUPT: &str = "Không đọc được dữ liệu Vie POS đã lưu. Dữ liệu cũ chưa bị thay thế.";

thread_local! { static FAULT: Cell<Option<Signal<Option<String>>>> = const { Cell::new(None) }; }

#[derive(Serialize, Deserialize)]
struct Backup {
    format: u8,
    stores: BTreeMap<String, String>,
}
impl Default for Backup {
    fn default() -> Self { Self {format:1,stores:BTreeMap::new()} }
}

fn prop(o:&JsValue,k:&str)->Result<JsValue,JsValue>{Reflect::get(o,&k.into())}
fn method(o:&JsValue,k:&str)->Result<Function,JsValue>{prop(o,k)?.dyn_into()}
fn store(kind:&str)->Result<JsValue,String>{
    prop(&js_sys::global(),kind).ok().filter(|o|o.is_object()).ok_or_else(||UNAVAILABLE.into())
}
fn read(o:&JsValue,k:&str)->Result<Option<String>,String>{
    let v=method(o,"getItem").and_then(|f|f.call1(o,&k.into())).map_err(|_|UNAVAILABLE)?;
    if v.is_null(){Ok(None)}else{v.as_string().map(Some).ok_or_else(||CORRUPT.into())}
}
pub fn call_ui(name:&str,args:&[JsValue])->Result<(),String>{
    let global=js_sys::global();
    method(&global,name).and_then(|f|f.apply(&global,&args.iter().cloned().collect::<Array>()))
        .map(|_|()).map_err(|_|"Trình duyệt không thực hiện được thao tác.".into())
}
fn parse(raw:&str)->Result<Backup,String>{
    if raw.len()>MAX_FILE{return Err(CORRUPT.into());}
    let backup:Backup=serde_json::from_str(raw).map_err(|_|CORRUPT)?;
    if backup.format!=1 || !backup.stores.contains_key("owner"){return Err(CORRUPT.into());}
    Ok(backup)
}

pub fn mark(db:&Orders,scope:&str)->Result<(),String>{
    db.0.pragma_update(None,"application_id",APP_ID).map_err(|e|e.to_string())?;
    db.0.execute_batch("CREATE TABLE IF NOT EXISTS vie_browser_identity(scope TEXT NOT NULL);")
        .map_err(|e|e.to_string())?;
    db.0.execute("INSERT INTO vie_browser_identity VALUES(?1)",[scope]).map_err(|e|e.to_string())?;
    Ok(())
}
pub fn identity(db:&Orders)->Option<String>{
    db.0.query_row("SELECT scope FROM vie_browser_identity",[],|r|r.get(0)).ok()
}
fn decode(scope:&str,encoded:&str)->Result<Orders,String>{
    let image=STANDARD.decode(encoded).map_err(|_|CORRUPT)?;
    if image.len()>MAX_FILE || !image.starts_with(b"SQLite format 3\0"){return Err(CORRUPT.into());}
    let mut db=Orders::open(None)?;
    db.0.deserialize_read_exact(MAIN_DB,image.as_slice(),image.len(),false).map_err(|_|CORRUPT)?;
    db.0.pragma_update(None,"trusted_schema",false).map_err(|_|CORRUPT)?;
    let id:i64=db.0.pragma_query_value(None,"application_id",|r|r.get(0)).map_err(|_|CORRUPT)?;
    let check:String=db.0.query_row("PRAGMA quick_check(1)",[],|r|r.get(0)).map_err(|_|CORRUPT)?;
    if id!=APP_ID || check!="ok" || identity(&db).as_deref()!=Some(scope) ||
        !db.accounts().map_err(|_|CORRUPT)?.iter().any(|a|a.role==Role::Manager){
        return Err(CORRUPT.into());
    }
    db.0.execute("DELETE FROM pos_active_carts",[]).map_err(|_|CORRUPT)?;
    Ok(db)
}
pub fn open_shop(id:i64)->Result<Orders,String>{
    let raw=read(&store("localStorage")?,KEY)?.ok_or(CORRUPT)?;
    let backup=parse(&raw)?;
    let scope=id.to_string();
    decode(&scope,backup.stores.get(&scope).ok_or(CORRUPT)?)
}

fn open()->Result<Orders,String>{
    let storage=store("localStorage")?;
    if let Some(raw)=read(&storage,KEY)?{
        return decode("owner",parse(&raw)?.stores.get("owner").ok_or(CORRUPT)?);
    }
    let staging=store("sessionStorage")?;
    if let Some(raw)=read(&staging,RESTORE)?{
        method(&staging,"removeItem").and_then(|f|f.call1(&staging,&RESTORE.into())).map_err(|_|UNAVAILABLE)?;
        let backup=parse(&raw)?;
        let db=decode("owner",backup.stores.get("owner").ok_or(CORRUPT)?)?;
        let registry=db.0.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='linked_shops')",[],|r|r.get::<_,bool>(0))
            .map_err(|_|CORRUPT)?;
        let mut expected=std::collections::BTreeSet::from(["owner".to_owned()]);
        if registry {
            let mut q=db.0.prepare("SELECT id FROM linked_shops").map_err(|_|CORRUPT)?;
            let ids=q.query_map([],|r|r.get::<_,i64>(0)).map_err(|_|CORRUPT)?;
            for id in ids {
                let scope=id.map_err(|_|CORRUPT)?.to_string();
                let child=decode(&scope,backup.stores.get(&scope).ok_or(CORRUPT)?)?;
                crate::auth::linked_session(&child.0).map_err(|_|CORRUPT)?;
                expected.insert(scope);
            }
        }
        if !backup.stores.keys().eq(expected.iter()){return Err(CORRUPT.into());}
        store_bundle(&storage,&backup)?;
        return Ok(db);
    }
    let db=Orders::open(None)?;
    mark(&db,"owner")?;
    Ok(db)
}

fn snapshot(db:&Orders)->Result<String,String>{
    if !db.0.is_autocommit(){return Err(UNAVAILABLE.into());}
    let mut len=0i64;
    // Flags=0 returns a SQLite-owned allocation. OwnedData frees it.
    let raw=unsafe{ffi::sqlite3_serialize(db.0.handle(),c"main".as_ptr(),&mut len,0)};
    let ptr=NonNull::new(raw).ok_or(UNAVAILABLE)?;
    let size=usize::try_from(len).unwrap_or_default();
    let image=unsafe{OwnedData::from_raw_nonnull(ptr,size)};
    if size==0 || size>MAX_FILE{return Err(UNAVAILABLE.into());}
    Ok(STANDARD.encode(&*image))
}
fn store_bundle(storage:&JsValue,b:&Backup)->Result<(),String>{
    let json=serde_json::to_string(b).map_err(|_|UNAVAILABLE)?;
    if json.len()>MAX_FILE{return Err(UNAVAILABLE.into());}
    // A single atomic write commits both the owner registry and shop DB
    // when creating a shop. An error never replaces the previous bundle.
    method(storage,"setItem").and_then(|f|f.call2(storage,&KEY.into(),&json.into())).map_err(|_|UNAVAILABLE)?;
    Ok(())
}
pub fn checkpoint(databases:&[&Orders])->Result<(),String>{
    let result=(||{
        let storage=store("localStorage")?;
        let mut b=match read(&storage,KEY)?{Some(raw)=>parse(&raw)?,None=>Backup::default()};
        for db in databases{
            let scope=identity(db).ok_or(CORRUPT)?;
            b.stores.insert(scope,snapshot(db)?);
        }
        store_bundle(&storage,&b)
    })();
    if let Err(error)=&result {
        FAULT.with(|f|if let Some(state)=f.get(){state.set(Some(error.clone()));});
    }
    result
}
pub fn finish<T>(db:&Orders,before:u64,result:Result<T,String>)->Result<T,String>{
    if identity(db).is_some() && db.0.total_changes()!=before && !db.accounts()?.is_empty(){
        checkpoint(&[db])?;
    }
    result
}
pub fn write<T>(db:&mut Orders,op:impl FnOnce(&mut Orders)->Result<T,String>)->Result<T,String>{
    if FAULT.with(|f|f.get().is_some_and(|s|s.get_untracked().is_some())){return Err(UNAVAILABLE.into());}
    let before=db.0.total_changes();
    let result=op(db);
    finish(db,before,result)
}
pub fn mount()->AnyElement{
    if prop(&js_sys::global(),"__viePosWriter").ok().and_then(|v|v.as_bool())!=Some(true){
        return banner(UNAVAILABLE.into());
    }
    let fault=signal(None::<String>);
    FAULT.with(|f|f.set(Some(fault)));
    dynamic(move||if let Some(message)=fault.get(){banner(message)}else{
        match open(){Ok(db)=>crate::portal::root(stored(db)),Err(e)=>banner(e)}
    }).into_element()
}
fn banner(message:String)->AnyElement{view().p(px(18.)).child(text(message)).into_element()}
