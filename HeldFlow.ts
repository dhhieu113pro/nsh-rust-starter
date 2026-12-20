import { expect, open } from "nsh/test";
type App=Awaited<ReturnType<typeof open>>;
export async function heldFlow(app:App,stage:(name:string)=>Promise<void>=async()=>{}) {
  const press=async(id:string)=>app.press(`id:${id}`);
  const pin=async(code:string)=>{for(const digit of code) await press(`pin-${digit}`);};
  const field=async(id:string,value:string)=>{await app.type(`id:${id}`,value);await app.submit(`id:${id}`);};
  const has=(s:string)=>expect(app.texts().some(t=>t.includes(s))).toBe(true);
  const lacks=(s:string)=>expect(app.texts().some(t=>t.includes(s))).toBe(false);
  const login=async(role:string,id:number,code:string)=>{await press(`role-${role}`);await press(`account-${id}`);await pin(code);};
  await field("manager-name","Quản lý");await pin("193527");await press("setup-submit");await pin("193527");await press("setup-submit");
  await press("manager-settings");await press("admin-accounts");await press("role-staff");await field("new-account-name","Lan");
  await pin("283624");await press("create-account");await pin("283624");await press("create-account");await press("logout");
  await login("staff",2,"283624");
  await press("options-CF02");await press("size-L");await press("sugar-30");await press("ice-100");
  await press("topping-0");await field("customer-note","Để riêng topping");await press("save-options");
  await app.press("role:button[Xem đơn]");await press("hold-cart");expect(app.texts()).not.toContain("Khách đổi ý");await app.clear("id:held-name");await field("held-name","Khách chờ bạn");
  await stage("01-hold");await press("confirm-hold");has("Đã giữ đơn #0001");
  await app.press("Doanh thu ca");has("Tổng thu: 0 ₫");await app.press("Bán hàng");
  await press("CF03");await press("held-list");has("Giỏ đang có đơn");lacks("Mở lại đơn");await stage("02-no-overwrite");
  await app.press("Bán hàng");await app.press("role:button[Xem đơn]");await app.press("Xác nhận đã nhận");has("Đã lưu đơn #0001");
  await app.press("Doanh thu ca");has("Tổng thu: 35.000 ₫");await stage("03-next-sale");
  await press("logout");await login("manager",1,"193527");await press("manager-pos");await press("held-list");has("Chưa có đơn giữ.");await press("manager-shortcut");await press("logout");
  await login("staff",2,"283624");await press("held-list");has("Khách chờ bạn");await stage("04-held-list");
  await press("resume-held-1");has("Đơn giữ #0001");has("Size L");has("Đường 30% · Đá 100%");has("Trân châu");has("Để riêng topping");
  await stage("05-restored");await press("hold-cart");has("Lưu đơn giữ");await press("confirm-hold");has("Đã giữ đơn #0001");
  await press("held-list");await press("resume-held-1");await app.press("Xác nhận đã nhận");has("Đã lưu đơn #0002");
  await app.press("Doanh thu ca");await press("order-details-2");await press("receipt-preview-2");has("Mã đơn #0002");has("Để riêng topping");await stage("06-receipt");await press("close-print-preview");await app.press("Bán hàng");
  await press("held-list");has("Chưa có đơn giữ.");await stage("07-cleared");
}
