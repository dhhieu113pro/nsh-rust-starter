# Vie POS web · Native Shell

Thử nghiệm chạy **cùng UI Rust/NSH** với app native. Manifest này trỏ vào `../src/lib.rs`; danh mục, giỏ, tùy chọn, giữ đơn, thanh toán mô phỏng, in thử và giao diện sáng/tối đi qua cùng mã Rust. Không có UI React/Lit hay API thu tiền.

Cài NSH CLI 0.10.1, Rust có target `wasm32-unknown-unknown`, Clang, llvm-ar và CLI `wasm-bindgen` 0.2.129 (khớp Cargo.lock). Từ thư mục này:

```sh
cargo check --locked --target wasm32-unknown-unknown
nsh package --target web
```

Kiểm tra gói tĩnh bằng máy chủ HTTP với MIME `application/wasm`. Không mở trực tiếp bằng `file://`.

Bản thử dùng SQLite trong bộ nhớ để kiểm tra đầy đủ quầy. Đơn thử và cài đặt bị xóa khi tải lại. Chưa tích hợp lưu bền trong browser hoặc PWA offline sau khi tải lại; chưa thay bản đang chạy ở vieai.dev/pos. Không dùng dữ liệu khách thật.
