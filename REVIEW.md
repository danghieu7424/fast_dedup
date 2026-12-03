# Tình trạng repository

- Phiên bản hiện tại: `0.4.0`.
- `cargo fmt --all -- --check`: đạt.
- `cargo test --workspace`: đạt, 5 kiểm thử.
- `cargo clippy --workspace --all-targets -- -D warnings`: đạt.
- `cargo build --release --target-dir target/release-0.4.0`: đạt; tệp chạy thử tại `target/release-0.4.0/release/fast_dedup.exe`.
- `cargo audit`: chưa đạt; 2 advisory mức cao (`RUSTSEC-2026-0194`, `RUSTSEC-2026-0195`) cho `quick-xml 0.30.0` qua nhánh accessibility Linux của `eframe 0.31.1`; thêm 8 cảnh báo crate không còn được duy trì.
- Giao diện hỗ trợ font hệ thống dự phòng cho chữ Trung/emoji, tiến độ quét theo giai đoạn, vùng cuộn kết quả riêng và thu gọn bộ chọn thư mục sau khi quét.
- Tệp chỉ được chuyển vào Thùng rác sau xác nhận; không có thao tác xóa vĩnh viễn. Xem [README.md](./README.md).
- Chưa có báo cáo đánh giá định lượng mới cho phiên bản này.
