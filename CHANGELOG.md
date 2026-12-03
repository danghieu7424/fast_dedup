# Nhật ký thay đổi

Các thay đổi đáng chú ý của dự án được ghi lại tại đây.

## [Unreleased]

### Thêm

- Thêm giao diện desktop `eframe/egui` tiếng Việt để quét thư mục, tìm và lọc nhóm tệp trùng theo tên/đường dẫn hoặc định dạng.
- Hiển thị tên, đường dẫn đầy đủ, dung lượng và cảnh báo đường dẫn nhạy cảm cho từng tệp; không cung cấp thao tác xóa.
- Tách nhãn giao diện, mô hình dữ liệu, chức năng quét và các lớp thành phần UI theo mô-đun.
- Bổ sung kiểm thử cho quét tệp trùng và đường dẫn thư mục không hợp lệ.

### Thay đổi

- Chuyển manifest sang Rust edition 2024 và phiên bản `0.2.0`; đưa chức năng quét vào tác vụ nền để giao diện tiếp tục phản hồi.
