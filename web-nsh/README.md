# Vie POS web · Native Shell

Trang `/pos` mở cùng luồng chủ cửa hàng Rust/NSH với app: chào mừng, nhập tên, chọn ngành, tùy chọn danh mục mẫu, tạo và xác nhận PIN. Không tự mở Mây Coffee hoặc tự chọn ngành. Dùng cùng mã quản lý cửa hàng, sản phẩm, đơn giữ, hóa đơn và báo cáo. Một bản web NSH duy nhất; không có link, thanh trạng thái offline hay nhãn demo ở đầu trang. Không đóng gói trang hoặc tài nguyên demo cũ.

Trình duyệt ghi nhận phương thức thanh toán do nhân viên xác nhận, không thực hiện giao dịch ngân hàng. Lệnh in dùng hộp thoại in của trình duyệt, không gửi TCP trực tiếp như app native.

## Dữ liệu

Dữ liệu SQLite của từng cửa hàng và danh sách cửa hàng dùng chung một bản lưu cục bộ của trình duyệt. Phải lưu thành công trước khi báo hoàn tất; một tab được ghi tại một thời điểm. Bản xuất `.viepos` trong Cài đặt có đủ các cửa hàng, kể cả mã PIN đã băm. Cất ở nơi riêng tư. Có thể khôi phục trên trình duyệt chưa có cửa hàng; không ghi đè dữ liệu đang dùng. Kho dữ liệu demo cũ không bị xóa hoặc nhập nhầm thành doanh thu của cửa hàng.

Bản lưu hiện giới hạn 3 MiB tổng (gồm mã hóa); chưa đồng bộ thiết bị. Xóa dữ liệu trang web trước khi sao lưu có thể mất dữ liệu. Không dùng như hệ thống bán hàng duy nhất trước khi thử khôi phục bản sao trên thiết bị của mình.

## Build, E2E, Cloudflare

Cần NSH CLI 0.10.1 (kèm web runtime), Rust có target `wasm32-unknown-unknown`, Clang, llvm-ar và `wasm-bindgen` khớp lockfile NSH sinh khi đóng gói (0.2.129 hiện tại).

```sh
cargo check --locked --target wasm32-unknown-unknown
nsh package --target web
npm ci
npx playwright install chromium
python deploy/release.py '.nsh/out/Vie POS' RELEASE_DIRECTORY --cloudflare-zip Vie-POS.zip
python deploy/test-server.py RELEASE_DIRECTORY
npm run test:e2e
VIE_POS_MOBILE=1 npm run test:e2e
node deploy/storage-failure.mjs
```

Phục vụ trên HTTPS hoặc loopback, MIME `application/wasm`. ZIP có `index.html` ở gốc chỉ để hostname riêng của Worker chuyển hướng tới `/pos/`. Stage, xác nhận HTML/WASM và offline rồi mới cập nhật Worker của POS. Không mở rộng routes hay thay Worker trang chủ. Service worker mới chỉ kích hoạt khi kiểm tra đủ file. Dữ liệu cũ vẫn nằm trong thiết bị; đường dẫn cũ không còn cung cấp bản demo.
