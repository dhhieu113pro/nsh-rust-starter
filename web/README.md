# Vie POS Web

Bản thử trình duyệt tại https://vieai.dev/pos, cùng repo với app Native Shell. Giao diện web dùng Lit. Màu sáng/tối và icon được đọc lúc build từ `src/pos.rs`, `src/theme.rs`, `src/tab_bar.rs` và `src/icons.rs`; web cũng dùng logo của app. Sửa bảng màu ở native rồi build lại web, không sao chép hex sang CSS.

```sh
cd web
npm ci
npm test
npm run build
npm run preview
# http://127.0.0.1:4173/pos
```

Thư mục `dist/` là gói tĩnh. Triển khai gói này vào Worker **vieai-pos-demo**, giữ nguyên các route hiện có dưới /pos và không thay Worker **vieai-web** ở trang chủ. Build tự đặt phiên bản cache của service worker theo nội dung gói. Sau deploy, mở /pos, thử đổi giao diện, tạo đơn thử, tải lại và kiểm tra trạng thái offline.

Dữ liệu web vẫn ở IndexedDB, tách biệt với SQLite trên app native. Không lấy dữ liệu khách hay đồng bộ phiên. Thanh toán chỉ để thử. Không bật tự động in; nút in mở hộp thoại trình duyệt.
