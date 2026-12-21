import { expect, open } from "nsh/test";

type App = Awaited<ReturnType<typeof open>>;
type Stage = (name: string) => Promise<void>;

export async function ownerFlow(app: App, stage: Stage = async () => {}) {
  const press = (id: string) => app.press(`id:${id}`);
  const pin = async (digits: string) => {
    for (const digit of digits) await press(`pin-${digit}`);
  };
  const shop = "Quán Trà Mây";
  const ownerPin = "193527";

  // Use the same first-run wizard a customer sees on a clean install.
  expect(app.texts()).toContain("Chào mừng đến với Vie POS");
  await app.clear("id:shop-name");
  await app.type("id:shop-name", shop);
  await app.submit("id:shop-name");
  await press("industry-0");
  await press("welcome-next");
  await press("start-empty");
  await press("include-samples");
  await press("welcome-next");
  await pin(ownerPin);
  await press("setup-submit");
  expect(app.texts()).toContain("Nhập lại mã PIN");
  await pin(ownerPin);
  await press("setup-submit");

  // Sample products should copy, but the demo's receipts must not.
  expect(app.texts()).toContain("Thực thu hôm nay");
  await press("manager-report");
  expect(app.texts()).toContain("Tổng thu: 0 ₫");
  expect(app.texts()).toContain("Chưa có hóa đơn.");

  await press("manager-home");
  await press("logout");
  expect(app.texts()).toContain("Đăng nhập chủ cửa hàng");
  await pin("193528");
  expect(app.texts()).toContain("Mã PIN không đúng.");
  await pin(ownerPin);
  expect(app.texts()).toContain("Thực thu hôm nay");

  await press("manager-pos");
  expect(app.texts()).toContain("Cà phê sữa đá");
  await stage("01-menu");
  await press("SP01");
  await press("SP02");
  expect(app.texts()).toContain("74.000 ₫");
  await app.press("role:button[Xem đơn]");
  await press("open-prebill");
  expect(app.texts().some(t => t.includes("PHIẾU TẠM TÍNH"))).toBe(true);
  expect(app.texts().some(t => t.includes("74.000 ₫"))).toBe(true);
  await press("close-print-preview");
  await stage("02-cart");
  await app.press("Xác nhận đã nhận");
  expect(app.texts()).toContain("Đã lưu đơn #0001 · 74.000 ₫");
  await press("report-tab");
  expect(app.texts()).toContain("Tổng thu: 74.000 ₫");
  await press("order-details-1");
  expect(app.texts().some(t => t.includes("Cà phê sữa đá"))).toBe(true);
  expect(app.texts().some(t => t.includes("Matcha latte"))).toBe(true);
  await press("receipt-preview-1");
  expect(app.texts().some(t => t.includes("PHIẾU ĐÃ THANH TOÁN"))).toBe(true);
  expect(app.texts().some(t => t.includes(shop))).toBe(true);
  await stage("03-history");
}
