import { expect, open } from "nsh/test";
type App = Awaited<ReturnType<typeof open>>;
export async function catalogFlow(app:App, stage:(name:string)=>Promise<void>=async()=>{}) {
  const press=async(id:string)=>app.press(`id:${id}`);
  const pin=async(value:string)=>{for(const digit of value) await press(`pin-${digit}`);};
  const field=async(id:string,value:string)=>{await app.type(`id:${id}`,value); await app.submit(`id:${id}`);};
  const has=(s:string)=>expect(app.texts().some(t=>t.includes(s))).toBe(true);
  const lacks=(s:string)=>expect(app.texts().some(t=>t.includes(s))).toBe(false);
  const login=async(role:string,id:number,code:string)=>{await press(`role-${role}`);await press(`account-${id}`);await pin(code);};
  await field("manager-name","Quan Ly");await pin("193527");await press("setup-submit");await pin("193527");await press("setup-submit");
  await press("manager-catalog");has("Danh mục");await stage("01-catalog");
  await press("catalog-toppings");await press("topping-new");await field("topping-name","Thạch lá dứa");await field("topping-price","6");await press("topping-save");has("Đã lưu topping.");await stage("02-toppings");
  await press("catalog-items");await press("item-new");
  await field("item-code","TR99");await field("item-name","Trà sen thử");await press("item-group-1");
  await field("item-s","24");await field("item-m","29");await field("item-l","35");
  await press("item-assign-4");await press("item-preview");has("Xem trước tại quầy");has("Thạch lá dứa");await stage("03-preview");
  await press("item-preview-back");await press("item-save");has("Đã lưu món.");
  await field("catalog-search","tra sen thu");has("Trà sen thử");await press("item-edit-TR99");
  await app.clear("id:item-name");await field("item-name","Trà sen lá dứa");await app.clear("id:item-l");await field("item-l","37");
  await press("item-save");has("Trà sen lá dứa");await stage("04-edited");
  await press("manager-home");await press("manager-settings");await press("admin-accounts");await press("role-staff");await field("new-account-name","Lan");await pin("283624");await press("create-account");await pin("283624");await press("create-account");await press("logout");

  await login("staff",2,"283624");lacks("Quản lý thực đơn");
  await field("menu-search","TR99");await press("options-TR99");has("Thạch lá dứa");await press("size-L");await press("topping-4");
  has("43.000 ₫");await stage("05-staff-options");await press("save-options");await app.press("role:button[Xem đơn]");await app.press("Xác nhận đã nhận");
  await app.press("Doanh thu ca");await press("order-details-1");await press("receipt-preview-1");has("Trà sen lá dứa");has("Thạch lá dứa");has("43.000 ₫");await stage("06-paid-bill");await press("close-print-preview");await press("logout");

  await login("manager",1,"193527");await press("manager-catalog");await press("catalog-toppings");await press("topping-edit-4");
  await app.clear("id:topping-price");await field("topping-price","8");await press("topping-active");await press("topping-save");has("+8.000 ₫");has("Tạm ngừng");
  await press("manager-home");await press("logout");await login("staff",2,"283624");await field("menu-search","TR99");await press("options-TR99");lacks("Thạch lá dứa");await stage("07-hidden-topping");await app.press("Hủy");await press("logout");
  await login("manager",1,"193527");await press("manager-catalog");await field("catalog-search","TR99");await press("item-edit-TR99");await press("item-active");await press("item-save");await press("manager-home");await press("logout");
  await login("staff",2,"283624");await field("menu-search","TR99");has("Không tìm thấy món.");await app.press("Doanh thu ca");has("Tổng thu: 43.000 ₫");await press("order-details-1");has("Thạch lá dứa");has("Trà sen lá dứa");await stage("08-original-receipt");
}
