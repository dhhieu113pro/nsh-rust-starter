import { expect, open, test } from "nsh/test";

test("records the native POS checkout", async () => {
  const app = await open(".");
  expect(app.texts()).toContain("Cà phê sữa đá");
  await app.screenshot("test-recordings/01-menu.png");
  await app.wait(4000);
  await app.press("id:CF02");
  await app.wait(700);
  await app.press("id:CF03");
  expect(app.texts()).toContain("74.000 ₫");
  await app.screenshot("test-recordings/02-cart.png");
  await app.wait(1300);
  await app.press("role:button[Xem đơn]");
  await app.press("id:payment-options");
  await app.press("id:apply-payment");
  await app.wait(1250);
  await app.press("Xác nhận đã nhận");
  expect(app.texts().some(line => line.startsWith("Đã lưu đơn #") && line.endsWith("74.000 ₫"))).toBe(true);
  await app.wait(1300);
  await app.press("role:button[Đơn hàng]");
  expect(app.texts()).toContain("Bạc xỉu dừa ×1, Cà phê muối ×1  ·  74.000 ₫");
  expect(app.texts()).toContain("Chuyển khoản / QR");
  await app.screenshot("test-recordings/03-history.png");
  await app.wait(2800);
});
