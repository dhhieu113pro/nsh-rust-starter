import { expect, open } from "nsh/test";
type App = Awaited<ReturnType<typeof open>>;
export async function operationsFlow(app:App, stage:(name:string)=>Promise<void>=async()=>{}) {
  const press=async(id:string)=>app.press(`id:${id}`);
  const pin=async(v:string)=>{for(const digit of v) await press(`pin-${digit}`);};
  const field=async(id:string,v:string)=>{await app.type(`id:${id}`,v);await app.submit(`id:${id}`);};
  const has=(s:string)=>expect(app.texts().some(t=>t.includes(s))).toBe(true);
  const lacks=(s:string)=>expect(app.texts().some(t=>t.includes(s))).toBe(false);
  const login=async(role:string,id:number,code:string)=>{
    await press(`role-${role}`);await press(`account-${id}`);await pin(code);await press("login-submit");
  };
  const create=async(role:string,name:string,code:string)=>{
    await press(`role-${role}`);await field("new-account-name",name);
    await pin(code);await press("create-account");await pin(code);await press("create-account");has(`Đã tạo ${name}`);
  };
  const checkout=async()=>{await press("CF03");await app.press("role:button[Thanh toán]");};
  await field("manager-name","Quinn");await pin("193527");await press("login-submit");await pin("193527");await press("login-submit");
  await press("admin-accounts");await create("staff","Lan","283624");await create("accountant","Minh","538271");await press("logout");
  await login("staff",2,"283624");
  await checkout();await press("void-cart");await press("confirm-void");has("Nhập lý do");
  await field("void-reason","Khách đổi ý");await press("confirm-void");has("Đã hủy đơn tạm");
  await app.press("Doanh thu ca");has("Tổng thu: 0 ₫");has("Khách đổi ý");await stage("01-void");
  await app.press("Bán hàng");
  await checkout();await field("cash-tendered","30000");await app.press("Xác nhận đã nhận");has("Tiền khách đưa chưa đủ");
  await app.clear("id:cash-tendered");await field("cash-tendered","50000");has("Tiền thối: 15.000 ₫");await stage("02-change");
  await app.press("Xác nhận đã nhận");has("Đã lưu đơn #0001");
  await press("open-paid-bill");has("Khách đưa: 50.000 ₫");has("Tiền thối: 15.000 ₫");await press("close-print-preview");
  await checkout();await app.press("Chuyển khoản / QR");await app.press("Xác nhận đã nhận");has("Đã lưu đơn #0002");
  await app.press("Doanh thu ca");lacks("Hoàn toàn bộ");
  await press("end-shift");await press("confirm-end-shift");has("Nhập số tiền");
  await app.clear("id:cash-opening");await field("cash-opening","100000");await field("cash-counted","134000");
  has("Dự kiến: 135.000 ₫");has("Chênh lệch: -1.000 ₫");await stage("03-count");
  await press("confirm-end-shift");has("Đã kết ca");has("Tổng thu: 0 ₫");await press("logout");
  await login("manager",1,"193527");await press("manager-report");
  await press("refund-1");await press("confirm-refund");has("Nhập lý do");
  await field("refund-reason","Khách trả lại món");await press("confirm-refund");has("Thu ròng: 35.000 ₫");has("Khách trả lại món");
  await stage("04-refund");
  await press("refund-2");has("App không tự chuyển khoản");await field("refund-reason","Đã chuyển trả");await press("confirm-refund");
  lacks("Hoàn toàn bộ");has("Thu ròng: 0 ₫");
  await press("end-shift");await app.clear("id:cash-opening");await field("cash-opening","100000");await field("cash-counted","65000");
  has("Dự kiến: 65.000 ₫");has("Chênh lệch: 0 ₫");await press("confirm-end-shift");await stage("05-refund-drawer");
  await press("logout");await login("accountant",3,"538271");
  has("Thu ròng: 0 ₫");has("Khách đổi ý");has("Chênh lệch: -1.000 ₫");has("Chênh lệch: 0 ₫");lacks("Hoàn toàn bộ");lacks("Kết ca");
  await stage("06-accountant");
}
