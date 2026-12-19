import { expect, open, test } from "nsh/test";

for (const width of [390, 1200]) {
  test(`creates an order, edits it and filters by status at ${width}px`, async () => {
    const app = await open(".", { width, height: 844 });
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
