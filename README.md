# Vie POS · Native Shell + Rust

Ứng dụng thử quản lý đơn hàng, lấy cảm hứng từ hệ thống quản lý order của Bàn Cờ Số. UI viết bằng Rust với Native Shell; dữ liệu lưu bằng SQLite trên thiết bị, không gửi lên máy chủ. Repo này không thay đổi Vie-app.

- Tìm sản phẩm theo tên hoặc mã, lọc theo danh mục, chỉnh sửa giá và hình ảnh.
- Nhận tiền mặt, chuyển khoản/QR, thẻ hoặc tiền mặt kết hợp thẻ. Ứng dụng ghi nhận số tiền do thu ngân xác nhận và không kết nối ngân hàng hay máy quẹt thẻ.
- Hóa đơn quầy đã thanh toán chỉ đọc lại; bản phân quyền không mở form sửa đơn cũ.
- Tự tính thành tiền bằng số nguyên VND.
- Đổi trạng thái, lọc đơn theo trạng thái và mở lại dữ liệu đã lưu.
- Chưa có đồng bộ, xuất báo cáo hay kết nối Google Sheets. Không dùng dữ liệu khách thật để thử bản demo.

## Cửa hàng cá nhân

1. Lần đầu mở ứng dụng, nhập tên cửa hàng và chọn một trong 12 ngành hàng hoặc **Khác**.
2. **Xem mô phỏng** cho phép bán thử, chỉnh sản phẩm và xem báo cáo của 3 ngày mẫu. Chọn **Dùng danh mục này** để giữ danh mục, sản phẩm, giá, hình ảnh, size và topping đã lưu. Đơn thử, doanh thu và các cài đặt thử được bỏ qua. Thoát mô phỏng hoặc đóng ứng dụng trước khi tạo cửa hàng sẽ không lưu thay đổi thử.
3. **Tạo từ đầu** bắt đầu với một danh mục trống. Chọn **Sản phẩm → +** để nhập hàng.
4. Đặt và xác nhận PIN 6 chữ số. Lần sau dùng PIN của chủ cửa hàng. Máy đã thiết lập dùng PIN quản lý hiện có, giữ nguyên giao dịch và dữ liệu cũ.

**Báo cáo → Hôm nay** liệt kê hóa đơn và đơn hủy theo ngày Việt Nam. **Từ ngày đầu** cộng các giao dịch đã ghi nhận, chia theo hình thức thu tiền và hiển thị ngày có giao dịch cùng ngày hiện tại. Chạm vào ngày để xem chi tiết. Tiền hoàn được trừ vào ngày thực trả.

- Đây là quyền trong ứng dụng local, không bảo vệ cơ sở dữ liệu khỏi người có quyền sửa trực tiếp file trên thiết bị. Chưa có đồng bộ, Google Sheets hoặc sao lưu Supabase.

## Nhiều cửa hàng và giao diện

- Nhấn biểu tượng cửa hàng trên **Tổng Quan** hoặc **Cài đặt → Cửa hàng của tôi → Thêm cửa hàng**. Chọn ngành và dùng danh mục mẫu hoặc tạo từ đầu. Các cửa hàng dùng chung PIN chủ cửa hàng trên thiết bị.
- Tên trên thanh đầu trang cho biết dữ liệu đang xem thuộc cửa hàng nào. Trong **Cửa hàng của tôi**, chọn tên để chuyển quầy hoặc nhấn bánh răng cạnh từng cửa hàng để chỉnh **Wi-Fi cửa hàng** và **Máy in hóa đơn** riêng mà vẫn giữ quầy đang bán. Khi chỉnh cửa hàng khác, dòng **Quầy đang bán** cho biết quầy nào đang hoạt động.
- Cửa hàng mới bắt đầu với Wi-Fi trống và chế độ in mô phỏng. Chỉ máy in của quầy đang bán được dùng khi in. Tên mạng và mật khẩu dành cho khách được lưu trong dữ liệu cục bộ của cửa hàng. Xóa Wi-Fi hoặc chuyển về in mô phỏng chỉ áp dụng cho cửa hàng đang chỉnh.
- Mỗi cửa hàng có sản phẩm, đơn giữ, hóa đơn và báo cáo riêng. Chuyển qua lại trong cùng phiên sẽ khôi phục giỏ đang bán. Để giữ giỏ qua lần đăng xuất hoặc đóng ứng dụng, chọn **Giữ đơn** trước khi thoát.
- Khi sao lưu, đóng ứng dụng rồi lưu cả thư mục dữ liệu có `orders.sqlite3` và các tệp `shop-*.sqlite3` bên cạnh. Tệp chính giữ danh sách cửa hàng.
- Đổi **Sáng/Tối** ở màn hình chào mừng, đăng nhập hoặc **Cài đặt → Giao diện**. Lựa chọn dùng chung cho các cửa hàng trên máy. Giấy in vẫn có nền trắng.

## Tổng quan cửa hàng

- **Thực thu hôm nay** tính từ 00:00 theo giờ Việt Nam (UTC+7). Tiền bán là số đã thu sau giảm giá. Tiền hoàn trừ vào ngày thực trả cho khách, kể cả khi đơn gốc được bán hôm trước. Chạm vào cột để xem thực thu của từng khung 3 giờ.

- **Giỏ đang bán** chỉ cho phép xem các giỏ chưa thanh toán tại những cửa sổ cùng dùng một cơ sở dữ liệu SQLite. Giỏ đang bán được giữ khi chuyển giữa quầy và Tổng quan. Muốn giữ qua lần đăng xuất, dùng **Giữ đơn**. Giỏ đã giữ không hiện trong danh sách giỏ đang bán cho đến khi mở lại.
- **Đơn hôm nay** liệt kê các hóa đơn trong ngày, mới nhất trước.
- Trang tự cập nhật mỗi 10 giây. Nút làm mới cập nhật ngay. Giỏ ở cửa sổ bị đóng đột ngột hết hạn sau 45 giây. Không có đồng bộ giữa các thiết bị.

## Chạy thử

Cài Rust và [NSH CLI 0.10.1](https://nsh.dev/docs/installation/), sau đó chạy tại thư mục repo:

```sh
cargo test --locked --lib

nsh package --target linux --run
nsh package --target windows --run
nsh package --target android --run
nsh package --target ios-simulator --run
```

Chạy lệnh đóng gói phù hợp với máy. Linux cần GTK 4.14+ và các gói phát triển GTK (Ubuntu 24.04: `sudo apt install libgtk-4-dev`); Windows cần Visual Studio Build Tools C++; Android cần JDK, SDK, NDK; iOS Simulator cần macOS và Xcode. Bản cài lên iPhone thật cần chữ ký và provisioning profile. Đây là bản thử, chưa đưa lên store. Bản dùng SQLite native không chạy trong trình duyệt. Bản thử web nằm ngay trong repo, xem [web/README.md](web/README.md).

### Linux native

App dùng GTK, không mở trong trình duyệt. Trên máy đã cài thư viện GTK:
```sh
cargo run --locked --features desktop
nsh package --target linux
```
Gói Linux `.tar.gz` nằm trong `.nsh/out/`. Kiểm thử cửa sổ GTK trên máy không có màn hình: cài `xvfb` và `xauth`, rồi chạy `nsh test --target linux --headless --filter 1200px`. Test này dùng backend GTK thật trong màn hình ảo.

### Tùy chọn món trên quầy

- Nhấn **+** hoặc chạm hình sản phẩm để thêm nhanh, ưu tiên size M, S rồi L trong những size đang bán.
- Chạm tên món hoặc **Tùy chọn** để chọn size S/M/L, topping theo nhóm món và ghi chú của khách (tối đa 200 ký tự). Chỉ đồ uống có đường và đá (30%, 50%, 100%). Có thể sửa lựa chọn trong giỏ trước khi thu tiền.
- Các cấu hình khác nhau của cùng một món được lưu riêng. Giá và ghi chú được lưu theo từng dòng trong SQLite; hóa đơn cũ vẫn đọc được. Giá khởi tạo là giá mẫu, quản lý có thể đổi trong Thực đơn.

### In theo yêu cầu của khách

- Giỏ thanh toán → **In Phiếu** mở bản xem trước 58 mm ghi **CHƯA THANH TOÁN**. Chỉ khi bấm **In** trong bản xem trước, ứng dụng mới gửi lệnh in. Không tạo hóa đơn hoặc ghi doanh thu.
- Mở **Bán hàng → Doanh thu**, chọn hóa đơn đã thu để xem hoặc in lại.
- Mặc định **In mô phỏng**: tạo dữ liệu in và báo hoàn tất tại màn hình hiện tại, không gửi dữ liệu. Trong màn xem trước có tùy chọn xem ảnh bản in raster 58 mm từ cùng bộ dựng. Nếu có máy in ESC/POS nhận TCP raster trên LAN, quản lý có thể lưu địa chỉ IPv4 nội bộ và cổng (gợi ý 9100). Kiểm tra khả năng in raster 384 điểm theo model; không tự dò máy, không tự retry, không mở ngăn kéo. App báo gửi lệnh, không thể xác nhận giấy đã ra.
- Phiếu thu SQLite không phải hóa đơn điện tử thuế. Khả năng gửi email/Zalo hoặc tích hợp phát hành hóa đơn điện tử không nằm trong bản này.

- Cài đặt → **Cửa hàng & máy in** đặt tên và số điện thoại cửa hàng. Phiếu hiển thị ngày giờ Việt Nam (GMT+7) và tên nhân viên. Với đơn đã lưu từ bản này, in lại giữ thông tin tại lúc thanh toán; đơn cũ không có thông tin cửa hàng gốc dùng thiết lập hiện tại.

## Sản phẩm

- Trong **Sản phẩm**, quản lý hàng bán, topping và danh mục. Nhấn tên size để bật tắt, nhấn bút hoặc hình size để đổi tên và ảnh. Mỗi sản phẩm phải có ít nhất một size đang bán.
- Thay đổi lưu tại chỗ trong SQLite. Tạm ngừng bán sẽ ẩn khỏi quầy cho đơn mới, không làm đổi giá/tên trên các phiếu cũ. Chỉ Quản lý chỉnh sửa; Nhân viên bán hàng và Kế toán giữ nguyên quyền.

### Hủy đơn và hoàn tiền

- Ở màn thanh toán, **Hủy đơn** lưu giỏ, lý do, người thao tác và giờ hủy. Không tạo hóa đơn đã thu tiền.
- Mặc định mỗi đơn mới dùng **Chuyển khoản / QR**. Với tiền mặt, nhập số tiền khách đưa để xem tiền thối, hoặc để trống khi khách đưa đủ.
- Ô có đuôi **.000 ₫** nhận đơn vị nghìn đồng. Nhập 50 để ghi 50.000 ₫. Chạm đuôi để chuyển sang **₫** nếu cần nhập số lẻ như 31.200 ₫. Khi đổi đơn vị, giá trị đã nhập được giữ nguyên.
- Với **Tiền mặt + thẻ**, nhập phần tiền mặt. Ứng dụng tính phần thẻ trên tổng sau giảm giá. Quẹt thẻ trên máy riêng và xác nhận khi đã nhận đủ. Khi hoàn toàn bộ, hoàn đúng từng phần trước khi lưu. Két chỉ ghi phần tiền mặt.
- Chỉ sau khi đã trả tiền cho khách, vào **Báo cáo → chọn ngày → chọn hóa đơn → Hoàn toàn bộ** để ghi lý do. Ứng dụng không tự chuyển tiền.

### Giữ đơn chưa thanh toán

Chọn **Giữ đơn** ở màn thanh toán, nhập tên gợi nhớ nếu muốn và lưu. Giỏ trở về trống để bán cho khách tiếp theo. Mở **Đơn giữ** để lấy lại giỏ có đủ số lượng, size, đường/đá, topping và ghi chú. Danh sách lưu trong SQLite qua đăng xuất và mở lại app, chỉ hiển thị đơn của tài khoản đang dùng.

Mở lại không xóa bản lưu. Chọn **Giữ đơn** lần nữa để cập nhật, hoặc thanh toán/hủy để kết thúc. Thao tác thanh toán hay hủy và xóa đơn giữ được ghi trong cùng một giao dịch SQLite; không thể thanh toán lại từ cửa sổ cũ. Đơn giữ không tính doanh thu hay quỹ tiền mặt. Khi giá hoặc tùy chọn đã đổi trong thực đơn, quầy yêu cầu chọn lại món trước khi thu tiền.

### Thao tác tại quầy

- Chạm ảnh món hoặc dấu **+** để thêm một phần mặc định. Chạm tên món để chọn tùy chỉnh.
- Khi một dòng có từ hai món, bấm biểu tượng tách cạnh bút chì. Tách một số lượng hoặc tách từng món rồi sửa ghi chú riêng.
- **Thêm món** quay lại menu. **Giữ đơn** tự điền tên **Giữ Đơn #N** và cho phép đổi tên. **Hủy đơn** mặc định chọn **Khách đổi ý**. Có thể chọn lý do khác hoặc tự nhập trước khi xác nhận.
- Chọn **Dashboard** để xem tổng quan, **Cài đặt → Cửa hàng & máy in** để chỉnh thông tin trên phiếu.

### Giảm giá cả đơn

Ở thanh công cụ dưới giỏ hàng, bấm **Giảm giá** để chỉnh mức giảm. Bấm nút có tên phương thức hiện tại để đổi phương thức hoặc nhập tiền khách đưa. Bấm **✓ Áp dụng** để giữ lựa chọn và đóng bảng. Nút **Xác nhận đã nhận** mới lưu giao dịch.

Để giảm giá, nhập số tiền đồng hoặc phần trăm nguyên (1–100), rồi bấm **Áp dụng giảm giá**. Phần lẻ dưới 1 đồng được làm tròn xuống ở khoản giảm. Số tiền giảm không được vượt tổng tiền hàng. Có thể bỏ giảm giá trước khi thu tiền.

Đơn giữ lưu mức giảm cùng giỏ. Phiếu tạm tính và phiếu đã thanh toán ghi tiền hàng, khoản giảm và tổng phải thu. Tiền thối, doanh thu, hoàn tiền và đối soát dùng số thực thu sau giảm, không dùng giá gốc. Không cộng dồn nhiều mức giảm; chưa có mã khuyến mãi hay giảm từng món.
