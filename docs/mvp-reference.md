# Vie POS: đối chiếu demo và phạm vi MVP

Tham chiếu: [clip giới thiệu của Bàn Cờ Số](https://www.tiktok.com/@ban.co.so/video/7720206916529507592). Chỉ ghi các màn hình và hành vi nhìn thấy, không coi số liệu hoặc hình ảnh minh hoạ trong clip là dữ liệu thật.

| Mốc gần đúng | Màn hình / hành vi nhìn thấy |
|---|---|
| 0–5 giây, 13 giây | Chọn Nhân viên hoặc Chủ quán, nhập PIN 6 số với bàn phím số và nút xoá, xác nhận đăng nhập. Tên và vai trò hiện sau khi vào. |
| 7 giây | Bán hàng: tìm tên/mã món, lọc nhóm, lưới món ảnh/giá, nút thêm, số lượng trên thẻ, giỏ và thanh toán. Clip không xác minh giao dịch thật. |
| 11 giây | Doanh thu ca của tôi: tên ca, số đơn, tổng tiền, phân tách tiền mặt và chuyển khoản/QR, danh sách đơn trong ca và gợi ý đối soát cuối ca. |
| 17–19 giây | Tổng quan: hôm nay/7 ngày/30 ngày, doanh thu, số đơn, giá trị trung bình, lãi gộp, đồ thị theo giờ, món bán chạy, tỷ trọng kênh. |
| 21 giây | Bảng đơn có mã, giờ, món, kênh và tổng; nhãn đồng bộ Google Sheets trong demo. |
| 23 giây | Kho nguyên liệu, lượng tồn/định mức, cảnh báo sắp hết, giá trị tồn, hao hụt; demo minh hoạ tự trừ kho và tạo phiếu nhập. |
| 25 giây | Ma trận quyền và mã đăng nhập, thêm nhân viên, danh sách người dùng/ca và PIN được che. Trong clip, Chủ quán có đủ quyền; Quản lý ca xem thêm Tổng quan, Sheets, Kho nhưng không quản lý quyền; Nhân viên chỉ Bán hàng và Doanh thu ca. |

## MVP SQLite, không phụ thuộc mạng

1. Giữ cấu trúc đăng nhập với thẻ vai trò, PIN che và bàn phím số. Dùng nhận diện Vie POS, không sao chép thương hiệu hay ảnh món trong clip.
2. Danh mục món, tìm/lọc, giỏ nhiều món, xác nhận thanh toán tiền mặt hoặc chuyển khoản/QR **đã nhận** (không giả định tích hợp cổng thanh toán), lịch sử đơn và doanh thu theo ca. Lưu SQLite và kiểm thử mở lại.
3. Ba vai trò của Vie POS: Quản lý, Nhân viên, Kế toán. Đề xuất ban đầu: Quản lý quản trị và xem tổng quan; Nhân viên bán hàng và xem doanh thu ca mình; Kế toán xem/đối soát/xuất số liệu, không sửa đơn hay quyền. Kế toán là yêu cầu của Vie POS, không xuất hiện trong clip. Cần chốt có tách Chủ quán và Quản lý ca hay không. Quyền phải được kiểm tra ở thao tác dữ liệu, không chỉ ẩn nút.
4. Tổng quan nâng cao (lãi gộp chỉ khi có giá vốn), kho tự trừ/phiếu nhập là các phần trong demo cần lên tiếp, không báo đã có trong MVP hiện tại.
5. Bảng đơn đọc từ SQLite ở MVP. Supabase là tùy chọn sao lưu và khôi phục về sau, không cần mạng để bán và không mặc định đồng bộ nhiều thiết bị. Không kết nối Google Sheets hay đưa dữ liệu thật lên cloud trong vòng này.

Báo cáo mỗi vòng: bản build/commit, test luồng người dùng, và video chạy app thật. Ghi rõ máy thật, giả lập hay cửa sổ native trên máy Linux ảo; không dùng video log thay bằng chứng UI.
