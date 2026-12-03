# Tình trạng repository

- `cargo fmt --all -- --check`: đạt.
- `cargo test --workspace`: đạt, 3 kiểm thử.
- `cargo clippy --workspace --all-targets -- -D warnings`: đạt.
- `cargo build --release`: đạt với phiên bản `0.2.2`.
- `cargo audit`: chưa đạt; 2 advisory mức cao (`RUSTSEC-2026-0194`, `RUSTSEC-2026-0195`) cho `quick-xml 0.30.0` qua nhánh accessibility Linux của `eframe 0.31.1`; thêm 8 cảnh báo crate không còn được duy trì.
- Giao diện nạp font hệ thống dự phòng cho chữ Trung/emoji, hiển thị tiến độ duyệt/băm theo giai đoạn và cuộn danh sách kết quả trong vùng riêng.
- Giới hạn chức năng: chỉ quét/lọc, không xóa hoặc sửa tệp; xem [README.md](./README.md).
