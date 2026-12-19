import { expect, open, test } from "nsh/test";

for (const width of [390, 1200]) {
  test(`creates an order, edits it and filters by status at ${width}px`, async () => {
    const app = await open(".", { width, height: 844 });
    await app.press("role:button[Đơn hàng]");
    expect(app.texts()).toContain("Không có đơn hàng.");
    await app.press("Tạo đơn");
    await app.press("Lưu đơn");
    expect(app.texts()).toContain("Nhập tên khách hàng (tối đa 120 ký tự).");
    await app.type("id:customer", "Khach Demo");
    await app.type("id:item", "Tra dao");
    await app.clear("id:quantity");
    await app.type("id:quantity", "2");
    await app.type("id:price", "35000");
    await app.press("Lưu đơn");
    expect(app.texts()).toContain("Tra dao × 2  ·  70.000 ₫");
    await app.press("Sửa đơn");
    await app.clear("id:quantity");
    await app.type("id:quantity", "3");
    await app.press("Đã giao");
    await app.press("Lưu đơn");
    expect(app.texts()).toContain("Tra dao × 3  ·  105.000 ₫");
    expect(app.texts()).toContain("Trạng thái: Đã giao");
    await app.press("Mới");
    expect(app.texts()).toContain("Không có đơn hàng.");
    await app.press("Đã giao");
    expect(app.texts()).toContain("Tra dao × 3  ·  105.000 ₫");
  });
}

for (const width of [390, 1200]) {
  test(`checks out two menu items with a real SQLite order at ${width}px`, async () => {
    const app = await open(".", { width, height: 844 });
    expect(app.texts()).toContain("Cà phê sữa đá");
    await app.type("id:menu-search", "bac xiu");
    expect(app.texts()).toContain("Bạc xỉu dừa");
    expect(app.texts()).not.toContain("Cà phê muối");
    await app.press("id:CF02");
    await app.clear("id:menu-search");
    await app.press("id:CF03");
    expect(app.texts()).toContain("74.000 ₫");
    await app.press("role:button[Thanh toán]");
    await app.press("Chuyển khoản / QR");
    await app.press("Xác nhận đã nhận");
    expect(app.texts()).toContain("Đã lưu đơn #0001 · 74.000 ₫");
    await app.press("role:button[Đơn hàng]");
    expect(app.texts()).toContain("Bạc xỉu dừa ×1, Cà phê muối ×1  ·  74.000 ₫");
    expect(app.texts()).toContain("Chuyển khoản / QR");
  });
}
