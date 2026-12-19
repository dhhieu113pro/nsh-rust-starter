# NSH Rust Starter
Mẫu thử [Native Shell](https://github.com/longbridge/nsh) 0.10.1, riêng với Vie-app. Một màn hình Rust dùng nút của NSH để kiểm tra thao tác bấm và cập nhật giao diện. TSX chỉ dùng để kiểm thử, không phải UI của app.

## Chạy và kiểm thử
Cài [Rust](https://rustup.rs/) và [NSH CLI](https://nsh.dev/docs/installation/) cùng phiên bản với các thư viện NSH trong Cargo.toml. Chạy các lệnh dưới đây tại thư mục repo:

```sh
nsh --version
nsh test
```

Bài test mở màn hình, kiểm tra Count: 0, bấm Tap hai lần và xác nhận Count: 2. Nếu muốn chạy trực tiếp bằng Cargo trên desktop, dùng `cargo run --features desktop` (cần thư viện của hệ điều hành). Mặc định đây là test không cần mở cửa sổ (headless), không thay thế test cài và chạy trên thiết bị.

## Đóng gói và chạy
| Nền tảng | Lệnh | Điều kiện |
|---|---|---|
| Windows | `nsh package --target windows --run` | Windows, Visual Studio Build Tools với C++ |
| Android | `nsh package --target android --run` | JDK, Android SDK + NDK và máy/giả lập hiện trong adb |
| iOS | `nsh package --target ios-simulator --run` | Mac có Xcode và iOS Simulator |

Trên mỗi nền tảng: mở app → bấm Tap hai lần → xác nhận Count: 2 → đóng và mở lại để xác nhận Count: 0. Đây là app thử, chưa lưu bộ đếm. Bản iPhone thật cần chữ ký và provisioning profile. Android APK thử nghiệm không phải bản Google Play. Xem [hướng dẫn đóng gói](https://nsh.dev/docs/packaging/).

GitHub Actions chạy kiểm thử headless và tạo gói Windows, Android và iOS Simulator. Tải gói ở mục Artifacts của từng run thành công; không phát hành lên store.
