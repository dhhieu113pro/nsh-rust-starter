# Sổ Đơn · Native Shell + Rust

Ứng dụng thử quản lý đơn hàng, lấy cảm hứng từ hệ thống quản lý order của Bàn Cờ Số. UI viết bằng Rust với Native Shell; dữ liệu lưu bằng SQLite trên thiết bị, không gửi lên máy chủ. Repo này không thay đổi Vie-app.

- Quầy bán hàng: lưới 10 món mẫu, tìm bằng tên/mã kể cả không dấu, lọc nhóm, giỏ nhiều món.
- Xác nhận đã nhận tiền mặt hoặc chuyển khoản; lưu giao dịch và giá từng món trong một transaction SQLite. Không kết nối ngân hàng hay tự xác minh QR.
- Hóa đơn quầy đã thanh toán chỉ đọc lại; bản phân quyền không mở form sửa đơn cũ.
- Tự tính thành tiền bằng số nguyên VND.
- Đổi trạng thái, lọc đơn theo trạng thái và mở lại dữ liệu đã lưu.
- Chưa có đồng bộ, xuất báo cáo hay kết nối Google Sheets. Không dùng dữ liệu khách thật để thử bản demo.

## Phân quyền SQLite (bản thử 0.4)

- Lần đầu thiết lập một Quản lý bằng PIN sáu số, không có PIN mặc định. Quản lý tạo tài khoản Nhân viên/Kế toán. PIN chỉ lưu dưới dạng mã băm Argon2id; lỗi liên tiếp bị tạm khóa.
- Nhân viên bán hàng và chỉ thấy các khoản đã thu thuộc ca đang mở của mình; có thể kết ca. Quản lý xem tất cả hóa đơn đã thu và mở quầy. Kế toán xem tổng đối soát, tiền mặt/chuyển khoản; không bán hàng, quản lý tài khoản hay kết ca.
- Đơn cũ không gán nhân viên vẫn nằm trong tổng đã thu của quản lý/kế toán, không tự gán vào ca. Đơn thủ công không có thanh toán không tính doanh thu.
- Đây là quyền trong ứng dụng local, không bảo vệ cơ sở dữ liệu khỏi người có quyền sửa trực tiếp file trên thiết bị. Chưa có đồng bộ, Google Sheets hoặc sao lưu Supabase.
- `nsh test App.test.tsx` chạy logic và UI không cửa sổ. Nhánh kiểm thử Android có workflow riêng, qua Android emulator và ghi clip host native; không phải thử trên điện thoại thật hay APK phát hành.

## Chạy thử

Cài Rust và [NSH CLI 0.10.1](https://nsh.dev/docs/installation/), sau đó chạy tại thư mục repo:

```sh
cargo test --locked --lib
nsh test App.test.tsx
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

### Tùy chọn món trên quầy

- Nút **+** thêm nhanh: size M, đường/đá 50% cho đồ uống, không topping.
- Chạm tên món hoặc **Tùy chọn** để chọn size S/M/L, topping theo nhóm món và ghi chú của khách (tối đa 200 ký tự). Chỉ đồ uống có đường và đá (30%, 50%, 100%). Có thể sửa lựa chọn trong giỏ trước khi thu tiền.
- Các cấu hình khác nhau của cùng một món được lưu riêng. Giá và ghi chú được lưu theo từng dòng trong SQLite; hóa đơn cũ vẫn đọc được. Giá khởi tạo là giá mẫu, quản lý có thể đổi trong Thực đơn.

### In theo yêu cầu của khách

- Giỏ thanh toán → **In tạm tính** gửi lệnh ngay; **Xem tạm tính** chỉ mở xem phiếu 58 mm ghi **CHƯA THANH TOÁN**. Không tạo hóa đơn hoặc ghi doanh thu.
- Xác nhận đã thu tiền → app lưu phiếu đã thanh toán. Chỉ khi khách yêu cầu, nhân viên bấm **In hóa đơn** để in ngay, không mở màn hình khác. **Xem hóa đơn** riêng, không gửi lệnh. Có thể in lại từ doanh thu ca; kế toán chỉ đối soát.
- Mặc định **In mô phỏng**: tạo dữ liệu in và báo hoàn tất tại màn hình hiện tại, không gửi dữ liệu. Trong màn xem trước có tùy chọn xem ảnh bản in raster 58 mm từ cùng bộ dựng. Nếu có máy in ESC/POS nhận TCP raster trên LAN, quản lý có thể lưu địa chỉ IPv4 nội bộ và cổng (gợi ý 9100). Kiểm tra khả năng in raster 384 điểm theo model; không tự dò máy, không tự retry, không mở ngăn kéo. App báo gửi lệnh, không thể xác nhận giấy đã ra.
- Phiếu thu SQLite không phải hóa đơn điện tử thuế. Khả năng gửi email/Zalo hoặc tích hợp phát hành hóa đơn điện tử không nằm trong bản này.

- Quản lý → **Cửa hàng & máy in** đặt tên và số điện thoại cửa hàng. Phiếu hiển thị ngày giờ Việt Nam (GMT+7) và tên nhân viên. Với đơn đã lưu từ bản này, in lại giữ thông tin tại lúc thanh toán; đơn cũ không có thông tin cửa hàng gốc dùng thiết lập hiện tại.

## Quản lý thực đơn

- **Quản lý → Quản lý thực đơn** có hai tab: **Món** (tìm/lọc, thêm, sửa, giá S/M/L, xem trước) và **Topping** (tên, phụ thu và trạng thái). Chọn topping theo từng món. Mã món không đổi sau khi tạo; hình minh họa theo nhóm, chưa hỗ trợ ảnh tải lên.
- Thay đổi lưu tại chỗ trong SQLite. Tạm ngừng bán sẽ ẩn khỏi quầy cho đơn mới, không làm đổi giá/tên trên các phiếu cũ. Chỉ Quản lý chỉnh sửa; Nhân viên bán hàng và Kế toán giữ nguyên quyền.
- Chạy `nsh test Catalog.test.tsx` để kiểm tra hai cỡ màn hình. Nhánh thử nghiệm quay lại luồng trên Android emulator.

### Hủy đơn, hoàn tiền và kết ca

- Ở màn thanh toán, **Hủy đơn** lưu giỏ, lý do, người thao tác và giờ hủy. Không tạo hóa đơn đã thu tiền.
- Với tiền mặt, nhập số tiền khách đưa để xem tiền thối, hoặc để trống nếu khách đưa đúng số tiền.
- Sau khi đã trả tiền bên ngoài ứng dụng, quản lý vào **Xem đối soát → Hoàn toàn bộ** và ghi lý do. Chỉ được hoàn một lần. Phiếu gốc được giữ nguyên, bản in lại có ghi đã hoàn. App không khởi tạo chuyển khoản hay giao dịch qua cổng thanh toán.
- Chọn **Kết ca** và nhập tiền lẻ đầu ca (mặc định 0) cùng số tiền đếm thực tế. Số dự kiến bằng tiền đầu ca cộng tiền mặt bán hàng trừ tiền mặt đã hoàn **trong ca của người thực hiện**. Mỗi ca là một quỹ theo phiên làm việc của tài khoản; không gộp tiền của nhiều người dùng chung két. Chuyển khoản không vào két. Kế toán xem nhật ký, không sửa.
- Dữ liệu lưu trong SQLite. Các ca đóng trước phiên bản này không có bản đếm tiền hồi tố.

Kiểm tra hồi quy: `cargo test --locked --lib`; `nsh test Operations.test.tsx`.

### Giữ đơn chưa thanh toán

Chọn **Giữ đơn** ở màn thanh toán, nhập tên gợi nhớ nếu muốn và lưu. Giỏ trở về trống để bán cho khách tiếp theo. Mở **Đơn giữ** để lấy lại giỏ có đủ số lượng, size, đường/đá, topping và ghi chú. Danh sách lưu trong SQLite qua đăng xuất và mở lại app, chỉ hiển thị đơn của tài khoản đang dùng.

Mở lại không xóa bản lưu. Chọn **Giữ đơn** lần nữa để cập nhật, hoặc thanh toán/hủy để kết thúc. Thao tác thanh toán hay hủy và xóa đơn giữ được ghi trong cùng một giao dịch SQLite; không thể thanh toán lại từ cửa sổ cũ. Đơn giữ không tính doanh thu hay quỹ tiền mặt. Khi giá hoặc tùy chọn đã đổi trong thực đơn, quầy yêu cầu chọn lại món trước khi thu tiền.

E2E: `nsh test Held.test.tsx`.

### Giảm giá cả đơn

Tại màn thanh toán, chọn **Giảm giá**, nhập số tiền đồng hoặc phần trăm nguyên (1–100), rồi bấm **Áp dụng giảm giá**. Phần lẻ dưới 1 đồng được làm tròn xuống ở khoản giảm. Số tiền giảm không được vượt tổng tiền hàng. Có thể bỏ giảm giá trước khi thu tiền.

Đơn giữ lưu mức giảm cùng giỏ. Phiếu tạm tính và phiếu đã thanh toán ghi tiền hàng, khoản giảm và tổng phải thu. Tiền thối, doanh thu, hoàn tiền và đối soát dùng số thực thu sau giảm, không dùng giá gốc. Không cộng dồn nhiều mức giảm; chưa có mã khuyến mãi hay giảm từng món.

E2E: `nsh test Discount.test.tsx`.
