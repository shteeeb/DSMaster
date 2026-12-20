settings-title = 설정

settings-tab-general = 일반
settings-tab-drivers = { $os ->
    [windows] 드라이버
   *[linux] 권한
}
settings-tab-integrations = 연동
settings-tab-updates = 업데이트 및 데이터

settings-language-title = 언어
settings-language-desc = DSMaster에 표시할 언어를 선택하세요
settings-language-system = 시스템 언어

enum-theme-dark = 어둡게
enum-theme-light = 밝게
enum-theme-system = 시스템 설정 사용

enum-appear-auto-white = 자동 (흰색)
enum-appear-auto-black = 자동 (검은색)
enum-appear-ds-white = DS 흰색
enum-appear-ds-black = DS 검은색
enum-appear-edge-white = Edge 흰색
enum-appear-edge-black = Edge 검은색

settings-appearance-title = 모양
settings-appearance-subtitle = 색상 팔레트, 강조 색상, 시스템 테마, 알림에 표시할 컨트롤러 이미지
settings-appearance-mode = 표시 모드
settings-appearance-mode-desc = 어두운 테마, 밝은 테마 또는 시스템 테마를 선택합니다
settings-palette-title = 색상 팔레트
settings-palette-desc = 각 카드에서 해당 팔레트를 적용한 DSMaster를 미리 볼 수 있습니다.
settings-accent-title = 강조 색상
settings-accent-default-tip = { $palette }의 기본 강조 색상({ $accent }) 사용
settings-accent-lightbar = 라이트바
settings-accent-lightbar-tip = 활성 프로필의 라이트바 색상에서 대비를 조정한 강조 색상을 만듭니다
settings-accent-desc-lightbar-active = 대비를 조정한 활성 프로필의 라이트바 색상을 사용합니다
settings-accent-desc-lightbar-fallback = 팔레트 기본 색상을 사용 중입니다. 조명에서 고정 또는 반응형 라이트바 색상을 켜세요.
settings-accent-desc-default = 활성 팔레트의 기본 강조 색상을 사용합니다
settings-accent-desc-custom = 스위치, 슬라이더, 활성 탭 및 포커스 테두리에 적용됩니다
settings-popup-art-title = 알림에 표시되는 컨트롤러 이미지
settings-popup-art-desc = DualSense와 Edge를 자동으로 구분합니다. 흰색, 검은색 또는 특정 모델을 선택할 수도 있습니다.
settings-reduce-motion-title = 동작 줄이기
settings-reduce-motion-desc = 컨트롤 이동, 카드 순차 등장 및 미세한 전환 효과를 끕니다

settings-startup-title = 시작 및 시스템 트레이
settings-no-tray-title = 시스템 트레이를 찾을 수 없습니다
settings-no-tray-body = 창을 닫으면 DSMaster가 종료됩니다.
settings-work-bg-title = 백그라운드에서 실행
settings-work-bg-desc = 창을 닫아도 시스템 트레이에서 계속 실행합니다
settings-start-min-title = 최소화하여 시작
settings-start-min-desc = 시작할 때 창을 열지 않고 시스템 트레이에서 실행합니다
settings-sep-batt-title = 배터리 아이콘 따로 표시
settings-hide-to-tray = 시스템 트레이에 숨기기

settings-drivers-recheck = 다시 확인
settings-drivers-finishing = 마무리 중…
settings-drivers-refreshing = { $name } 상태를 새로 고치는 중…
settings-drivers-installing-title = { $os ->
    [windows] 드라이버 설치 중
   *[linux] 권한 설정 중
}
settings-drivers-action-rec = 조치 권장
settings-drivers-not-supported = 지원되지 않음
settings-active-hw-title = 활성 하드웨어
settings-active-hw-desc = 현재 USB 또는 Bluetooth로 감지된 컨트롤러
settings-active-hw-none = 감지된 컨트롤러 없음
settings-active-hw-multi = { $count }대 연결됨 · { $model } ({ $transport })

settings-notif-title = 알림
settings-notif-test = 알림 테스트
settings-notif-desktop-title = 데스크톱 알림
settings-notif-desktop-desc = 컨트롤러 연결, 연결 해제 또는 배터리 부족 시 알림을 표시합니다
settings-notif-custom-title = 사용자 지정 팝업 알림
settings-notif-sound-title = 사용자 지정 알림 소리
settings-notif-sound-desc = 컨트롤러 팝업이 나타나면 사용자 지정 소리를 재생합니다
settings-notif-vol-label = 알림 소리 음량
settings-notif-size-title = 사용자 지정 팝업 크기
settings-notif-size-desc = 현재 배율: { $scale }%
settings-notif-conn-title = 연결 및 연결 해제 알림
settings-notif-conn-desc = DualSense를 연결하거나 연결 해제할 때 알립니다
settings-notif-low-title = 배터리 부족 알림
settings-notif-low-desc = 배터리가 설정한 잔량 이하로 떨어지면 알립니다

settings-integrations-title = 연동 (CemuHook 및 DSX 모드)
settings-dsu-title = CemuHook / DSU 서버
settings-dsu-desc = 보정된 자이로와 가속도계 및 터치패드 데이터를 에뮬레이터(Cemu, Dolphin, Ryujinx, RPCS3)로 전송합니다
settings-dsu-listening = { $clients ->
    [one] 127.0.0.1:{ $port }에서 수신 대기 · 클라이언트 1개
   *[other] 127.0.0.1:{ $port }에서 수신 대기 · 클라이언트 { $clients }개
}
settings-starting-on-port = 포트 { $port }에서 시작 중
settings-dsx-title = DSX UDP 모드 서버
settings-dsx-desc = DSX UDP 포트(6969)를 사용해 게임 모드가 적응형 트리거와 LED를 제어할 수 있게 합니다
settings-dsx-state-active = 모드가 제어 중
settings-dsx-state-waiting = 모드를 기다리는 중
settings-dsx-listening = 127.0.0.1:{ $port }에서 수신 대기 · { $state } (패킷 { $packets }개)
settings-dsx-reset-btn = 모드 제어 해제
settings-dsx-reset-notice = DSX 모드의 제어를 해제했습니다

settings-updates-title = 업데이트
settings-updates-checking = 확인 중…
settings-updates-updating = 업데이트 중…
settings-updates-check-now = 지금 확인
settings-updates-ready = DSMaster v{ $version }을 설치할 준비가 되었습니다
settings-updates-verified = GitHub Releases의 SHA-256 체크섬으로 검증했습니다.
settings-updates-auto-title = 시작 시 업데이트 확인
settings-updates-auto-desc = 백그라운드에서 GitHub Releases에 새 DSMaster 버전이 있는지 확인합니다
settings-updates-installed-title = 설치된 버전
settings-updates-installed-desc = 출처: GitHub Releases (tassak-dozu/DSMaster)

settings-config-title = 구성 및 데이터
settings-config-subtitle = 프로필과 앱 설정을 TOML 형식으로 로컬에 저장합니다
settings-config-open-folder = 구성 폴더 열기
settings-config-open-failed = 폴더를 열 수 없습니다: { $err }
settings-config-reload = 디스크에서 다시 불러오기
settings-config-reloaded = 구성을 다시 불러왔습니다
settings-config-reset = 모든 설정 초기화
settings-config-reset-done = 설정을 기본값으로 되돌렸습니다

updater-available-notice = 업데이트 사용 가능: v{ $version }
updater-up-to-date = 최신 상태
updater-up-to-date-notice = DSMaster v{ $version }은 최신 버전입니다
updater-downloading = DSMaster v{ $version } 다운로드 중…
updater-verifying = v{ $version }의 SHA-256 체크섬을 검증하는 중…
updater-extracting = DSMaster v{ $version }의 압축을 푸는 중…
updater-failed = 업데이트 실패: { $err }
updater-phase-downloading = 다운로드 중…
updater-phase-verifying = 검증 중…
updater-phase-extracting = 압축 해제 중…
updater-phase-restarting = 재시작 중…
updater-phase-failed = 실패

updater-checking-releases = GitHub Releases 확인 중…
