settings-title = Cài đặt

settings-tab-general = Chung
settings-tab-drivers = { $os ->
    [windows] Trình điều khiển
   *[linux] Quyền
}
settings-tab-integrations = Tích hợp
settings-tab-updates = Cập nhật và dữ liệu

settings-language-title = Ngôn ngữ
settings-language-desc = Chọn ngôn ngữ hiển thị của DSMaster
settings-language-system = Ngôn ngữ hệ thống

enum-theme-dark = Tối
enum-theme-light = Sáng
enum-theme-system = Hệ thống

enum-appear-auto-white = Tự động (trắng)
enum-appear-auto-black = Tự động (đen)
enum-appear-ds-white = DS trắng
enum-appear-ds-black = DS đen
enum-appear-edge-white = Edge trắng
enum-appear-edge-black = Edge đen

settings-appearance-title = Giao diện
settings-appearance-subtitle = Bảng màu, màu nhấn, chủ đề hệ thống và hình tay cầm trong thông báo
settings-appearance-mode = Chế độ hiển thị
settings-appearance-mode-desc = Chọn chế độ sáng, tối hoặc theo hệ thống
settings-palette-title = Bảng màu
settings-palette-desc = Mỗi thẻ cho xem trước giao diện DSMaster với bảng màu tương ứng.
settings-accent-title = Màu nhấn
settings-accent-default-tip = Dùng màu nhấn của { $palette } ({ $accent })
settings-accent-lightbar = Thanh đèn
settings-accent-lightbar-tip = Dùng màu thanh đèn của hồ sơ đang hoạt động và điều chỉnh độ tương phản
settings-accent-desc-lightbar-active = Đang dùng màu thanh đèn của hồ sơ đang hoạt động, đã điều chỉnh độ tương phản
settings-accent-desc-lightbar-fallback = Đang dùng màu mặc định của bảng màu. Hãy bật màu tĩnh hoặc phản ứng cho thanh đèn trong mục Đèn.
settings-accent-desc-default = Đang dùng màu nhấn của bảng màu đang hoạt động
settings-accent-desc-custom = Áp dụng cho công tắc, thanh trượt, thẻ đang mở và viền tiêu điểm
settings-popup-art-title = Hình tay cầm trong thông báo
settings-popup-art-desc = Tự nhận diện DualSense hoặc Edge. Bạn có thể chọn trắng, đen hoặc mẫu cụ thể.
settings-reduce-motion-title = Giảm hiệu ứng chuyển động
settings-reduce-motion-desc = Tắt hiệu ứng trượt của nút điều khiển, hiệu ứng thẻ xuất hiện lần lượt và các chuyển tiếp nhỏ

settings-startup-title = Khởi động và khay hệ thống
settings-no-tray-title = Không tìm thấy khay hệ thống
settings-no-tray-body = Khi bạn đóng cửa sổ, DSMaster sẽ thoát.
settings-work-bg-title = Chạy trong nền
settings-work-bg-desc = Tiếp tục chạy trong khay hệ thống khi đóng cửa sổ
settings-start-min-title = Khởi động ở chế độ thu nhỏ
settings-start-min-desc = Khởi động thẳng vào khay hệ thống mà không hiện cửa sổ
settings-sep-batt-title = Biểu tượng pin riêng
settings-hide-to-tray = Ẩn vào khay hệ thống

settings-drivers-recheck = Kiểm tra lại
settings-drivers-finishing = Đang hoàn tất…
settings-drivers-refreshing = Đang cập nhật trạng thái của { $name }…
settings-drivers-installing-title = { $os ->
    [windows] Đang cài trình điều khiển
   *[linux] Đang thiết lập quyền
}
settings-drivers-action-rec = Nên thực hiện
settings-drivers-not-supported = Không được hỗ trợ
settings-active-hw-title = Thiết bị đang hoạt động
settings-active-hw-desc = Tay cầm đang được nhận diện qua USB hoặc Bluetooth
settings-active-hw-none = Không phát hiện tay cầm
settings-active-hw-multi = { $count } tay cầm đã kết nối · { $model } ({ $transport })

settings-notif-title = Thông báo
settings-notif-test = Thử thông báo nổi
settings-notif-desktop-title = Thông báo trên màn hình
settings-notif-desktop-desc = Hiện thông báo khi tay cầm kết nối, ngắt kết nối hoặc pin yếu
settings-notif-custom-title = Thông báo nổi tùy chỉnh
settings-notif-sound-title = Âm báo tùy chỉnh
settings-notif-sound-desc = Phát âm báo tùy chỉnh khi thông báo về tay cầm xuất hiện
settings-notif-vol-label = Âm lượng thông báo
settings-notif-size-title = Kích thước thông báo nổi tùy chỉnh
settings-notif-size-desc = Tỷ lệ hiện tại: { $scale }%
settings-notif-conn-title = Thông báo kết nối và ngắt kết nối
settings-notif-conn-desc = Thông báo khi DualSense kết nối hoặc ngắt kết nối
settings-notif-low-title = Cảnh báo pin yếu
settings-notif-low-desc = Cảnh báo khi mức pin giảm đến ngưỡng đã đặt

settings-integrations-title = Tích hợp (CemuHook và mod DSX)
settings-dsu-title = Máy chủ CemuHook / DSU
settings-dsu-desc = Truyền dữ liệu con quay và gia tốc kế đã hiệu chỉnh cùng dữ liệu bàn di chuột tới trình giả lập (Cemu, Dolphin, Ryujinx, RPCS3)
settings-dsu-listening = { $clients ->
    [one] Đang lắng nghe tại 127.0.0.1:{ $port } · 1 máy khách
   *[other] Đang lắng nghe tại 127.0.0.1:{ $port } · { $clients } máy khách
}
settings-starting-on-port = Đang khởi động trên cổng { $port }
settings-dsx-title = Máy chủ UDP cho mod DSX
settings-dsx-desc = Lắng nghe trên cổng UDP của DSX (6969) để mod trò chơi điều khiển cò thích ứng và LED
settings-dsx-state-active = Mod đang điều khiển
settings-dsx-state-waiting = Đang chờ mod
settings-dsx-listening = Đang lắng nghe tại 127.0.0.1:{ $port } · { $state } ({ $packets } gói)
settings-dsx-reset-btn = Gỡ quyền điều khiển của mod
settings-dsx-reset-notice = Đã gỡ quyền điều khiển của mod DSX

settings-updates-title = Cập nhật
settings-updates-checking = Đang kiểm tra…
settings-updates-updating = Đang cập nhật…
settings-updates-check-now = Kiểm tra ngay
settings-updates-ready = DSMaster v{ $version } đã sẵn sàng
settings-updates-verified = Đã xác minh bằng mã kiểm tra SHA-256 từ GitHub Releases.
settings-updates-auto-title = Kiểm tra cập nhật khi khởi động
settings-updates-auto-desc = Tìm phiên bản DSMaster mới trên GitHub Releases trong nền
settings-updates-installed-title = Phiên bản đã cài đặt
settings-updates-installed-desc = Nguồn: GitHub Releases (tassak-dozu/DSMaster)

settings-config-title = Cấu hình và dữ liệu
settings-config-subtitle = Hồ sơ và tùy chọn ứng dụng được lưu cục bộ dưới dạng TOML
settings-config-open-folder = Mở thư mục cấu hình
settings-config-open-failed = Không mở được thư mục: { $err }
settings-config-reload = Tải lại từ đĩa
settings-config-reloaded = Đã tải lại cấu hình
settings-config-reset = Đặt lại toàn bộ cài đặt
settings-config-reset-done = Đã khôi phục cài đặt mặc định

updater-available-notice = Có bản cập nhật: v{ $version }
updater-up-to-date = Đã cập nhật
updater-up-to-date-notice = DSMaster v{ $version } là bản mới nhất
updater-downloading = Đang tải DSMaster v{ $version }…
updater-verifying = Đang xác minh mã kiểm tra SHA-256 của v{ $version }…
updater-extracting = Đang giải nén DSMaster v{ $version }…
updater-failed = Không thể cập nhật: { $err }
updater-phase-downloading = Đang tải xuống…
updater-phase-verifying = Đang xác minh…
updater-phase-extracting = Đang giải nén…
updater-phase-restarting = Đang khởi động lại…
updater-phase-failed = Thất bại

updater-checking-releases = Đang kiểm tra GitHub Releases…
