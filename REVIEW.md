# Tình trạng repository

- `cargo fmt --all -- --check`: đạt.
- `cargo test --workspace`: đạt, 2 kiểm thử.
- `cargo clippy --workspace --all-targets -- -D warnings`: đạt.
- `cargo build --release`: đạt với phiên bản `0.2.1`.
- `cargo audit`: chưa đạt; 2 advisory mức cao (`RUSTSEC-2026-0194`, `RUSTSEC-2026-0195`) cho `quick-xml 0.30.0` qua nhánh accessibility Linux của `eframe 0.31.1`; thêm 8 cảnh báo crate không còn được duy trì.
- Giao diện nạp Segoe UI và hiển thị tiến độ duyệt/băm theo giai đoạn.
- Giới hạn chức năng: chỉ quét/lọc, không xóa hoặc sửa tệp; xem [README.md](./README.md).
