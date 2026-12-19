import { expect, open } from "nsh/test";
type App = Awaited<ReturnType<typeof open>>;
type Stage = (name:string) => Promise<void>;

export async function roleFlow(app:App, stage:Stage=async()=>{}) {
  const press=async(id:string)=>app.press(`id:${id}`);
  const pin=async(value:string)=>{for(const digit of value) await press(`pin-${digit}`);};
  const label=async(id:string,value:string)=>{await app.type(`id:${id}`,value);await app.submit(`id:${id}`);};
  const login=async(role:string,id:number,code:string)=>{
    await press(`role-${role}`);
    await press(`account-${id}`);
    await pin(code);await press("login-submit");
  };
  const create=async(role:string,name:string,code:string)=>{
    await press(`role-${role}`);await label("new-account-name",name);
    await pin(code);await press("create-account");await pin(code);await press("create-account");
    expect(app.texts()).toContain(`Đã tạo ${name}`);
  };
  const sale=async(transfer:boolean)=>{
    if(transfer){await press("CF02");}
    await press("CF03");
    expect(app.texts()).toContain(transfer?"74.000 ₫":"35.000 ₫");
    await app.press("role:button[Thanh toán]");
    if(transfer){await app.press("Chuyển khoản / QR");}
    await stage(transfer?"04-transfer":"06-cash");
    await app.press("Xác nhận đã nhận");
    expect(app.texts().some(l=>l.startsWith("Đã lưu đơn #"))).toBe(true);
    await app.press("Doanh thu ca");
    expect(app.texts()).toContain(transfer?"Tổng thu: 74.000 ₫":"Tổng thu: 35.000 ₫");
  };

  await label("manager-name","Quan Ly");await pin("193527");await press("login-submit");
  await pin("193527");await press("login-submit");
  expect(app.texts()).toContain("Quản lý · Quan Ly");
  await stage("01-manager-home");
  await press("manager-pos");
  expect(app.texts()).toContain("Cà phê sữa đá");
  await app.press("role:button[Quản lý]");
  await press("admin-accounts");
  await create("staff","Lan","283624"); await create("staff","Bao","372819"); await create("accountant","Minh","538271");
  expect(app.texts()).toContain("Minh · Kế toán");
  await stage("02-accounts");
  await press("logout");

  await press("role-manager");await pin("283624");await press("login-submit");
  expect(app.texts()).toContain("Mã PIN không đúng.");
  await stage("03-denied-pin");
  await login("staff",2,"283624");await sale(true);
  expect(app.texts()).not.toContain("Quản lý tài khoản");
  await stage("05-staff-a");
  await press("logout");

  await login("staff",3,"372819");await sale(false);
  expect(app.texts()).not.toContain("Tổng thu: 109.000 ₫");
  expect(app.texts()).not.toContain("#0001 · 74.000 ₫");
  await stage("07-staff-b");
  await press("logout");

  await login("staff",2,"283624");await app.press("Doanh thu ca");
  expect(app.texts()).toContain("Tổng thu: 74.000 ₫");
  expect(app.texts()).not.toContain("#0002 · 35.000 ₫");
  await press("end-shift");
  expect(app.texts()).toContain("Tổng thu: 0 ₫");
  await stage("07b-closed-shift");
  await press("logout");

  await login("accountant",4,"538271");
  expect(app.texts()).toContain("Kế toán · Minh");
  expect(app.texts()).toContain("Tổng thu: 109.000 ₫");
  expect(app.texts()).toContain("Tiền mặt: 35.000 ₫");
  expect(app.texts()).toContain("Chuyển khoản: 74.000 ₫");
  expect(app.texts()).not.toContain("Thanh toán");
  expect(app.texts()).not.toContain("Kết ca");
  expect(app.texts()).not.toContain("Quản lý tài khoản");
  await stage("08-accountant-readonly");
  await press("logout");

  await login("manager",1,"193527");await press("manager-report");
  expect(app.texts()).toContain("Tổng thu: 109.000 ₫");
  await stage("09-manager-reconcile");
}
