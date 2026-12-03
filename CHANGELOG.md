# Nhật ký thay đổi

Các thay đổi đáng chú ý của dự án được ghi lại tại đây.

## [Unreleased]

### Thêm

- Thêm giao diện desktop `eframe/egui` tiếng Việt để quét thư mục, tìm và lọc nhóm tệp trùng theo tên/đường dẫn hoặc định dạng.
- Hiển thị tên, đường dẫn đầy đủ, dung lượng và cảnh báo đường dẫn nhạy cảm cho từng tệp; hỗ trợ chọn tệp, mở vị trí và chuyển tệp đã xác nhận vào Thùng rác.
- Tách nhãn giao diện, mô hình dữ liệu, chức năng quét và các lớp thành phần UI theo mô-đun.
- Bổ sung kiểm thử cho quét tệp trùng và đường dẫn thư mục không hợp lệ.
- Nạp font Segoe UI trên Windows để hiển thị tiếng Việt; thêm tiến độ riêng cho duyệt thư mục, băm mẫu và xác minh nội dung.
- Bổ sung font dự phòng chữ Trung/emoji và giữ danh sách kết quả trong vùng cuộn riêng để không đẩy bố cục trang.

### Thay đổi

- Chuyển manifest sang Rust edition 2024 và phiên bản `0.2.0`; đưa chức năng quét vào tác vụ nền để giao diện tiếp tục phản hồi.
- Tăng phiên bản vá lên `0.2.2`, băm song song trên toàn bộ ứng viên và hiển thị bộ đếm trong lúc quét.
- Tăng kích thước tối thiểu cửa sổ và định khung vùng kết quả để danh sách dễ xem, thao tác hơn.
- Sau khi quét xong, thu gọn bộ chọn thư mục thành thông tin tóm tắt và nút mở lại; các thẻ chọn thư mục và bộ lọc phủ toàn chiều ngang.

### Sửa

- Làm rõ chức năng lọc tên/đường dẫn và tăng tương phản khung nhập từ khóa.
- Giữ thanh cuộn danh sách kết quả ở trạng thái rõ nét và tăng bề rộng để dễ kéo.
