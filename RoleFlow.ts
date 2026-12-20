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
    await pin(code);
  };
  const create=async(role:string,name:string,code:string)=>{
    await press(`role-${role}`);await label("new-account-name",name);
    await pin(code);await press("create-account");await pin(code);await press("create-account");
    expect(app.texts()).toContain(`Đã tạo ${name}`);
  };
  const sale=async(transfer:boolean)=>{
    const has=(part:string)=>expect(app.texts().some(t=>t.includes(part))).toBe(true);
    if(transfer){
      await press("CF02");
      await press("options-CF02");
      await press("size-L");await press("sugar-30");await press("ice-100");
      await press("topping-0");
      await label("customer-note","Để riêng topping");
      await stage("03b-drink-options");
      await press("save-options");
      await app.press("Món ăn");
      await press("options-FD01");
      expect(app.texts()).not.toContain("Đường");
      expect(app.texts()).not.toContain("Đá");
      await press("topping-3");
      await label("customer-note","Không thêm hành");
      await stage("03c-food-options");
      await press("save-options");
    } else {
      await press("image-add-CF03");has("1 món · Tại quầy");await press("CF03");
      has("2 món · Tại quầy");
      await press("decrease-CF03");
      has("1 món · Tại quầy");expect(app.texts()).toContain("35.000 ₫");
      await press("decrease-CF03");
      has("0 món · Tại quầy");
      await press("CF03");
    }
    expect(app.texts()).toContain(transfer?"123.000 ₫":"35.000 ₫");
    await app.press("role:button[Xem đơn]");
    if(transfer){
      has("Size M · Đường 50% · Đá 50%");
      has("Size L · Đường 30% · Đá 100%");
      has("Trân châu");
      has("Ghi chú: Để riêng topping");
      has("Thêm trứng");
      await press("edit-line-1");
      await app.clear("id:customer-note");
      await label("customer-note","Topping riêng cho khách");
      await press("save-options");
      has("Ghi chú: Topping riêng cho khách");
    }
    if(transfer){
      await press("open-prebill");
      has("CHƯA THANH TOÁN");
      has("TỔNG:");has("123.000 ₫");
      expect(app.texts()).not.toContain("Mã đơn #0001");
      has("Quán Trà Mây");has("ĐT: 0000000000");has("Ngày giờ:");has("Nhân viên: Lan");
      expect(app.texts()).not.toContain("Đã in mô phỏng phiếu tạm tính.");
      await stage("03d-prebill-preview");
      await press("direct-prebill");
      await app.waitFor("text:Đã in mô phỏng phiếu tạm tính.");
      expect(app.texts()).not.toContain("Xem trước · 58 mm");
      has("Xác nhận đã nhận");
      await stage("03e-prebill-printed");
      await press("payment-options");
      expect(app.texts()).not.toContain("Tiền mặt khách đưa");
    } else {
      await press("payment-options");
      await app.press("Tiền mặt");
      await press("apply-payment");
    }
    await stage(transfer?"04-transfer":"06-cash");
    await app.press("Xác nhận đã nhận");
    expect(app.texts().some(l=>l.startsWith("Đã lưu đơn #"))).toBe(true);
    if(transfer){
      expect(app.texts()).not.toContain("Đã in mô phỏng phiếu đã thanh toán.");
      expect(app.texts()).not.toContain("Xem trước · 58 mm");
      await app.press("Doanh thu ca");await press("order-details-1");await press("receipt-preview-1");
      has("PHIẾU ĐÃ THANH TOÁN");
      has("Mã đơn #0001");
      has("Quán Trà Mây");has("ĐT: 0000000000");has("Ngày giờ:");has("Nhân viên: Lan");
      expect(app.texts()).not.toContain("Đã in mô phỏng phiếu đã thanh toán.");
      await stage("04b-paid-bill");
      await press("close-print-preview");
      await press("order-details-1");await press("reprint-1");
      await app.waitFor("text:Đã in mô phỏng phiếu đã thanh toán.");
      expect(app.texts()).not.toContain("Xem trước · 58 mm");
      await press("receipt-preview-1");
      has("Mã đơn #0001");
      await press("close-print-preview");
      await app.press("Bán hàng");has("Món ăn");await stage("04c-paid-printed");
    }
    await app.press("Doanh thu ca");
    expect(app.texts()).toContain(transfer?"Tổng thu: 123.000 ₫":"Tổng thu: 35.000 ₫");
  };

  await label("manager-name","Quan Ly");await pin("193527");await press("setup-submit");
  await pin("193527");await press("setup-submit");
  expect(app.texts()).toContain("Quản lý · Quan Ly");
  for (const section of ["Thực thu hôm nay","Ca trực hôm nay","Giỏ đang bán","Đơn hôm nay"]) {
    expect(app.texts()).toContain(section);
  }
  await stage("01-manager-home");
  await press("manager-settings");await press("manager-printer");
  await app.clear("id:shop-name");await label("shop-name","Quán Trà Mây");
  await label("shop-phone","0000000000");await press("shop-save");
  expect(app.texts()).toContain("Đã lưu thông tin cửa hàng.");
  await stage("01b-shop-details");
  await press("manager-home");
  await press("manager-pos");
  expect(app.texts()).toContain("Cà phê sữa đá");
  await press("CF03");
  await press("manager-shortcut");
  expect(app.texts()).toContain("Chỉ xem");
  expect(app.texts()).toContain("35.000 ₫");
  await press("manager-pos");
  expect(app.texts()).toContain("1 món · Tại quầy");
  await press("decrease-CF03");
  await press("manager-shortcut");
  await press("manager-settings");await press("admin-accounts");
  await create("staff","Lan","283624"); await create("staff","Bao","372819"); await create("accountant","Minh","538271");
  expect(app.texts()).toContain("Minh · Kế toán");
  await stage("02-accounts");
  await press("logout");

  await press("role-manager");
  expect(app.texts()).not.toContain("Đăng nhập");
  await pin("28362");
  expect(app.texts()).not.toContain("Mã PIN không đúng.");
  await pin("4");
  expect(app.texts()).toContain("Mã PIN không đúng.");
  await stage("03-denied-pin");
  await login("staff",2,"283624");await sale(true);
  expect(app.texts()).not.toContain("Quản lý tài khoản");
  await stage("05-staff-a");
  await press("logout");

  await login("staff",3,"372819");await sale(false);
  expect(app.texts()).not.toContain("Tổng thu: 158.000 ₫");
  expect(app.texts()).not.toContain("#0001 · Chuyển khoản / QR");
  await stage("07-staff-b");
  await press("logout");

  await login("staff",2,"283624");await app.press("Doanh thu ca");
  expect(app.texts()).toContain("Tổng thu: 123.000 ₫");
  expect(app.texts()).not.toContain("#0002 · Tiền mặt");
  await press("end-shift");
  await label("cash-counted","0");await press("confirm-end-shift");
  expect(app.texts()).toContain("Tổng thu: 0 ₫");
  await stage("07b-closed-shift");
  await press("logout");

  await login("accountant",4,"538271");
  expect(app.texts()).toContain("Kế toán · Minh");
  expect(app.texts()).toContain("Tổng thu: 158.000 ₫");
  expect(app.texts()).toContain("Tiền mặt");expect(app.texts()).toContain("35.000 ₫");
  expect(app.texts()).toContain("CK / QR");expect(app.texts()).toContain("123.000 ₫");
  expect(app.texts()).not.toContain("Xem đơn");
  expect(app.texts()).not.toContain("In hóa đơn");
  expect(app.texts()).not.toContain("Kết ca");
  expect(app.texts()).not.toContain("Quản lý tài khoản");
  expect(app.texts().some(t=>t.includes("Ghi chú: Topping riêng cho khách"))).toBe(true);
  expect(app.texts().some(t=>t.includes("Ghi chú: Không thêm hành"))).toBe(true);
  await stage("08-accountant-readonly");
  await press("logout");

  await login("manager",1,"193527");await press("manager-report");
  expect(app.texts()).toContain("Tổng thu: 158.000 ₫");
  await stage("09-manager-reconcile");
}
