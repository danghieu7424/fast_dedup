# Fast Dedup

Ứng dụng desktop Rust dùng `eframe/egui` để tìm tệp có nội dung trùng lặp. Giao diện dùng font Segoe UI cùng font hệ thống dự phòng cho chữ Trung và emoji; nhãn giao diện và tên phân loại tập trung trong `src/shared/i18n.rs`.

## Môi trường phát triển

- Rust stable và Cargo hỗ trợ edition 2024 (Rust 1.85 trở lên).
- Windows: cài Visual Studio Build Tools với workload **Desktop development with C++**, target `x86_64-pc-windows-msvc` và chạy Cargo từ Developer PowerShell/Command Prompt hoặc sau khi nạp `vcvars64.bat`.
- Không yêu cầu `CARGO_HOME` tùy chỉnh.

```powershell
rustup target add x86_64-pc-windows-msvc
cargo run
```

Chọn thư mục trong ứng dụng hoặc nhập đường dẫn rồi nhấn **Bắt đầu quét**. Chọn thư mục cụ thể thay vì quét cả ổ đĩa để giảm thời gian duyệt. Có thể lọc kết quả theo tên/đường dẫn và định dạng, chọn từng tệp trùng, mở vị trí trong File Explorer hoặc chuyển tệp được chọn vào Thùng rác sau khi xác nhận. Khi quét xong, phần chọn thư mục được thu gọn; nhấn **Quét mục khác** để mở lại.

## Cấu trúc mô-đun

| Thư mục / tệp | Trách nhiệm |
| --- | --- |
| `src/main.rs` | Khởi tạo cửa sổ eGUI và giao diện |
| `src/app/` | Trạng thái ứng dụng và điều phối quét nền |
| `src/pages/` | Màn hình kết quả trùng lặp |
| `src/entities/` | Mô hình dữ liệu tệp, nhóm trùng và báo cáo quét |
| `src/features/scan/` | Duyệt thư mục, lọc theo kích thước, hash mẫu và hash toàn phần |
| `src/features/file_actions.rs` | Mở vị trí trong File Explorer và chuyển tệp vào Thùng rác |
| `src/shared/i18n.rs` | Nhãn giao diện và tên phân loại có thể bản địa hóa |
| `src/shared/ui/atoms/` | Thành phần UI cơ bản |
| `src/shared/ui/molecules/` | Thành phần UI kết hợp như thẻ thống kê |
| `src/shared/ui/organisms/` | Khối giao diện độc lập như thông báo an toàn |
| `src/shared/ui/templates/` | Khung bố cục màn hình dùng chung |
| `src/shared/ui/theme.rs` | Màu sắc và kiểu eGUI |

## Giới hạn hiện tại

- Chuyển tệp đã chọn vào Thùng rác cần xác nhận; ứng dụng không xóa vĩnh viễn.
- Đường dẫn tệp được hiển thị đầy đủ cùng tên, dung lượng và phân loại.
- Liên kết tượng trưng không được theo dõi. Tệp 0 byte được tính vào số đã quét nhưng không đưa vào tìm trùng.
- Nếu không thể duyệt thư mục hoặc đọc một tệp, lần quét dừng và hiển thị lỗi; chưa có cơ chế bỏ qua lỗi theo từng tệp.
- Khi duyệt cây thư mục, giao diện hiển thị số tệp đã xử lý; khi băm, giao diện hiển thị tiến độ của từng giai đoạn.
- Danh sách kết quả có vùng cuộn riêng, không làm kéo dài toàn bộ trang sau khi quét.
- Chưa có hủy quét, lưu kết quả hoặc cấu hình giới hạn luồng I/O cho HDD.

## Kiểm tra chất lượng

```powershell
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo audit
```
