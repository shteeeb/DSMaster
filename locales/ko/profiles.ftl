profiles-title = 프로필
profiles-subtitle = 게임 창을 활성화하면 해당 게임 설정을 자동으로 적용합니다
profiles-auto-switch = 자동 전환
profiles-import-dsx = DSX에서 가져오기
profiles-new = 새 프로필

profiles-moved-game = ‘{ $from }’에서 { $exe }을(를) 이동했습니다
profiles-link-game-prompt = 게임 연결
profiles-clipboard-empty = 클립보드에 가져올 텍스트가 없습니다
profiles-clipboard-invalid = 클립보드의 내용이 유효한 DSMaster 프로필 TOML이 아닙니다
profiles-imported-default-name = 가져온 프로필
profiles-imported-notice = ‘{ $name }’ 프로필을 가져왔습니다
profiles-dsx-not-installed = Steam 라이브러리에 DSX가 설치되어 있지 않습니다
profiles-dsx-none-found = DSX 프로필을 찾을 수 없습니다
profiles-dsx-imported = { $count ->
    [one] DSX 프로필 1개를 가져왔습니다
   *[other] DSX 프로필 { $count }개를 가져왔습니다
}
profiles-copied-toml = ‘{ $name }’을(를) 클립보드에 복사했습니다
profiles-export-failed = 내보내기 실패: { $err }

profiles-no-games = 게임 없음
profiles-games-count = 게임 { $count }개
profiles-default-buttons = 기본 버튼
profiles-remapped-buttons = { $count ->
    [one] 버튼 1개 재할당됨
   *[other] 버튼 { $count }개 재할당됨
}
profiles-summary = { $emu } · 응답 곡선: { $curve } · { $remapped }
profiles-active-badge = 활성 프로필
profiles-activate = 활성화

profiles-controllers-title = 컨트롤러
profiles-controllers-desc = 고정된 컨트롤러는 게임이 다른 컨트롤러의 프로필을 바꿔도 이 프로필을 유지합니다.
profiles-unpin-tip = 고정을 해제하고 활성 프로필 사용
profiles-following-active = 활성 프로필 사용 중
profiles-use-here = 여기에 적용

profiles-games-title = 게임
profiles-add-game = 게임 추가
profiles-games-desc-on = 목록에 있는 게임의 창을 활성화하면 이 프로필을 사용합니다.
profiles-games-desc-off = 자동 전환이 꺼져 있어 이 게임들로 전환해도 프로필이 바뀌지 않습니다.
profiles-games-empty = 연결된 게임이 없습니다.
profiles-picker-running = 실행 중
profiles-picker-recent = 최근 사용
profiles-picker-empty = 게임을 한 번 실행하면 여기에 표시됩니다.
profiles-browse-exe = 게임 .exe 파일 찾아보기…

profiles-duplicate = 복제
profiles-copy-toml = TOML로 복사
profiles-reset-settings = 설정 초기화
profiles-delete-confirm-msg = ‘{ $name }’을(를) 삭제할까요? 이 작업은 되돌릴 수 없습니다.
profiles-delete-confirm-btn = 삭제 확인

profiles-numbered-name = 프로필 { $number }
