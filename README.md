# Quản Lý Bệnh Nhân & Thuốc Offline — Phương Án B (Tauri v2 + Rust + SQLite Static)

Phần mềm quản lý phòng khám chạy **100% Offline** với **cửa sổ Desktop Native (Tauri v2)**, biên dịch sẵn **SQLite tĩnh (`rusqlite` bundled)** bên trong 1 file `.exe` gọn nhẹ (~8.8 MB), tối ưu cho **Windows 10 / Windows 11**.

## Điểm nổi bật
- **Cửa sổ phần mềm độc lập gọn gàng**: Không mở cửa sổ đen, không cần trình duyệt, giao tiếp trực tiếp qua Rust IPC.
- **1 file `.exe` portable (`ClinicOffline-Tauri.exe`)**: Tự tạo/nâng cấp `data/clinic.db` (SQLite WAL mode) kèm sẵn **104 địa danh cũ trước 2025**, **43 thuốc chuẩn hóa** và **13 Combo thuốc hay dùng nhất**.
- **Chọn Combo thuốc 1 chạm & Quản lý Combo**: Bấm 1 nút điền sẵn cụm thuốc + số lượng (VD: `Cefa 15 + Melo 10 + Pred 10`, `Levo 100 (60) + Methi (60)`...), tùy biến dễ dàng trong **Tab 4**.
- **Ưu tiên `TK` thông minh cho bệnh nhân cũ**: Tự điền thông tin cũ + tự gợi ý **`TK` theo triệu chứng gần nhất** (tự ưu tiên `TK thay băng` nếu lần trước vừa mổ/tiểu phẫu) + các nút chọn nhanh (`TK thay băng`, `TK lấy thuốc`, `TK lấy KQ FNA/GPB`, **`Dùng lại đơn thuốc lần trước`**).
- **Lưu trữ 2 lớp + Mã hóa AES-256-GCM**: SQLite (`clinic.db`) + tự động phân mảnh JSON theo tháng/năm (`data/json/YYYY/YYYY-MM.json`) + mở khóa/xuất gói mã hóa `data/clinic_data.enc` tương thích 100% với bản Go.

## Tải file chạy ngay (`.exe` / `.zip`)
Vào mục **Releases** -> chọn bản mới nhất (`v1.6.0`):
- Tải **`ClinicOffline-Tauri-v1.6.0-ReadyToUse.zip`** (có sẵn `.exe` + dữ liệu mã hóa AES-256 `data/clinic_data.enc`, giải nén và nhập mật khẩu phòng khám 1 lần đầu là dùng ngay).
- Hoặc tải riêng **`ClinicOffline-Tauri.exe`** nếu muốn cập nhật file chạy và giữ nguyên database cũ (`data/clinic.db`).

> **Hướng dẫn tải từ GitHub & sử dụng từng bước có hình minh họa:** Xem trực tiếp tại [HUONG_DAN_SU_DUNG.md](HUONG_DAN_SU_DUNG.md).

---

## Lịch sử thay đổi (Changelog)

### `17/12/2026` — `v1.6.0` (Từ khóa bệnh Tự học + Quản lý chủ động ở Tab 4 & Hướng dẫn có hình trên GitHub)
- **Kết hợp Tự học + Chủ động cho Từ khóa Phương pháp & Cơ quan (`symptom_keywords`, tự nâng cấp DB `user_version = 3`):**
  - **Tự động học (Auto-learn):** Khi lưu lượt khám với một loại bệnh mới xuất hiện từ **2 lượt khám trở lên**, hệ thống tự động học và thêm nút mới vào khung chọn nhanh (hiển thị ngay, đánh dấu nhãn `Tự học` ở Tab 4).
  - **Quản lý chủ động ở Tab 4 (`QUẢN LÝ TỪ KHÓA PHƯƠNG PHÁP & CƠ QUAN / LOẠI BỆNH`):** Thêm/sửa/xóa tay bất kỳ từ khóa nào (từ khóa đã xóa được đánh dấu `is_hidden = 1` nên **không bao giờ tự hiện lại**), kèm nút **`Quét từ khóa mới từ sổ khám`** liệt kê các bệnh lặp lại (≥ 2 lượt) để bấm `+ Thêm ngay` 1 chạm.
  - Bổ sung phím tắt **`Sửa / Thêm từ khóa`** ngay trên khung Khám bệnh (Tab 1).
- **Cập nhật [HUONG_DAN_SU_DUNG.md](HUONG_DAN_SU_DUNG.md) trực quan có hình minh họa (`docs/images/`):** Xem hướng dẫn tải từ GitHub, giải nén, vượt Windows SmartScreen, mở khóa `.enc` và sử dụng ngay trực tiếp trên GitHub.

### `17/12/2026` — `v1.5.0` (Bộ từ khóa Phương pháp & Cơ quan/Bệnh 1 chạm cho cả BN mới & BN cũ)
- **Bộ từ khóa Khám bệnh 2 tầng (luôn sẵn sàng cho cả BN mới & BN cũ, ở cả Form Nhập mới lẫn Hộp Sửa):**
  - **Hàng Phương pháp:** Chuyển nhanh **`Khám (BN mới)`** / **`TK (Tái khám)`** + 13 phương pháp phổ biến nhất từ dữ liệu thực tế (`thay băng`, `lấy thuốc`, `mổ`, `cắt chỉ`, `FNA`, `lấy KQ FNA`, `gởi GPB`, `lấy KQ GPB`, `lấy KQ HMMD`, `hút dịch`, `sau mổ`, `siêu âm`, `tư vấn mổ BV`) + tùy chọn **`Nối thêm (+)`** (VD: `Mổ u lưng + gởi GPB`).
  - **Hàng Cơ quan / Loại bệnh:** 34 từ khóa phân màu theo 3 nhóm (**Nhóm K**: `K vú`, `K phổi`, `K tuyến giáp`, `K tử cung`, `K trực tràng`, `K đại tràng`...; **Nhóm Tuyến giáp / Cổ / Hạch**: `tuyến giáp`, `bướu cổ`, `u hạch nách`, `hạch cổ`...; **Nhóm U / Bộ phận**: `u vú`, `u nách`, `u lưng`, `u môi bé`, `u đùi`...) kèm ô **lọc nhanh không dấu** (`phoi`, `nach`, `moi`, `giap`...).
- **Tự trích cơ quan gần nhất cho Bệnh nhân cũ (`recent_symptoms`):**
  - Nâng cấp command `search_patients` trả kèm lịch sử tối đa 6 triệu chứng gần nhất của bệnh nhân (hỗ trợ chuẩn cả tiền tố viết tắt `Tkhám`).
  - Khi chọn BN cũ (VD: `Hoàng Thị Bích Liên`): khung xanh trên cùng ưu tiên hiện **`TK u môi bé (Ưu tiên)`** + các **cơ quan gần nhất của chính BN đó** (`u môi bé (gần nhất)`, `u đùi`...) + **`Dùng lại đơn thuốc lần trước`**, đồng thời giữ đầy đủ bảng Phương pháp & Cơ quan bên dưới để bấm 1 chạm ghép ngay (VD bấm `thay băng` → `TK thay băng u môi bé`).

### `17/12/2026` — `v1.4.0` (Tối ưu thao tác nhập liệu: Combo thuốc & Tự gợi ý TK)
- **Combo thuốc 1 chạm (`drug_combos`, tự động nâng cấp DB `user_version = 2`):**
  - Thống kê trực tiếp từ **3.546 lượt khám thực tế** (1.410 đơn có thuốc) và tích hợp sẵn **13 combo hay dùng nhất** (phủ ~84% tổng số đơn):
    1. `Cefa 15 + Melo 10 + Pred 10` *(582 lần — 41.3%)*
    2. `Levo 50 (30) + Methi (30)` *(90 lần — 6.4%)*
    3. `Levo 100 (60) + Methi (60)` *(86 lần — 6.1%)*
    4. `Levo 100 (90) + Methi (90)` *(85 lần — 6.0%)*
    5. `Nolvadex 10 (30) + Methi (30)` *(73 lần — 5.2%)*
    6. `Levo 100 (30) + Methi (30)` *(40 lần — 2.8%)*
    7. `Levo 50 (60) + Methi (60)` *(33 lần — 2.3%)*
    8. `Nolvadex 20 (90) + Methi (90)` *(20 lần — 1.4%)*
    9. `Nolvadex 20 (30) + Methi (30)` *(7 lần — 0.5%)*
    10. `Thyrozol 10 (60) + Methi (30)` *(19 lần cả cụm Thyrozol 10 — 1.3%)*
    11. `Cefa 15 + Melo 10 + Pred 10 + Effralgan 6` *(11 lần — 0.8%)*
    12. `Melo 10 + Pred 10` *(13 lần — 0.9%)*
    13. `Men 1 + Tảo 1` *(27 lần — 1.9%)*
  - Hiển thị thanh nút chọn Combo 1 chạm ở cả **Form Nhập mới** (có tùy chọn **Cộng thêm**) và **Hộp Sửa**.
  - Thêm mục **Quản lý Combo thuốc hay dùng** trong **Tab 4**: cho phép thêm mới, chỉnh sửa tên/thuốc/số lượng, sắp xếp thứ tự, xóa combo và bấm **Thống kê combo từ dữ liệu khám thực tế**.
- **Ưu tiên `TK` thông minh cho bệnh nhân cũ:**
  - Nâng cấp command `search_patients` trả kèm số lần khám, ngày khám gần nhất, triệu chứng gần nhất và đơn thuốc gần nhất.
  - Khi chọn bệnh nhân cũ: tự động ưu tiên điền **`TK` theo triệu chứng gần nhất** (tự gợi ý **`TK thay băng`** nếu lần trước có mổ/tiểu phẫu) và hiện dải nút chọn nhanh (`TK [gần nhất]`, `TK thay băng`, `TK lấy thuốc`, `TK lấy KQ FNA`, `TK lấy KQ GPB`, **`Dùng lại đơn thuốc lần trước`**).

### `14/12/2026` — `v1.3.0` (Mã hóa dữ liệu AES-256-GCM & Mở khóa 1 lần)
- Bổ sung chuẩn mã hóa **AES-256-GCM + PBKDF2-HMAC-SHA256 + Gzip (`CLNCENC1`)** tương thích chéo giữa bản Go và Tauri v2.
- Tự động hiện hộp thoại mở khóa khi có `data/clinic_data.enc` trên máy mới; bổ sung nút **Xuất file mã hóa (`.enc`)** và **Mở khóa dữ liệu (`.enc`)** trong Tab 4.
- Gộp thêm 876 lượt khám sổ viết tay (`14/05/2026 – 16/11/2026`), nâng tổng dữ liệu lên **3.546 lượt khám**.

### `03/12/2026` — `v1.2.0` (Giao diện chọn thuốc chuyên nghiệp & Tìm BN khi sửa)
- Chuyển ô nhập thuốc từ textarea tự do sang bảng chọn **Tên thuốc (`<select>`) + Số lượng (`<input type="number">`) + `+ Thêm thuốc`** đồng bộ ở Nhập mới, Sửa và Nhập kho.
- Bổ sung tìm kiếm & tự điền bệnh nhân cũ ngay trong hộp **Chỉnh sửa thông tin khám bệnh**.

### `02/12/2026` — `v1.0.0` & `v1.1.0` (Phát hành Offline SQLite & Phân mảnh JSON tháng/năm)
- Ra mắt ứng dụng Desktop Native Tauri v2 + Rust SQLite tĩnh (`8.5 MB`), phân trang 50 dòng/trang, tìm kiếm tiếng Việt không dấu `< 5ms`, báo cáo tháng/năm `< 1ms`.
- Bổ sung kiến trúc 2 lớp: tự động phân mảnh và đồng bộ `data/json/YYYY/YYYY-MM.json` theo tháng/năm + bộ tách nhiều thuốc trên cùng 1 dòng.

---

## Tự biên dịch từ mã nguồn
```powershell
cd src-tauri
cargo build --release
# File ket qua: src-tauri/target/release/clinic-offline-tauri.exe
```
