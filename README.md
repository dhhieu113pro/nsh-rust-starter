# Sổ Đơn · Native Shell + Rust

Ứng dụng thử quản lý đơn hàng, lấy cảm hứng từ hệ thống quản lý order của Bàn Cờ Số. UI viết bằng Rust với Native Shell; dữ liệu lưu bằng SQLite trên thiết bị, không gửi lên máy chủ. Repo này không thay đổi Vie-app.

- Quầy bán hàng: lưới 9 món mẫu, tìm bằng tên/mã kể cả không dấu, lọc nhóm, giỏ nhiều món.
- Xác nhận đã nhận tiền mặt hoặc chuyển khoản; lưu giao dịch và giá từng món trong một transaction SQLite. Không kết nối ngân hàng hay tự xác minh QR.
- Giữ form tạo/sửa đơn thủ công trong tab Đơn hàng; hóa đơn quầy đã thanh toán không sửa bằng form cũ.
- Tự tính thành tiền bằng số nguyên VND.
- Đổi trạng thái, lọc đơn theo trạng thái và mở lại dữ liệu đã lưu.
- Chưa có tài khoản, phân quyền thật, đồng bộ, xuất báo cáo hay kết nối Google Sheets. Không dùng dữ liệu khách thật để thử bản demo.

## Chạy thử

Cài Rust và [NSH CLI 0.10.1](https://nsh.dev/docs/installation/), sau đó chạy tại thư mục repo:

```sh
cargo test --locked --lib
nsh test
nsh package --target linux --run
nsh package --target windows --run
nsh package --target android --run
nsh package --target ios-simulator --run
```

Chạy lệnh đóng gói phù hợp với máy. Linux cần GTK 4.14+ và các gói phát triển GTK (Ubuntu 24.04: `sudo apt install libgtk-4-dev`); Windows cần Visual Studio Build Tools C++; Android cần JDK, SDK, NDK; iOS Simulator cần macOS và Xcode. Bản cài lên iPhone thật cần chữ ký và provisioning profile. Đây là bản thử, chưa đưa lên store. Bản dùng SQLite native này không nhắm đến web/WASM.

Test thủ công: chọn Bạc xỉu dừa (39.000 đ) và Cà phê muối (35.000 đ) → thấy 74.000 đ → xác nhận đã nhận chuyển khoản → mở lại app → xem hóa đơn trong Đơn hàng. Unit test SQLite mở lại file thật; UI test headless không thay thế test trên máy.

### Linux native

App dùng GTK, không mở trong trình duyệt. Trên máy đã cài thư viện GTK:
```sh
cargo run --locked --features desktop
nsh package --target linux
```
Gói Linux `.tar.gz` nằm trong `.nsh/out/`. Kiểm thử cửa sổ GTK trên máy không có màn hình: cài `xvfb` và `xauth`, rồi chạy `nsh test --target linux --headless --filter 1200px`. Test này dùng backend GTK thật trong màn hình ảo.
