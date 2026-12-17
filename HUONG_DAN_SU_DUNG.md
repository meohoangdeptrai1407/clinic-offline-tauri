# Hướng Dẫn Tải Từ GitHub & Sử Dụng Phần Mềm Phòng Khám Offline (`v1.6.0`)

Tài liệu trực quan từng bước giúp bạn **tải phần mềm từ GitHub, cài đặt trên máy tính Windows mới bất kỳ** (không cần cài thêm Python, SQLite hay thư viện phụ nào) và sử dụng nhanh tất cả các tính năng tối ưu mới nhất (`v1.6.0`).

---

## Mục lục nhanh
1. [Bước 1 & 2: Tải phần mềm từ GitHub Releases](#bước-1--2-tải-phần-mềm-từ-github-releases)
2. [Bước 3 & 4: Giải nén file ZIP & Vượt bảng xanh Windows SmartScreen](#bước-3--4-giải-nén-file-zip--vượt-bảng-xanh-windows-smartscreen)
3. [Bước 5 & 6: Mở khóa gói dữ liệu mã hóa `clinic_data.enc` (chỉ 1 lần đầu)](#bước-5--6-mở-khóa-gói-dữ-liệu-mã-hóa-clinic_dataenc-chỉ-1-lần-đầu)
4. [Bước 7: Nhập khám siêu nhanh hàng ngày (Gợi ý TK + Từ khóa Phương pháp/Cơ quan + Combo thuốc 1 chạm)](#bước-7-nhập-khám-siêu-nhanh-hàng-ngày-tab-1)
5. [Bước 8: Tự học & Quản lý Từ khóa bệnh mới, Combo thuốc và Chuyển dữ liệu sang máy khác (Tab 4)](#bước-8-tự-học--quản-lý-từ-khóa-combo-thuốc--chuyển-dữ-liệu-tab-4)
6. [Xử lý nhanh các tình huống hay gặp](#xử-lý-nhanh-các-tình-huống-hay-gặp)

---

## Bước 1 & 2: Tải phần mềm từ GitHub Releases

### Chọn phiên bản phù hợp:
- **Bản Go (Khuyên dùng cho mọi máy cũ/mới):** https://github.com/meohoangdeptrai1407/clinic-offline-go/releases/latest
- **Bản Tauri v2 (Cửa sổ desktop riêng, Win 10/11):** https://github.com/meohoangdeptrai1407/clinic-offline-tauri/releases/latest

### Bước 1 — Vào mục **Releases (`Latest`)** ở cột bên phải trang GitHub:
![Bước 1: Bấm vào mục Releases Latest ở cột bên phải trên GitHub](docs/images/step1_github_repo.png)

### Bước 2 — Kéo xuống mục **Assets** và chọn đúng file cần tải:
- **Máy mới hoàn toàn (chưa có dữ liệu):** Tải file **`...-ReadyToUse.zip`** (khung đỏ — đã đóng gói sẵn file `.exe` + gói dữ liệu mã hóa `data/clinic_data.enc`).
- **Máy đã đang dùng bản cũ (đã có sẵn `data/clinic.db`):** Chỉ cần tải riêng file **`.exe`** (khung xanh) rồi chép đè lên file `.exe` cũ — toàn bộ dữ liệu cũ được giữ nguyên 100% và tự động nâng cấp cấu trúc bảng.

![Bước 2: Chọn tải file ReadyToUse.zip hoặc riêng file exe trong mục Assets](docs/images/step2_github_assets.png)

---

## Bước 3 & 4: Giải nén file ZIP & Vượt bảng xanh Windows SmartScreen

### Bước 3 — Giải nén đúng cách (`Extract All`)
1. Mở thư mục **Downloads**, **click chuột phải** vào file `.zip` vừa tải → chọn **Extract All...** (*Giải nén tất cả...*).
2. Giải nén ra một thư mục cố định (ví dụ `D:\PhongKham\`).
3. Kiểm tra thư mục sau khi giải nén có đủ file `.exe` nằm cạnh thư mục `data\clinic_data.enc`, sau đó **nhấp đúp vào file `.exe`** để chạy.
> **Lưu ý quan trọng:** Không nhấp đúp chạy `.exe` trực tiếp bên trong cửa sổ nén `.zip`!

### Bước 4 — Nếu Windows hiện bảng xanh *"Windows protected your PC"* (chỉ hỏi 1 lần đầu trên máy mới)
1. Bấm vào dòng **`More info`** (*Thông tin thêm*).
2. Bấm vào nút **`Run anyway`** (*Vẫn chạy*).

![Bước 3 và 4: Giải nén Extract All và vượt cảnh báo Windows SmartScreen](docs/images/step3_extract_smartscreen.png)

---

## Bước 5 & 6: Mở khóa gói dữ liệu mã hóa `clinic_data.enc` (chỉ 1 lần đầu)

Khi mở phần mềm lần đầu trên máy mới (chưa có `data/clinic.db`), hộp thoại **Mở khóa dữ liệu bệnh nhân đã mã hóa (.enc)** sẽ tự động hiện lên:
1. **Bước 5:** Nhập **mật khẩu phòng khám** vào ô mật khẩu.
2. **Bước 6:** Bấm nút **`Giải mã & Mở dữ liệu`**.

Phần mềm sẽ giải mã toàn bộ hồ sơ bệnh nhân, 13 combo thuốc và 47 từ khóa chuẩn vào `data/clinic.db`. **Từ lần mở máy sau sẽ vào thẳng phần mềm mà không cần nhập mật khẩu nữa.**

*(Với **Bản Go**, hãy giữ cửa sổ màu đen nhỏ mở ở dưới thanh taskbar trong khi sử dụng trình duyệt; đóng cửa sổ đen = tắt phần mềm.)*

![Bước 5 và 6: Nhập mật khẩu giải mã clinic_data.enc lần đầu tiên](docs/images/step4_unlock_enc.png)

---

## Bước 7: Nhập khám siêu nhanh hàng ngày (Tab 1)

1. **Tìm bệnh nhân cũ:** Gõ tên (không cần gõ dấu) hoặc SĐT vào ô **Họ và tên người khám** → bấm **`Tìm`** → chọn trong danh sách.
2. **Khung ưu tiên Bệnh nhân cũ (màu xanh):**
   - Tự động chuyển sang **`TK`** và ưu tiên triệu chứng gần nhất (tự gợi ý **`TK thay băng`** nếu lần trước vừa mổ/tiểu phẫu).
   - Tự trích **các cơ quan gần nhất của chính bệnh nhân đó** (nút màu cam, vd `u môi bé (gần nhất)`, `u lưng`) và kèm nút **`Dùng lại đơn thuốc lần trước`**.
3. **Khung Từ khóa Phương pháp & Cơ quan (luôn sẵn sàng cho cả BN mới & BN cũ):**
   - **Loại khám & Phương pháp:** Chuyển nhanh `Khám (BN mới)` / `TK (Tái khám)` + bấm 1 chạm `thay băng`, `lấy thuốc`, `mổ`, `cắt chỉ`, `FNA`, `lấy KQ FNA`, `gởi GPB`, `lấy KQ GPB`, `hút dịch`... (tích **`Nối thêm (+)`** để ghép nhiều mục như `Mổ u lưng + gởi GPB`).
   - **Cơ quan / Loại bệnh:** Phân màu rõ theo 3 nhóm (**Nhóm K** màu đỏ, **Tuyến giáp / Cổ / Hạch** màu tím, **U / Bộ phận** màu xanh ngọc) + ô **lọc nhanh không dấu** (`phoi`, `nach`, `moi`, `giap`...).
   - **Ví dụ thao tác 1 chạm:** Khi đã chọn BN cũ có `u môi bé`, chỉ cần bấm **`thay băng`** → ô tự ghép ngay **`TK thay băng u môi bé`**!
4. **Combo thuốc 1 chạm:** Bấm 1 nút combo (vd `Cefa 15 + Melo 10 + Pred 10`) để điền đủ thuốc + số lượng (tích **`Cộng thêm`** nếu muốn ghép thêm combo khác), rồi bấm **`Gửi đi`** để lưu.

![Bước 7: Nhập khám nhanh với gợi ý TK, Từ khóa Phương pháp/Cơ quan và Combo thuốc 1 chạm](docs/images/step5_tab1_usage.png)

---

## Bước 8: Tự học & Quản lý Từ khóa, Combo thuốc & Chuyển dữ liệu (Tab 4)

Chuyển sang tab **`4. Danh Mục & Dữ Liệu`**:

### A. Từ khóa bệnh mới — Kết hợp Tự động học + Chủ động chỉnh sửa
- **Tự động học (không cần bấm nút):** Khi bạn nhập một loại bệnh mới (chưa có trong khung từ khóa) xuất hiện từ **2 lượt khám trở lên**, hệ thống **tự động học** và thêm nút đó vào khung chọn nhanh (kèm nhãn **`Tự học`** ở Tab 4).
- **Chủ động quản lý:** Bạn có thể bấm **`Quét từ khóa mới từ sổ khám`** để xem mọi bệnh lặp lại (≥ 2 lượt) và bấm `+ Thêm ngay`, hoặc **Thêm / Sửa / Xóa** tay từng từ khóa. **Từ khóa đã xóa sẽ không bao giờ bị tự động thêm lại.**

![Bước 8: Tab 4 — Quản lý từ khóa tự học, quét từ khóa mới và tùy chỉnh thủ công](docs/images/step6_tab4_keywords_combos.png)

### B. Quản lý Combo thuốc hay dùng
Ngay phía trên trong Tab 4 có mục **`QUẢN LÝ COMBO THUỐC HAY DÙNG`** cho phép thêm/sửa/xóa combo và bấm **`Thống kê combo từ dữ liệu khám thực tế`**.

### C. Chuyển dữ liệu mới nhất sang máy tính khác
- **Cách 1 (An toàn, gửi qua mạng/Zalo/GitHub):** Bấm **`Xuất file mã hóa (.enc)`** ở đầu Tab 4 → chép file `data/clinic_data.enc` sang thư mục `data/` của máy mới → mở app bấm **`Mở khóa dữ liệu (.enc)`**.
- **Cách 2 (Nhanh qua USB):** Tắt phần mềm rồi copy nguyên cả thư mục phần mềm (gồm file `.exe` và thư mục `data/`) sang máy mới là chạy luôn.

---

## Xử lý nhanh các tình huống hay gặp

| Tình huống | Cách xử lý |
|---|---|
| **Trình duyệt báo *"This site can't be reached"* (Bản Go)** | Bạn đã lỡ đóng cửa sổ màu đen của `ClinicOffline-Go.exe`. Chỉ cần nhấp đúp mở lại `ClinicOffline-Go.exe`. |
| **Mở lên thấy *0 lượt khám*** | Kiểm tra đã **Giải nén (Extract All)** file `.zip` chưa và thư mục `data\` có nằm cùng thư mục với file `.exe` không. Nếu đã có `data\clinic_data.enc`, vào **Tab 4 → Mở khóa dữ liệu (.enc)**. |
| **Cập nhật lên bản mới hơn (vd `v1.6.0` → `v1.7.0`)** | Tải **riêng file `.exe`** mới rồi chép đè lên file cũ (giữ nguyên thư mục `data\`). Dữ liệu cũ tự nâng cấp an toàn, không mất bản ghi nào. |
| **Muốn đưa biểu tượng ra Desktop** | Click chuột phải vào file `.exe` trong thư mục đã giải nén → **Send to → Desktop (create shortcut)** *(không kéo rời file `.exe` tách khỏi thư mục `data\`)*. |
