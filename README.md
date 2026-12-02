# Quản Lý Bệnh Nhân & Thuốc Offline — Phương Án B (Tauri v2 + Rust + SQLite Static)

Phần mềm quản lý phòng khám chạy **100% Offline** với **cửa sổ Desktop Native (Tauri v2)**, biên dịch sẵn **SQLite tĩnh (`rusqlite` bundled)** bên trong 1 file `.exe` gọn nhẹ, tối ưu cho **Windows 10 / Windows 11**.

## Điểm nổi bật
- **Cửa sổ phần mềm độc lập gọn gàng**: Không mở cửa sổ đen, không cần mở trình duyệt, không cần cổng mạng nội bộ (giao tiếp trực tiếp qua Rust IPC).
- **1 file `.exe` portable (`ClinicOffline-Tauri.exe`)**: Copy sang máy Windows 10/11 khác mở lên là tự tạo `data/clinic.db` mới, tự nạp sẵn **104 địa danh cũ trước 2025** (63 tỉnh thành + Đồng Nai + 30 phường Biên Hòa) và **43 thuốc chuẩn hóa**.
- **Siêu nhanh & chính xác tuyệt đối**:
  - Phân trang 50 dòng/trang từ SQLite WAL mode, tìm kiếm tiếng Việt không dấu `< 5ms`.
  - Báo cáo **Tổng thuốc Tháng / Cả Năm `< 1ms`** bằng bảng rollup `monthly_drug_stats` + SQLite Triggers.
  - Tính **Phần dư tồn kho (`Nhập - Xuất`)** bằng 1 truy vấn SQL CTE duy nhất (không lỗi lệch số).
- **Đầy đủ công cụ**: Import CSV từ Google Sheet cũ, Quản lý danh mục thuốc, Xuất ảnh PNG không cần CDN, Sao lưu 1 chạm (`VACUUM INTO`).

## Tải file chạy ngay (`.exe`)
Xem mục **Releases** bên phải (hoặc tải trực tiếp file `ClinicOffline-Tauri.exe` trong bản phát hành mới nhất), đặt vào thư mục riêng (ví dụ `D:\PhongKham\`) rồi bấm đúp để chạy.

> Xem hướng dẫn sử dụng chi tiết, dễ hiểu tại [HUONG_DAN_SU_DUNG.md](HUONG_DAN_SU_DUNG.md).

## Tự biên dịch từ mã nguồn (Dành cho lập trình viên)
Yêu cầu: Rust toolchain + Visual Studio C++ Build Tools (Windows 10/11 đã có sẵn WebView2).
```powershell
cd src-tauri
cargo build --release
# File ket qua nam tai: src-tauri/target/release/clinic-offline-tauri.exe
```
