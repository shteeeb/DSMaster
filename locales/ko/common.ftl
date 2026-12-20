app-name = DSMaster

action-cancel = 취소
action-save = 저장
action-close = 닫기
action-apply = 적용
action-reset = 초기화
action-delete = 삭제
action-remove = 제거
action-add = 추가
action-browse = 찾아보기
action-open = 열기
action-copy = 복사
action-copied = 복사됨
action-done = 완료
action-confirm = 확인
action-enable = 켜기
action-disable = 끄기
action-refresh = 새로 고침
action-retry = 다시 시도
action-dismiss = 알림 닫기
action-dismiss-esc = 알림 닫기 (Esc)
action-disconnect = 연결 해제
action-later = 나중에
action-not-now = 지금 안 함
action-import = 가져오기

state-on = 켜짐
state-off = 꺼짐
state-enabled = 활성화됨
state-disabled = 비활성화됨
state-auto = 자동
state-none = 없음
state-default = 기본값
state-active = 활성
state-ready = 준비됨
state-idle = 대기 중
state-connected = 연결됨
state-disconnected = 연결 해제됨
state-unknown = 알 수 없음
state-charging = 충전 중

emu-passthrough = 직접 연결
emu-off = 꺼짐
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = Bluetooth 오디오
audio-route-bt-haptics = Bluetooth 햅틱
audio-route-headset = 헤드셋
audio-route-usb = USB 오디오
audio-route-idle = 대기 중

platform-vds-missing-notice = { $os ->
    [windows] usbip-win2를 찾을 수 없습니다. 가상 DualSense를 사용하려면 vadimgrn/usbip-win2를 설치하세요.
    [macos] macOS에서는 가상 DualSense 에뮬레이션을 사용할 수 없습니다. 직접 연결을 사용하세요.
   *[linux] DualShock 4 또는 DualSense를 에뮬레이션하려면 설정 → 시스템 권한에서 가상 DualSense를 설정하세요.
}

platform-vigem-missing-notice = { $os ->
    [windows] ViGEmBus를 찾을 수 없습니다. Nefarius ViGEmBus를 설치하세요.
    [macos] macOS에서는 가상 컨트롤러 에뮬레이션을 사용할 수 없습니다. 직접 연결을 사용하세요.
   *[linux] Xbox 360 컨트롤러를 에뮬레이션하려면 설정 → 시스템 권한에서 가상 컨트롤러를 설정하세요.
}

platform-vds-tooltip-ready = { $os ->
    [windows] usbip-win2로 가상 USB DualSense 에뮬레이션
   *[linux] 가상 DualSense 에뮬레이션
}

platform-vds-tooltip-missing = { $os ->
    [windows] usbip-win2 드라이버(vadimgrn/usbip-win2)를 직접 설치해야 합니다
    [macos] macOS에서 사용할 수 없습니다. 직접 연결을 사용하세요.
   *[linux] 설정 → 시스템 권한에서 권한을 설정하세요.
}

platform-cloak-unavailable-notice = { $os ->
    [windows] HidHide 드라이버가 설치되지 않았습니다
    [macos] macOS에서는 물리 컨트롤러를 숨길 수 없습니다
   *[linux] 컨트롤러를 숨기려면 설정 → 시스템 권한에서 권한을 설정하세요.
}

platform-cloak-error-prefix = { $os ->
    [windows] HidHide 오류
   *[linux] 컨트롤러를 숨길 수 없습니다
}

platform-cloak-tooltip-on = { $os ->
    [windows] HidHide로 물리 DualSense를 숨겼습니다. 클릭하면 다시 표시됩니다.
   *[linux] 게임과 앱에서 물리 DualSense를 숨겼습니다. 클릭하면 다시 표시됩니다.
}

platform-cloak-tooltip-off = { $os ->
    [windows] 중복 입력 방지를 위해 HidHide로 물리 DualSense 숨기기
    [macos] macOS에서는 물리 DualSense를 숨길 수 없습니다
   *[linux] 중복 입력을 방지하기 위해 게임에서 물리 DualSense 숨기기
}

platform-audio-device-card-title = { $os ->
    [windows] Windows 오디오 장치(스피커 및 마이크)
    [macos] 시스템 오디오 장치(CoreAudio)
   *[linux] 시스템 오디오 장치(PipeWire 또는 PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] Windows에 가상 오디오 장치를 등록하려면 usbip-win2 드라이버가 필요합니다.
    [macos] macOS에서 가상 시스템 오디오 장치를 만들려면 CoreAudio HAL 플러그인이 필요합니다.
   *[linux] DualSense 오디오 장치를 만들려면 장치 권한이 필요합니다.
}

platform-usb-mic-note = { $os ->
    [windows] USB로 연결하면 컨트롤러 마이크가 일반 USB 마이크로 작동합니다. Windows 소리 설정 또는 앱에서 ‘DualSense Wireless Controller’를 입력으로 선택하세요. 위 레벨 미터는 Bluetooth 마이크의 신호를 표시합니다.
    [macos] USB로 컨트롤러 마이크를 사용하려면 시스템 설정 → 사운드 또는 앱에서 ‘DualSense Wireless Controller’를 입력 장치로 선택하세요.
   *[linux] USB로 컨트롤러 마이크를 사용하려면 소리 설정 또는 앱에서 ‘DualSense Wireless Controller’를 입력 장치로 선택하세요.
}

platform-open-driver-settings = { $os ->
    [windows] 드라이버 설정 열기
   *[linux] 권한 설정 열기
}

platform-audio-cloak-warning = { $os ->
    [windows] Bluetooth 마이크가 Steam에서 원치 않는 입력을 일으키지 않도록 HidHide로 물리 컨트롤러를 숨기고 가상 컨트롤러를 사용하세요.
    [macos] USB로 연결하면 macOS 사운드 설정에서 DualSense 마이크를 직접 사용할 수 있습니다.
   *[linux] Bluetooth 마이크를 사용할 때 게임의 중복 입력을 방지하려면 물리 컨트롤러를 숨기고 가상 컨트롤러를 사용하세요. Steam Input에는 물리 컨트롤러가 계속 표시될 수 있습니다.
}

platform-audio-speaker-desc = { $os ->
    [windows] Windows 소리 설정에 스피커 출력을 등록합니다
    [macos] 가상 스피커 출력입니다. macOS에서는 CoreAudio HAL 플러그인이 필요합니다.
   *[linux] PipeWire 또는 PulseAudio에 DualSense 스피커 출력을 만듭니다
}

platform-audio-mic-desc = { $os ->
    [windows] Windows 소리 설정에 마이크 입력을 등록합니다
    [macos] 가상 마이크 입력입니다. macOS에서는 CoreAudio HAL 플러그인이 필요합니다.
   *[linux] PipeWire 또는 PulseAudio에 DualSense 마이크 입력을 만듭니다
}

platform-sys-mic-badge = { $os ->
    [windows] Windows 마이크
    [macos] Mac 마이크
   *[linux] 시스템 마이크
}

platform-sys-mic-toggle-title = { $os ->
    [windows] 마이크 버튼으로 Windows 마이크 제어
   *[linux] 마이크 버튼으로 시스템 마이크 제어
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] Windows 기본 마이크의 음소거를 전환하고 주황색 LED를 동기화합니다. 음소거 버튼의 사용자 지정 할당이 비활성화됩니다.
    [macos] 기본 CoreAudio 마이크의 음소거를 전환하고 주황색 LED를 동기화합니다. 음소거 버튼의 사용자 지정 할당이 비활성화됩니다.
   *[linux] 기본 PipeWire 또는 PulseAudio 마이크의 음소거를 전환하고 주황색 LED를 동기화합니다. 음소거 버튼의 사용자 지정 할당이 비활성화됩니다.
}

platform-sys-mic-locked-info = { $os ->
    [windows] 음소거 버튼이 Windows 마이크를 제어하고 있습니다. 버튼 할당이나 단축키를 변경하려면 위 옵션을 끄세요.
   *[linux] 음소거 버튼이 시스템 마이크를 제어하고 있습니다. 버튼 할당이나 단축키를 변경하려면 위 옵션을 끄세요.
}

platform-hotkey-record-prompt = { $os ->
    [windows] 아무 키나 누르세요… (Esc로 취소)
   *[linux] 이 창에서 아무 키나 누르세요… (Esc로 취소)
}

platform-macro-step-record-prompt = { $os ->
    [windows] 이 단계의 키를 누르세요… (Esc로 취소)
   *[linux] 이 창에서 이 단계의 키를 누르세요… (Esc로 취소)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] 컨트롤러가 연결된 동안 배터리 잔량을 별도 트레이 아이콘으로 표시합니다. 아이콘을 한 번 고정하면 연결 해제 시 자동으로 숨겨집니다.
    [macos] 컨트롤러가 연결된 동안 배터리 잔량을 별도 메뉴 막대 아이콘으로 표시합니다.
   *[linux] 컨트롤러가 연결된 동안 배터리 잔량을 별도 트레이 아이콘으로 표시합니다.
}

platform-run-at-startup-title = { $os ->
    [windows] Windows 시작 시 실행
   *[linux] 로그인할 때 실행
}

platform-run-at-startup-desc = { $os ->
    [windows] Windows에 로그인할 때 DSMaster를 자동으로 실행합니다
    [macos] macOS에 로그인할 때 DSMaster를 자동으로 실행합니다
   *[linux] 로그인할 때 DSMaster를 자동으로 실행합니다
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] 시작 프로그램 레지스트리 오류
    [macos] 로그인 항목 오류
   *[linux] 자동 시작 오류
}

platform-drivers-card-title = { $os ->
    [windows] 시스템 드라이버
   *[linux] 시스템 권한
}

platform-settings-subtitle = { $os ->
    [windows] 앱 시작, 알림, 연동, 시스템 드라이버 및 로컬 구성
   *[linux] 앱 시작, 알림, 연동, 시스템 권한 및 로컬 구성
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] 손쉬운 사용
   *[linux] 가상 컨트롤러
}

platform-vigem-row-desc = { $os ->
    [windows] 가상 Xbox 360 및 DualShock 4 컨트롤러를 에뮬레이션합니다
    [macos] 컨트롤러 버튼을 마우스, 키보드 및 미디어 키에 할당하려면 필요합니다
   *[linux] Xbox 360 컨트롤러, 마우스 및 키보드를 에뮬레이션할 수 있습니다
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] 입력 모니터링
   *[linux] 컨트롤러 접근
}

platform-hidhide-row-desc = { $os ->
    [windows] 물리 DualSense를 숨겨 중복 입력을 방지합니다
    [macos] USB와 Bluetooth를 통해 DualSense 입력을 읽으려면 필요합니다
   *[linux] DSMaster가 DualSense 입력을 읽고 게임에서 숨겨 중복 입력을 방지할 수 있게 합니다
}

platform-hidhide-row-desc-arm64 = 중복 입력을 방지하기 위해 물리 DualSense를 숨깁니다 · ARM64 수동 설치 (가이드 열기)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] 가상 컨트롤러 및 숨기기
   *[linux] 가상 DualSense
}

platform-vds-row-desc = { $os ->
    [windows] DualSense 에뮬레이션용 가상 USB 호스트입니다. 엄격한 치트 방지 시스템을 사용하는 게임에서는 직접 연결을 사용하세요.
    [macos] macOS는 Xbox 360, DS4 및 DualSense 에뮬레이션과 컨트롤러 숨기기를 지원하지 않습니다. 직접 연결을 사용하세요.
   *[linux] DualShock 4 또는 DualSense를 에뮬레이션할 수 있습니다. 엄격한 치트 방지 시스템을 사용하는 게임에서는 직접 연결을 사용하세요.
}

platform-driver-install-button = { $os ->
    [windows] 설치
    [macos] 시스템 설정 열기
   *[linux] 권한 설정
}

platform-driver-status-ok = { $os ->
    [windows] 설치됨
    [macos] 허용됨
   *[linux] 준비됨
}

platform-driver-status-missing = { $os ->
    [windows] 설치되지 않음
    [macos] 허용되지 않음
   *[linux] 접근 권한 없음
}

platform-driver-phase-downloading = { $os ->
    [windows] 다운로드 중…
    [macos] 여는 중…
   *[linux] 준비 중…
}

platform-driver-phase-running = { $os ->
    [windows] 설치 중…
    [macos] 여는 중…
   *[linux] 인증 중…
}

platform-drivers-missing-hint = { $os ->
    [windows] 누락된 드라이버 옆의 설치를 눌러 공식 설치 프로그램을 실행하세요
    [macos] 시스템 설정을 열고 DSMaster에 입력 모니터링과 손쉬운 사용 권한을 허용하세요
   *[linux] DSMaster가 컨트롤러에 접근할 수 있도록 권한을 설정하세요. 암호는 한 번만 요청됩니다.
}

platform-drivers-refreshed-notice = { $os ->
    [windows] 드라이버 상태를 새로 고쳤습니다
   *[linux] 권한 상태를 새로 고쳤습니다
}

platform-custom-popup-desc = { $os ->
    [windows] Windows 기본 알림 대신 DSMaster 오버레이를 사용합니다
    [macos] 컨트롤러 상태를 알립니다. 알림 소리를 선택적으로 켤 수 있습니다.
   *[linux] 표준 데스크톱 알림 대신 DSMaster 오버레이를 사용합니다
}

platform-driver-install-started = { $os ->
    [windows] { $name } 설치 프로그램 다운로드 중…
    [macos] 시스템 설정을 여는 중…
   *[linux] 장치 권한 설정 준비 중…
}

platform-driver-install-running = { $os ->
    [windows] { $name } 설치 프로그램 실행 중…
    [macos] 시스템 설정에서 개인정보 보호 및 보안을 여는 중…
   *[linux] 암호 입력을 기다리는 중…
}

platform-driver-installed-restart = { $os ->
    [windows] { $name } 설치가 완료되었습니다. Xbox 360과 DS4를 활성화하려면 DSMaster를 재시작하세요.
    [macos] 시스템 설정을 열었습니다. 권한을 부여하고 안내가 표시되면 DSMaster를 재시작하세요.
   *[linux] 권한을 설정했습니다. 적용하려면 컨트롤러를 다시 연결하세요.
}

platform-driver-installed = { $os ->
    [windows] { $name } 설치가 완료되었습니다
    [macos] 시스템 설정을 열었습니다. 권한을 부여하고 안내가 표시되면 DSMaster를 재시작하세요.
   *[linux] 권한을 설정했습니다. 적용하려면 컨트롤러를 다시 연결하세요.
}

platform-driver-install-incomplete = { $os ->
    [windows] { $name } 설치 프로그램이 종료되었습니다. 다시 확인하거나 안내에 따라 컴퓨터를 재시작하세요.
    [macos] 시스템 설정을 열었습니다. DSMaster에 입력 모니터링 및 손쉬운 사용 권한을 허용하세요.
   *[linux] 설정을 마쳤지만 아직 접근할 수 없습니다. 컨트롤러를 다시 연결하거나 다시 로그인한 뒤 다시 확인을 클릭하세요.
}

platform-driver-install-failed = { $os ->
    [windows] { $name } 설치 실패: { $err }
   *[linux] 권한 설정 실패: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] { $name } 공식 설치 프로그램을 다운로드하는 중…
    [macos] 시스템 설정을 여는 중…
   *[linux] 권한 설정을 준비하는 중…
}

platform-driver-footer-running = { $os ->
    [windows] 계속하려면 { $name } 설치를 완료하세요
    [macos] 시스템 설정 → 개인정보 보호 및 보안에서 DSMaster를 허용하세요
   *[linux] 설정을 완료하려면 안내에 따라 암호를 입력하세요
}

action-select = 선택…
notice-tray-unavailable-minimized = 시스템 트레이를 찾을 수 없어 창을 최소화했습니다.
notice-reset-to-default = 기본값으로 초기화했습니다
