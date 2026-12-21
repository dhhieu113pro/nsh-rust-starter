# Vie POS web · Native Shell

Bản thử dùng chung UI và SQLite với app Rust/NSH native. Không có UI Web riêng, API thu tiền hoặc tải đơn lên máy chủ.

## Build và kiểm thử

Cần NSH CLI 0.10.1 (kèm web runtime), Rust có target `wasm32-unknown-unknown`, Clang, llvm-ar và CLI `wasm-bindgen` khớp lockfile **NSH sinh khi đóng gói** (`.nsh/rust-describe/Cargo.lock`, hiện là 0.2.129). Lockfile của crate dùng để `cargo check` có thể chọn phiên bản khác.

```sh
cargo check --locked --target wasm32-unknown-unknown
nsh package --target web
npm ci
npx playwright install chromium
```

Web có base URL `/pos/`. Chạy bằng HTTP trên loopback hoặc HTTPS, không mở bằng `file://`. Máy chủ phải trả MIME `application/wasm`.

## Dữ liệu bản thử

SQLite chạy trong WASM; sau mỗi lần giữ đơn, thanh toán thử, hủy, hoàn tiền hoặc đổi giao diện, ứng dụng lưu ảnh SQLite trong bộ nhớ lâu dài của **trình duyệt này**. Thay đổi chỉ được báo thành công sau khi lưu. Chỉ một tab được ghi; nếu lưu lỗi, phiên dừng và yêu cầu tải lại từ bản đã lưu trước đó. Không xóa hoặc ghi đè cơ sở dữ liệu IndexedDB của demo cũ. Giỏ chưa giữ không được xem là đơn đã lưu.

Giới hạn ảnh SQLite 2 MiB trước mã hóa; dung lượng của trình duyệt, xóa dữ liệu duyệt web, chế độ riêng tư hoặc đổi thiết bị có thể ảnh hưởng dữ liệu. Đây không phải bản POS dành cho giao dịch thật và không thay thế sao lưu.

## Chuẩn bị Cloudflare

Chụp nguyên trạng trang HTML từ `/pos` thành tệp `pos`, cùng thư mục `pos-demo-assets` của bản đang chạy; không chép dữ liệu khách từ trình duyệt. Sau đó:

```sh
python deploy/release.py '.nsh/out/Vie POS · Mây Coffee' LEGACY_SNAPSHOT RELEASE_DIRECTORY --cloudflare-zip Vie-POS.zip
python deploy/test-server.py RELEASE_DIRECTORY
VIE_POS_OFFLINE=1 npm run test:e2e
VIE_POS_OFFLINE=1 VIE_POS_MOBILE=1 npm run test:e2e
```

Dùng một tên đích chưa tồn tại. Giữ `index.html` ở gốc ZIP để Cloudflare nhận diện gói; đây chỉ là chuyển hướng trên hostname độc lập của Worker. Các tài nguyên của ứng dụng nằm tại `/pos/`, `/pos-sw.js` và `/pos-demo-assets/`. Kiểm tra trên Worker staging trước khi cập nhật Worker public. Không đổi Worker trang chủ hoặc mở rộng routes. Giữ đường dẫn `/pos/legacy/` cùng origin, để mở demo cũ và dữ liệu đã nằm trong IndexedDB. Hai kho dữ liệu độc lập, không tự nhập đơn thử của bản cũ vào SQLite. Nếu bản cũ còn trong cache, tải lại sau khi trình duyệt cập nhật service worker. Bản mới chỉ kích hoạt sau khi đã tải và kiểm tra đủ tệp; có thể dùng offline sau lần tải thành công đầu tiên.

Chạy `deploy/cutover.mjs` với symlink trỏ vào snapshot cũ và đường dẫn tuyệt đối đến thư mục phát hành để diễn tập một trình duyệt quay lại. Giữ bản Cloudflare hiện tại để rollback; không xóa kho dữ liệu trình duyệt khi rollback.
