app-name = DSMaster

action-cancel = Hủy
action-save = Lưu
action-close = Đóng
action-apply = Áp dụng
action-reset = Đặt lại
action-delete = Xóa
action-remove = Gỡ
action-add = Thêm
action-browse = Duyệt
action-open = Mở
action-copy = Sao chép
action-copied = Đã sao chép
action-done = Xong
action-confirm = Xác nhận
action-enable = Bật
action-disable = Tắt
action-refresh = Làm mới
action-retry = Thử lại
action-dismiss = Bỏ qua
action-dismiss-esc = Bỏ qua (Esc)
action-disconnect = Ngắt kết nối
action-later = Để sau
action-not-now = Không phải lúc này
action-import = Nhập

state-on = Bật
state-off = Tắt
state-enabled = Đã bật
state-disabled = Đã tắt
state-auto = Tự động
state-none = Không có
state-default = Mặc định
state-active = Đang hoạt động
state-ready = Sẵn sàng
state-idle = Đang chờ
state-connected = Đã kết nối
state-disconnected = Đã ngắt kết nối
state-unknown = Không rõ
state-charging = Đang sạc

emu-passthrough = Kết nối trực tiếp
emu-off = Tắt
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = Âm thanh Bluetooth
audio-route-bt-haptics = Phản hồi xúc giác qua Bluetooth
audio-route-headset = Tai nghe có mic
audio-route-usb = Âm thanh USB
audio-route-idle = Đang chờ

platform-vds-missing-notice = { $os ->
    [windows] Không thấy usbip-win2. Cài vadimgrn/usbip-win2 để dùng DualSense ảo.
    [macos] macOS không hỗ trợ giả lập DualSense. Hãy dùng kết nối trực tiếp.
   *[linux] Để giả lập DualShock 4 hoặc DualSense, hãy thiết lập DualSense ảo trong Cài đặt → Quyền hệ thống.
}

platform-vigem-missing-notice = { $os ->
    [windows] Không thấy ViGEmBus. Hãy cài Nefarius ViGEmBus.
    [macos] macOS không hỗ trợ giả lập tay cầm. Hãy dùng kết nối trực tiếp.
   *[linux] Để giả lập tay cầm Xbox 360, hãy thiết lập Tay cầm ảo trong Cài đặt → Quyền hệ thống.
}

platform-vds-tooltip-ready = { $os ->
    [windows] Giả lập DualSense USB ảo qua usbip-win2
   *[linux] Giả lập DualSense ảo
}

platform-vds-tooltip-missing = { $os ->
    [windows] Cần cài trình điều khiển usbip-win2 (vadimgrn/usbip-win2)
    [macos] Không dùng được trên macOS. Hãy dùng kết nối trực tiếp.
   *[linux] Cần thiết lập quyền trong Cài đặt → Quyền hệ thống.
}

platform-cloak-unavailable-notice = { $os ->
    [windows] Chưa cài trình điều khiển HidHide
    [macos] macOS không hỗ trợ ẩn tay cầm vật lý
   *[linux] Để ẩn tay cầm, hãy thiết lập quyền trong Cài đặt → Quyền hệ thống.
}

platform-cloak-error-prefix = { $os ->
    [windows] Lỗi HidHide
   *[linux] Không thể ẩn tay cầm
}

platform-cloak-tooltip-on = { $os ->
    [windows] HidHide đang ẩn DualSense vật lý. Nhấp để hiện lại.
   *[linux] DualSense vật lý đang được ẩn khỏi trò chơi và ứng dụng. Nhấp để hiện lại.
}

platform-cloak-tooltip-off = { $os ->
    [windows] Ẩn DualSense vật lý bằng HidHide để tránh tín hiệu trùng
    [macos] macOS không hỗ trợ ẩn DualSense vật lý
   *[linux] Ẩn DualSense vật lý khỏi trò chơi để tránh tín hiệu trùng
}

platform-audio-device-card-title = { $os ->
    [windows] Thiết bị âm thanh Windows (loa và micrô)
    [macos] Thiết bị âm thanh hệ thống (CoreAudio)
   *[linux] Thiết bị âm thanh hệ thống (PipeWire hoặc PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] Cần trình điều khiển usbip-win2 để đăng ký thiết bị âm thanh ảo trên Windows.
    [macos] macOS cần phần bổ trợ CoreAudio HAL để tạo thiết bị âm thanh ảo.
   *[linux] Cần quyền truy cập thiết bị để tạo các thiết bị âm thanh DualSense.
}

platform-usb-mic-note = { $os ->
    [windows] Khi kết nối qua USB, micrô tay cầm hoạt động như micrô USB thông thường. Chọn «DualSense Wireless Controller» làm đầu vào trong cài đặt âm thanh của Windows hoặc của ứng dụng. Đồng hồ ở trên đo mức của micrô Bluetooth.
    [macos] Để dùng micrô tay cầm qua USB, chọn «DualSense Wireless Controller» làm đầu vào trong Cài đặt hệ thống → Âm thanh hoặc trong ứng dụng.
   *[linux] Để dùng micrô tay cầm qua USB, chọn «DualSense Wireless Controller» làm đầu vào trong cài đặt âm thanh hoặc trong ứng dụng.
}

platform-open-driver-settings = { $os ->
    [windows] Mở cài đặt trình điều khiển
   *[linux] Mở cài đặt quyền
}

platform-audio-cloak-warning = { $os ->
    [windows] Ẩn tay cầm bằng HidHide và bật tay cầm ảo để dùng micrô Bluetooth mà không gửi tín hiệu ngoài ý muốn đến Steam.
    [macos] Kết nối qua USB để dùng trực tiếp micrô DualSense trong cài đặt Âm thanh của macOS.
   *[linux] Ẩn tay cầm vật lý và bật tay cầm ảo để dùng micrô Bluetooth mà không gửi tín hiệu trùng vào trò chơi. Steam Input vẫn có thể thấy tay cầm.
}

platform-audio-speaker-desc = { $os ->
    [windows] Đăng ký đầu ra loa trong cài đặt âm thanh Windows
    [macos] Đầu ra loa ảo. Cần phần bổ trợ CoreAudio HAL trên macOS.
   *[linux] Tạo đầu ra loa DualSense trong PipeWire hoặc PulseAudio
}

platform-audio-mic-desc = { $os ->
    [windows] Đăng ký đầu vào micrô trong cài đặt âm thanh Windows
    [macos] Đầu vào micrô ảo. Cần phần bổ trợ CoreAudio HAL trên macOS.
   *[linux] Tạo đầu vào micrô DualSense trong PipeWire hoặc PulseAudio
}

platform-sys-mic-badge = { $os ->
    [windows] Micrô Windows
    [macos] Micrô Mac
   *[linux] Micrô hệ thống
}

platform-sys-mic-toggle-title = { $os ->
    [windows] Nút mic điều khiển micrô Windows
   *[linux] Nút mic điều khiển micrô hệ thống
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] Bật hoặc tắt tiếng micrô Windows mặc định và đồng bộ đèn LED màu cam. Tắt chức năng gán lại nút tắt tiếng micrô.
    [macos] Bật hoặc tắt tiếng micrô CoreAudio mặc định và đồng bộ đèn LED màu cam. Tắt chức năng gán lại nút tắt tiếng micrô.
   *[linux] Bật hoặc tắt tiếng micrô PipeWire hoặc PulseAudio mặc định và đồng bộ đèn LED màu cam. Tắt chức năng gán lại nút tắt tiếng micrô.
}

platform-sys-mic-locked-info = { $os ->
    [windows] Nút tắt tiếng đang điều khiển micrô Windows. Tắt tùy chọn ở trên để tùy chỉnh cách gán nút hoặc phím tắt.
   *[linux] Nút tắt tiếng đang điều khiển micrô hệ thống. Tắt tùy chọn ở trên để tùy chỉnh cách gán nút hoặc phím tắt.
}

platform-hotkey-record-prompt = { $os ->
    [windows] Nhấn phím bất kỳ… (Esc để hủy)
   *[linux] Nhấn phím bất kỳ trong cửa sổ này… (Esc để hủy)
}

platform-macro-step-record-prompt = { $os ->
    [windows] Nhấn phím cho bước này… (Esc để hủy)
   *[linux] Nhấn phím cho bước này trong cửa sổ này… (Esc để hủy)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] Hiển thị mức pin bằng biểu tượng riêng trong khay khi tay cầm kết nối. Ghim biểu tượng một lần để tự ẩn khi ngắt kết nối.
    [macos] Hiển thị mức pin bằng biểu tượng riêng trên thanh menu khi tay cầm kết nối.
   *[linux] Hiển thị mức pin bằng biểu tượng riêng trong khay khi tay cầm kết nối.
}

platform-run-at-startup-title = { $os ->
    [windows] Khởi động cùng Windows
   *[linux] Khởi động khi đăng nhập
}

platform-run-at-startup-desc = { $os ->
    [windows] Tự khởi động DSMaster khi đăng nhập vào Windows
    [macos] Tự khởi động DSMaster khi đăng nhập vào macOS
   *[linux] Tự khởi động DSMaster khi đăng nhập
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] Lỗi mục khởi động trong sổ đăng ký
    [macos] Lỗi mục đăng nhập
   *[linux] Lỗi tự khởi động
}

platform-drivers-card-title = { $os ->
    [windows] Trình điều khiển hệ thống
   *[linux] Quyền hệ thống
}

platform-settings-subtitle = { $os ->
    [windows] Khởi động, thông báo, tích hợp, trình điều khiển hệ thống và cấu hình cục bộ
   *[linux] Khởi động, thông báo, tích hợp, quyền hệ thống và cấu hình cục bộ
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] Trợ năng
   *[linux] Tay cầm ảo
}

platform-vigem-row-desc = { $os ->
    [windows] Giả lập tay cầm Xbox 360 và DualShock 4
    [macos] Cần để gửi lệnh chuột, bàn phím và phím đa phương tiện từ tay cầm
   *[linux] Cho phép giả lập tay cầm Xbox 360, chuột và bàn phím
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] Giám sát đầu vào
   *[linux] Quyền truy cập tay cầm
}

platform-hidhide-row-desc = { $os ->
    [windows] Ẩn DualSense vật lý để tránh nhận tín hiệu trùng
    [macos] Cần để đọc tín hiệu DualSense qua USB và Bluetooth
   *[linux] Cho phép DSMaster đọc tín hiệu DualSense và ẩn tay cầm khỏi trò chơi để tránh tín hiệu trùng
}

platform-hidhide-row-desc-arm64 = Ẩn DualSense vật lý để tránh tín hiệu trùng · Cài thủ công trên ARM64 (mở hướng dẫn)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] Tay cầm ảo và ẩn tay cầm
   *[linux] DualSense ảo
}

platform-vds-row-desc = { $os ->
    [windows] Máy chủ USB ảo để giả lập DualSense · Dùng kết nối trực tiếp khi hệ thống chống gian lận nghiêm ngặt
    [macos] macOS không hỗ trợ giả lập Xbox 360, DS4 hoặc DualSense hay ẩn tay cầm. Hãy dùng kết nối trực tiếp.
   *[linux] Cho phép giả lập DualShock 4 hoặc DualSense · Dùng kết nối trực tiếp khi hệ thống chống gian lận nghiêm ngặt
}

platform-driver-install-button = { $os ->
    [windows] Cài đặt
    [macos] Mở Cài đặt hệ thống
   *[linux] Thiết lập quyền
}

platform-driver-status-ok = { $os ->
    [windows] Đã cài đặt
    [macos] Đã cấp quyền
   *[linux] Sẵn sàng
}

platform-driver-status-missing = { $os ->
    [windows] Chưa cài đặt
    [macos] Chưa cấp quyền
   *[linux] Không có quyền truy cập
}

platform-driver-phase-downloading = { $os ->
    [windows] Đang tải xuống…
    [macos] Đang mở…
   *[linux] Đang chuẩn bị…
}

platform-driver-phase-running = { $os ->
    [windows] Đang cài đặt…
    [macos] Đang mở…
   *[linux] Đang cấp quyền…
}

platform-drivers-missing-hint = { $os ->
    [windows] Chọn Cài đặt bên cạnh trình điều khiển còn thiếu để chạy bộ cài chính thức
    [macos] Mở Cài đặt hệ thống và cấp quyền Giám sát đầu vào và Trợ năng cho DSMaster
   *[linux] Thiết lập quyền để DSMaster truy cập tay cầm. Bạn sẽ được yêu cầu nhập mật khẩu một lần.
}

platform-drivers-refreshed-notice = { $os ->
    [windows] Đã cập nhật trạng thái trình điều khiển
   *[linux] Đã cập nhật trạng thái quyền
}

platform-custom-popup-desc = { $os ->
    [windows] Dùng thông báo nổi của DSMaster thay cho thông báo mặc định của Windows
    [macos] Hiện thông báo trạng thái tay cầm, có thể bật âm báo
   *[linux] Dùng thông báo nổi của DSMaster thay cho thông báo tiêu chuẩn trên màn hình
}

platform-driver-install-started = { $os ->
    [windows] Đang tải bộ cài { $name }…
    [macos] Đang mở Cài đặt hệ thống…
   *[linux] Đang chuẩn bị thiết lập quyền cho thiết bị…
}

platform-driver-install-running = { $os ->
    [windows] Đang chạy bộ cài { $name }…
    [macos] Đang mở Quyền riêng tư & Bảo mật trong Cài đặt hệ thống…
   *[linux] Đang chờ mật khẩu…
}

platform-driver-installed-restart = { $os ->
    [windows] Đã cài { $name }. Khởi động lại DSMaster để bật Xbox 360 và DS4.
    [macos] Đã mở Cài đặt hệ thống. Cấp quyền và khởi động lại DSMaster nếu được yêu cầu.
   *[linux] Đã thiết lập quyền. Hãy kết nối lại tay cầm để áp dụng.
}

platform-driver-installed = { $os ->
    [windows] Đã cài { $name }
    [macos] Đã mở Cài đặt hệ thống. Cấp quyền và khởi động lại DSMaster nếu được yêu cầu.
   *[linux] Đã thiết lập quyền. Hãy kết nối lại tay cầm để áp dụng.
}

platform-driver-install-incomplete = { $os ->
    [windows] Bộ cài { $name } đã đóng. Kiểm tra lại hoặc khởi động lại máy nếu được yêu cầu.
    [macos] Đã mở Cài đặt hệ thống. Cấp quyền Giám sát đầu vào và Trợ năng cho DSMaster.
   *[linux] Đã thiết lập nhưng quyền chưa có hiệu lực. Hãy kết nối lại tay cầm hoặc đăng nhập lại, rồi chọn Kiểm tra lại.
}

platform-driver-install-failed = { $os ->
    [windows] Không cài được { $name }: { $err }
   *[linux] Không thiết lập được quyền: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] Đang tải bộ cài chính thức của { $name }…
    [macos] Đang mở Cài đặt hệ thống…
   *[linux] Đang chuẩn bị thiết lập quyền…
}

platform-driver-footer-running = { $os ->
    [windows] Hoàn tất cài đặt { $name } để tiếp tục
    [macos] Cho phép DSMaster trong Cài đặt hệ thống → Quyền riêng tư & Bảo mật
   *[linux] Nhập mật khẩu khi được yêu cầu để hoàn tất thiết lập
}

action-select = Chọn…
notice-tray-unavailable-minimized = Không tìm thấy khay hệ thống. Cửa sổ đã được thu nhỏ.
notice-reset-to-default = Đã khôi phục giá trị mặc định
