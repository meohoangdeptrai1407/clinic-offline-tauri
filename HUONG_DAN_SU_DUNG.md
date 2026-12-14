# HƯỚNG DẪN SỬ DỤNG PHẦN MỀM QUẢN LÝ BỆNH NHÂN & THUỐC (OFFLINE)

Tài liệu này viết theo thứ tự **việc hay làm hằng ngày lên trước**, ngắn gọn, dễ làm theo ngay cả khi chưa quen phần mềm mới.

---

## 1. Chọn và Mở phần mềm lần đầu

Bạn có **2 phiên bản `.exe` độc lập** (chức năng và giao diện **giống hệt nhau 100%**, dùng chung 1 kiểu file dữ liệu `clinic.db`):

| Phiên bản | Tên file | Khuyên dùng khi nào? |
|---|---|---|
| **Bản A (Go)** | `ClinicOffline-Go.exe` | **Chạy được trên MỌI máy Windows (Win 7, 8, 10, 11)**, không đòi hỏi bất kỳ thư viện nào. Khi mở sẽ hiện 1 cửa sổ đen nhỏ chạy nền và tự bật giao diện (nhớ **đừng tắt cửa sổ đen nhỏ** khi đang dùng). |
| **Bản B (Tauri v2)** | `ClinicOffline-Tauri.exe` | **Đẹp & gọn nhất cho máy Windows 10 / 11.** Bấm đúp là mở thẳng 1 cửa sổ phần mềm duy nhất, không có cửa sổ đen. |

### Cách mở lần đầu (từ bản tải `.zip` trên GitHub có sẵn dữ liệu mã hóa):
1. Tải gói `.zip` mới nhất (`v1.3.0`) trên mục **Releases** của GitHub và **giải nén** vào một thư mục riêng (ví dụ: `D:\PhongKham\`). Bên trong đã có sẵn file `.exe` và thư mục `data\clinic_data.enc` (dữ liệu **3.546 lượt khám** đã mã hóa an toàn bằng **AES-256-GCM**).
2. **Bấm đúp chuột** vào file `.exe`.
   - *Lưu ý lần đầu trên Windows:* Nếu Windows hiện bảng xanh *"Windows protected your PC"*, bấm **`More info`** -> **`Run anyway`** (chỉ làm đúng 1 lần đầu).
3. Lần đầu mở trên máy mới, phần mềm tự hiện hộp **"Mở khóa dữ liệu bệnh nhân đã mã hóa (.enc)"**:
   - Nhập **mật khẩu phòng khám** -> bấm **Giải mã & Mở dữ liệu**.
   - Trong chưa đầy 1 giây, toàn bộ **3.546 lượt khám** (`22/05/2024 – 16/11/2026`) cùng **27 file JSON tháng/năm** sẽ tự giải mã vào `data\clinic.db` và dùng vĩnh viễn offline — **các lần mở sau không cần nhập lại mật khẩu nữa!**
   - *(Nếu bạn chỉ copy riêng file `.exe` không kèm `clinic_data.enc`, phần mềm tự tạo database trắng mới kèm sẵn 104 địa danh cũ + 43 thuốc chuẩn.)*

---

## 2. VIỆC LÀM NHIỀU NHẤT HẰNG NGÀY: Nhập thông tin bệnh nhân (Tab 1)

Mở phần mềm lên là vào thẳng **Tab 1: Khám Bệnh & Danh Sách**.

### A. Nếu là bệnh nhân cũ (đã từng khám)
1. Gõ vài chữ tên (không cần gõ dấu, ví dụ `nguyen van a`) hoặc số điện thoại vào ô **Họ và tên người khám**, hoặc bấm nút **Tìm**.
2. Bấm chọn tên bệnh nhân trong danh sách hiện ra -> phần mềm **tự điền sẵn SĐT, Năm sinh, Địa chỉ**.
3. Chỉ cần gõ **Khám bệnh**, **Thuốc**, **Phác đồ điều trị** rồi bấm **Gửi đi**.

### B. Nếu là bệnh nhân mới
1. **Ngày khám:** Phần mềm tự nhớ ngày bạn vừa chọn ở lần trước (không phải chọn lại nhiều lần).
2. **Số điện thoại** và **Họ và tên** (2 ô bắt buộc).
3. **Năm sinh:** Mặc định `2000`, gõ năm sinh mới đè lên.
4. **Địa chỉ:** Gõ không dấu vài chữ (ví dụ: `trang dai`, `bien hoa`, `dong nai`, `long thanh`...) rồi bấm **Enter** hoặc click chọn trong danh sách 104 địa danh cũ.
5. **Thuốc (Dạng bảng chuyên nghiệp — Chọn tên + Nhập số lượng):**
   - Chọn tên thuốc từ danh sách thả xuống (**Tên thuốc**), sau đó gõ con số vào ô **Số lượng** (ví dụ `15`).
   - Bấm **`+ Thêm thuốc`** để thêm dòng thuốc tiếp theo (hoặc bấm nút **`×`** để bỏ bớt dòng thừa).
   - Nếu cần kê 1 loại thuốc mới chưa có trong danh mục, chọn mục **`+ Tự nhập tên thuốc khác...`** ở cuối danh sách và gõ tên thuốc mới.
6. Bấm **Gửi đi** (nút sẽ tự khóa 1 nhịp chống bấm nhầm lưu trùng 2 đơn).

---

## 3. VIỆC LÀM NHIỀU HẰNG NGÀY: Tìm kiếm, Sửa, Xóa & Chụp ảnh bảng (Tab 1)

Ngay phía dưới form nhập là bảng **DANH SÁCH THÔNG TIN** (mỗi trang hiện 50 dòng nên siêu mượt kể cả khi có hàng chục nghìn lượt khám):

- **Tìm nhanh:** Gõ vào ô tìm kiếm (tên không dấu, SĐT, tên phường, tên thuốc đều tìm được ngay lập tức).
- **Lọc theo ngày:** Chọn ô **Từ** – **Đến** để chỉ xem bệnh nhân trong khoảng ngày muốn xem. Bấm **Hiển thị tất cả dữ liệu** để bỏ lọc.
- **Sửa dòng bị nhập nhầm:** Bấm nút **Sửa** ở cuối dòng -> hộp chỉnh sửa hiện lên gồm đầy đủ:
  - **Tìm kiếm bệnh nhân cũ** (nút **Tìm** ngay cạnh ô Họ và tên, gõ tên không dấu hoặc SĐT để chọn lại bệnh nhân và tự điền SĐT, Năm sinh, Địa chỉ giống hệt lúc nhập mới).
  - **Bảng chọn thuốc & số lượng** (tự động tách đơn cũ thành từng dòng `[Tên thuốc | Số lượng | ×]`, có nút `+ Thêm thuốc`).
  - Sửa xong bấm **Lưu thay đổi** (tổng thuốc tháng/năm và file JSON tháng tự động cập nhật lại).
- **Xóa dòng:** Bấm nút **Xóa** -> xác nhận **OK** (tổng thuốc cũng tự động trừ lại).
- **Tải hình ảnh từ bảng:** Bấm nút **Tải hình ảnh từ bảng** -> xem trước ảnh nét rõ -> bấm **Tải xuống PNG** (chỉ chụp đúng trang đang xem/lọc, không bị treo máy).

---

## 4. VIỆC LÀM ĐỊNH KỲ: Nhập thuốc vào kho & Tính phần dư tồn kho (Tab 2)

Chuyển sang **Tab 2: Nhập Thuốc & Tồn Kho**:

### A. Khi có đợt nhập thuốc mới về (Khung bên trái)
1. Chọn **Ngày nhập thuốc**.
2. Chọn từng loại **Tên thuốc** trong danh sách thả xuống và nhập **Số lượng nhập** (bấm **`+ Thêm dòng thuốc`** nếu nhập nhiều loại cùng lúc).
3. Bấm **Nhập thuốc**. Toàn bộ các dòng sẽ được lưu cùng lúc trong 1 giao dịch duy nhất và hiện ngay ở bảng **Lịch sử nhập thuốc gần đây** bên dưới (nếu nhập nhầm có thể bấm **Xóa** ngay dòng đó).

### B. Xem nhanh thuốc Xuất / Nhập theo khoảng ngày lẻ (Khung bên phải)
1. Chọn **Từ ngày** và **Đến ngày**.
2. Chọn 1 trong 3 nút:
   - **Tính tổng thuốc xuất:** Cộng tổng từng loại thuốc đã kê cho bệnh nhân trong khoảng ngày đó.
   - **Xem chi tiết lượt xuất:** Xem từng đơn bệnh nhân nào lấy thuốc gì.
   - **Xem nhập thuốc theo ngày:** Cộng tổng từng loại thuốc đã nhập kho trong khoảng ngày đó.

### C. Tính Phần Dư Tồn Kho (`Nhập - Xuất`) (Khung dưới cùng)
1. Chọn **Từ ngày** và **Đến ngày**.
2. Bấm **Tính tổng & Phần dư**.
3. Màn hình chia sẵn 3 cột đối chiếu tức thì: **Phần nhập thuốc** | **Phần xuất thuốc** | **Phần dư (Nhập - Xuất)** (số dương màu xanh, số âm màu đỏ để dễ kiểm tra ngay).

---

## 5. VIỆC LÀM CUỐI THÁNG / CUỐI NĂM: Báo cáo tổng thuốc Tháng & Cả Năm (Tab 3)

Chuyển sang **Tab 3: Báo Cáo Tháng / Năm**:
1. Chọn **Chế độ báo cáo**:
   - **Theo Tháng:** Chọn tháng cần xem (ví dụ `2026-04`).
   - **Theo Cả Năm:** Nhập năm cần xem (ví dụ `2026`).
2. Bấm **Xem báo cáo** -> bảng tổng hợp hiện ra ngay lập tức (`< 1 mili-giây`) gồm:
   - Số loại thuốc phát sinh, Tổng Nhập, Tổng Xuất, Chênh lệch.
   - Chi tiết từng loại thuốc sắp xếp theo lượng xuất nhiều nhất.
3. Bấm **Xuất CSV** để mở bằng Excel lưu trữ hoặc in ấn.
4. *(Ít dùng)* Nút **Đối soát lại tổng hợp**: Dùng nếu bạn muốn phần mềm rà soát và tính lại toàn bộ bảng tổng hợp tháng/năm từ dữ liệu gốc để yên tâm tuyệt đối.

---

## 6. LÀM 1 LẦN KHI CHUYỂN TỪ GOOGLE SHEET SANG: Import dữ liệu cũ (Tab 4)

Để đưa toàn bộ **2.670 dòng bệnh nhân cũ** từ Google Sheet live vào phần mềm Offline trong vòng 1 giây:

1. Mở file Google Sheet **bản đang chạy thực tế** (file có đủ 2.670 dòng mới nhất).
2. Trên thanh menu Google Sheet chọn: **Tệp (File) > Tải xuống (Download) > Giá trị được phân cách bằng dấu phẩy (.csv)**.
3. Mở phần mềm Offline -> vào **Tab 4: Danh Mục & Dữ Liệu**.
4. Ở mục **Import dữ liệu từ Google Sheet (File CSV)** -> bấm **Choose File** chọn file `.csv` vừa tải -> bấm **Nhập dữ liệu CSV**.
5. Phần mềm tự động:
   - Chuẩn hóa các tên thuốc bị dư 2 dấu cách (`Nolvadex 20 mg  (viên)` -> `Nolvadex 20 mg (viên)`).
   - Tách từng loại thuốc kê đơn để tính sẵn **Báo cáo Tháng / Cả Năm** cho toàn bộ lịch sử cũ!

---

## 7. Thêm thuốc mới, Sao lưu & Chuyển sang máy tính khác (Tab 4)

### A. Thêm hoặc đổi tên thuốc mới
- Vào **Tab 4**, khung bên phải (**QUẢN LÝ DANH MỤC THUỐC**):
- Gõ tên thuốc mới (ví dụ `Paracetamol 500 mg (viên)`) -> bấm **Thêm thuốc**. Từ lúc đó, thuốc mới sẽ tự xuất hiện trong gợi ý ở cả Tab 1 và Tab 2.

### B. Sao lưu dữ liệu an toàn (Nên làm 1 lần mỗi tuần)
- Vào **Tab 4** -> bấm **Sao lưu Database ngay**.
- Phần mềm tạo 1 bản copy an toàn tại thư mục `data\backups\clinic_backup_NGAY_GIO.db` (bạn có thể copy file này ra USB hoặc Google Drive cá nhân cất giữ).

### C. Chuyển phần mềm sang một máy tính khác & Cách dùng thư mục dữ liệu `data/`
Phần mềm bản `v1.1.0` dùng **cơ chế lưu 2 lớp (Dual-Layer)**:
- **`data\clinic.db`** (SQLite): Giúp tìm kiếm không dấu `< 5ms` và tính báo cáo tháng/năm `< 1ms`.
- **`data\json\NĂM\NĂM-THÁNG.json`** (ví dụ `data\json\2026\2026-04.json`): Tự động chia nhỏ theo từng tháng (mỗi file chỉ ~20–60 KB, **không bao giờ quá tải**). Khi sang tháng mới hoặc năm mới (ví dụ tháng `05/2026` hay `01/2027`), mỗi lần bạn bấm **Gửi đi / Sửa / Xóa**, phần mềm **tự động tạo thư mục năm & file JSON đúng tháng đó**!

- **Trường hợp 1 (Muốn dùng dữ liệu mới trắng hoàn toàn):** Chỉ cần copy duy nhất **1 file `.exe`** sang máy mới -> bấm đúp chạy -> phần mềm tự tạo `data\clinic.db` mới với đủ 104 địa danh & 43 thuốc chuẩn.
- **Trường hợp 2 (Muốn mang đủ 2.670 bệnh nhân cũ sang máy mới):** Copy **file `.exe`** đặt **cùng cấp với thư mục `data\`** (chứa `clinic.db` hoặc chỉ cần chứa `data\json\`) -> bấm đúp chạy:
  - Nếu có `data\clinic.db`: mở lên thấy đủ toàn bộ bệnh nhân tức thì.
  - Nếu chỉ copy thư mục `data\json\`: phần mềm **tự động đọc toàn bộ các file JSON từng tháng** để dựng lại `clinic.db` trong `< 1 giây`!
- Trong **Tab 4**, bạn cũng có nút **Đồng bộ JSON theo tháng/năm** để xuất lại toàn bộ file JSON bất cứ lúc nào.

---

## 8. Giải đáp nhanh khi gặp sự cố

- **Hỏi: Mở file `ClinicOffline-Go.exe` thấy có 1 cửa sổ màu đen hiện ra?**
  - **Đáp:** Đó là máy chủ SQLite cục bộ chạy ngay trên máy bạn (không dùng Internet). Bạn cứ **thu nhỏ xuống thanh Taskbar**, khi nào dùng xong phần mềm thì đóng cửa sổ đen đó lại. Nếu không thích cửa sổ đen, bạn dùng file `ClinicOffline-Tauri.exe` (Bản B).
- **Hỏi: Muốn dùng chung 1 file dữ liệu giữa Bản A (Go) và Bản B (Tauri) được không?**
  - **Đáp:** **Được 100%!** Chỉ cần đặt `ClinicOffline-Go.exe` và `ClinicOffline-Tauri.exe` cùng chung 1 thư mục (ví dụ `D:\PhongKham\`), cả hai sẽ đọc/ghi chung file `D:\PhongKham\data\clinic.db` (chỉ cần nhớ không mở cả 2 bản ghi đè cùng lúc).
- **Hỏi: Gõ tên thuốc mới chưa có trong danh mục thì có bị mất khỏi báo cáo tổng tháng/năm không?**
  - **Đáp:** **Không!** Chỉ cần bạn viết đúng dạng `Tên thuốc mới x 10`, phần mềm tự động thêm tên thuốc đó vào danh mục và cộng dồn chính xác vào báo cáo tháng/năm.
