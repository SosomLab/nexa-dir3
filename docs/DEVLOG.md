# DEVLOG — 날짜별 요약

> 시간 역순. 항목당 1~2줄. 상세는 journal.

## 2026-12-22

- **발행 뒤 최신화**: CI 78e18d6 3-OS ✓(macOS 포함 · 러너 취소 해소) · winget #513430 MERGED · choco 0.30.3 Approved · 브랜치 main뿐 · 미발행분 0 · 남음 = 🖐 실기(Windows T-208 · macOS Shottr) → [12-22 §3](journal/2026-12-22.md)
- **★ v0.30.3 공개**(1aba38c · gate full ★ 874/0 · release run 50854793283 · winget PR #513430 제출 · choco push · linux-repo ✓ · Windows 실기 없이 발행 = 사용자 지시) + **macOS 투명도 = 창 틀 뷰 알파**(1b5c4f9 · nexa-sql 6148b0ae 이식 · kCGWindowAlpha 0.949 → 1.0 · 캡처 도구 창 모드 인식) → [12-22 §1~§2](journal/2026-12-22.md)

## 2026-11-15

- **회차 마감 확인**(코드 변경 없음): 11-14 커밋 9건 CI 3-OS ✓ · 디버그 실행 · 계산 컬럼/폴더 크기 정렬 사용법 안내(계산 컬럼 정렬도 늦게 온 폴더 크기 반영 — 코드 확인) · 이 PC 개발 잔여 0 · 사용자 결정 4 · 다음 = Windows PC 실기 → 0.30.3 → [11-15 §1](journal/2026-11-15.md)

## 2026-11-14

- **★ GAP-056 터미널 → 명령 주입**(폴더 이름 `$(…)` 실행 · 3-OS · 0.30.2 포함 → 25adf59 셸별 인용) · 정의 창 두 칸(652306f) · T-166 상한/네트워크 제외(d1d8fe4 · 수동 결함 → b0bb98b) · 순회 2차 결함 중복 3 · 동기화 4(대상 더 새 파일 덮어쓰기 확인창) · gate full ★ 872/0 → [11-14 §6](journal/2026-11-14.md)
- **후속 3커밋**: 유휴 프레임 원인 확정 · 폴더 크기 결과 묶음(7c9af1a · 계산 중 full 22~32 → 4) · 완료 안내 덮임 6곳(bb10b9c) · 계산 컬럼 정규식 함수(69d0791) · gate full ★ 868/0 · 실기 3건 ✓ → [11-14 §5](journal/2026-11-14.md)
- **사용자 지시 5건**: GAP-053 삭제 잔여(Linux 재현 · 전후 실패 5 → 1) · GAP-054 깜빡임(빈칸 92 → 0) · NEW-061 크기 정렬 · NEW-060 계산 컬럼 1단계 · gate full ★ 858/0 → [11-14 §3](journal/2026-11-14.md)
- **계산 컬럼 ✅**(5824c46 · 재기동 결함 실기 적발 → 572efa3) · GAP-055 압축 링크 알림(239825d) · 하네스 `\,` · gate full ★ 863/0 → [11-14 §4](journal/2026-11-14.md)
- **Linux PC 기준선**: rust 1.100(11-09) clippy 새 lint로 gate 빨강 → 6곳 기계적 수정(28ca14d · 30a3944) + 시험 고정물 누수 12건 · gate full ★ 846/0 · T4 45/0 · CI macOS 흔들림 처방(f15577b) · **T-212 ✅**(25049f6 · 시험 · T4 Temp 격리) · CI 3-OS ✓ · 결정 대기 2(toolchain 고정 · 전역 규칙 설치) → [11-14 §1~§2](journal/2026-11-14.md)

## 2026-11-12

- **회차 마감**: Linux 시험 종료(결함 0) · 브랜치 main뿐 · STATUS 11-02 ~ 11-04 archive · 시험 고정물 누수 12건(개발 판단) · 다음 = Windows PC 실기 → 0.30.3 · 🖐 이월 6건 → [11-12 §2](journal/2026-11-12.md)
- **Linux 회차**: 최신화(nexa-ui eae2d98) · gate full ★ 846/0(1차 = TMPDIR 저장소 안 거짓 실패 → T-211 가드 1cd26f3) · 기능 · 성능 · 사용성 시험 결함 0(설치본 0.30.2와 성능 같음) · 852 기록 정정 → [11-12 §1](journal/2026-11-12.md)

## 2026-11-09

- **폴더 크기 계산 4차 ✅ 6723b46**(NEW-037 · T-166 · 사용자): 보이는 행 우선(안 보이는 열 작업 선점 취소 · 진행값 ≥ 보존) · `dock.folder_size_ttl_s` 1800 · mtime 가드 · 무효화 통일(영향 경로 · 완전 삭제 · `view.refresh`) · 보이는 폴더 행 감시 · 시험 5 · gate full 852/0(1차 clippy 2건 → 수정) · 기록 27dd3cd CI ✓ 42564619208 · 감시 범위 평가 §9-1(3-OS 비재귀 · ≈250 ms · 깊은 하위 = TTL/F5 · 확장 후보 4) → [11-09 §9](journal/2026-11-09.md)
- **`_collab/` 제거**(사용자): 10-25 협업 실기용 형제 세트 worktree 3(dir3 · nexa-ui · nexa-license) · 11-02 이후 미사용 · 모두 main 포함 · 변경 0 → remove + 폴더 삭제 · docs/15 §2 "상시 두지 않는다" → [11-09 §8](journal/2026-11-09.md)
- **워크트리 `nexa-dir3-wt-perf` 제거**(사용자): 10-18 683b9ec perf 측정용 · main 포함 · 변경 0 · 427 MB → 제거 · 남은 워크트리 = `_collab/nexa-dir3` 1개 → [11-09 §7](journal/2026-11-09.md)
- **회차 마감**: 앱 전송 UI QA ✓(취소 · 큐 · 복원 · 실행 취소 · 복제 · 긴 이름) · 열린 코드 결함 0 · main 미발행분 → 다음 = Windows PC 실기 → 0.30.3(태그 별도 승인) · Linux 실기 4건 미회신 이월 → [11-09 §6](journal/2026-11-09.md)
- **Linux 기능 QA**: 차등 시험 40건 · 결함 3건 수정(T-208 긴 이름 회귀 a0c2052 · GAP-051 끊어진 링크 cb8224f · GAP-052 d1bec06) · T-210 · T-205 ⓑ · Windows rename 재시도 72f703a · gate full ★ 841/0 · CI 42501728623 ✓ → [11-09 §5](journal/2026-11-09.md)
- **T-208 나이 가드 33eef06**(폴더 쓸기 = 죽은 pid + 1시간 무변경 · 공유 폴더 보호) · gate full ★ 839/0 · CI 42499254624 ✓ · Linux 재검증 ✓ · T-208 열린 것 0 → [11-09 §4](journal/2026-11-09.md)
- **T-208 후속 2f3a512**: 전송 시작 때 대상 폴더 죽은 pid `tmp` 쓸기 · kill-resume 패턴 정정 · +21 µs/파일 수용 · gate full ★ 839/0 · CI 42498056871 ✓ · Linux 재판정 ✓ → [11-09 §3](journal/2026-11-09.md)
- **T-208 ✅ 6164ed8**(새 대상도 스테이징 → 커밋 · 사용자 결정 ⓒ) · gate full ★ 838/0 · CI 42496860659 ✓ · Linux 실측 = 강제 종료 직후 잘린 최종 이름 0 · 앱 "버림" 정리 · 열림 3 = 저널 없는 nexa-copy `tmp` 잔여 · kill-resume 패턴 · 개별 파일 다수 +53 % → [11-09 §2](journal/2026-11-09.md)
- **v0.30.2 Linux 판정 ✓**(격리 Xvfb 창 속성 5/10 · `dialog_keeps_active` on/off · T4 45/0) · T-206 · T-207 2cce6e8 · f73c752 · gate full ★ 835/0 · CI 42494540747 ✓ · choco 0.30.2 승인 · winget #468006 정체 지속 → [11-09 §1](journal/2026-11-09.md)

## 2026-11-06

- **최신화**: origin/main = fa3ce24 · CI 3-OS ✓(c463c04 · fa3ce24) · 공개 최신 v0.30.2 · choco 0.30.2 Submitted · winget #468006 정체(T-207) · 브랜치 main뿐 · 워크트리 2 · 열린 결정 1(T-208) → [11-06 §4](journal/2026-11-06.md)
- **v0.30.2 공개 ✅**(사용자): 638c9b2 투명도 기본 5/10 · `window.dialog_keeps_active` · 승격 c463c04 · gate full 841/0 · 선검증 42210670802 ✓ · 태그 run 42213102772 ✓ · 자산 9 · brew a429fb5 · linux-repo ✓ · choco 2건 제출 · winget 건너뜀(#468006 · T-207) · 본문 수동 보강 → [11-06 §3](journal/2026-11-06.md)
- **세션 분담 · 세마포어 규칙 반영(사용자)**: 전역 `~/.claude/CLAUDE.md`(11-05 · 11-06 개정) 연결 — docs/15 §5(분담표 · dir3 파일 소유표 · SEM 절차 · 협업 push) + CLAUDE.md §5 1줄 → [11-06 §1](journal/2026-11-06.md)
- **최신화**: origin/main = 778144c · CI 42161148219 ✓ 3-OS(11-05 macOS 미확인 해소) · 브랜치 main뿐 · 워크트리 2 남음 · 열린 결정 2(T-208 · v0.30.2) → [11-06 §2](journal/2026-11-06.md)

## 2026-11-05

- **macOS PC 전체 점검 마감**: GAP-049(꽉 찬 볼륨 복사 무한 재시도 · 맥 공개판 전부) · GAP-050(`.app` 크기 "96 B") · T-137 맥(`NDIR_NO_ACTIVATE` 백그라운드 전용 + 알파 0 = 포커스 전환 · 보이는 창 0) · 스크립트 bash 3.2 결함 · gate full ★ 836/0 · T4 45/0 · CI ubuntu/windows ✓ · macOS 재실행 대기 · 패키징 x86_64 ✓ · 열린 결정 = T-208 부분 파일 · v0.30.2 → [11-05 §1](journal/2026-11-05.md)

## 2026-11-04

- **macOS PC 전체 점검 착수**: GAP-049 맥 꽉 찬 볼륨 복사 무한 재시도 적발(공개판 전부) → 6a76b6f 수정 · 실볼륨 검증 ✓ · 협업 판정 10건 ✅(병합 · APFS 대소문자/NFD · 교차 볼륨 · kill -9 재개 · 둘째 인스턴스 · GAP-046 …) · 사용자 실기 체크리스트 6 → [11-04 §8](journal/2026-11-04.md)
- **회차 마감**: Release 본문 보강 ⓐ ✓(협업 대조 일치) · winget = 사용자 ⓑ(#468006 재스캔 요청 코멘트 · 대기 · 0.30.1 수동 제출 없음 · T-207에 가드 경고 보강) · 다음 = RDP 실기 · Linux 실기 5건 · choco 검수 · #468006 추적 → [11-04 §7](journal/2026-11-04.md)
- **v0.30.1 공개 ✅**(태그 62c25d3 · release run 41830986654 · 자산 9 · brew · linux-repo ✓ · choco 검수 대기) · **winget 제출 안 됨 = #468006 정체**(T-207) · Release 본문에 태그 주석 없음(T-206) → [11-04 §6](journal/2026-11-04.md)
- **v0.30.1 승격 62c25d3**(시험 835/0 · T4 45/0 · CI 3499fe4 ✓) · GAP-046 ~ 048 수정본 Linux 격리 실측 ✓ · 다음 = 선검증 → 태그 → [11-04 §5](journal/2026-11-04.md)
- **Linux PC 동작 점검**: A1 ~ A11 · GAP-043 ~ 048 수정(029dd15 · a1e6555 · d71fb87 · 7edc21b · 3499fe4 · 시험 835/0 · T4 45/0) · 결정 = GAP-046 끝까지 삭제 + 실패 목록 · 0.30.1 발행 · T-203 ⑤ 복사 재측정(VMware · 참고용 · 뚜렷한 이득 없음 · "약 2배" 정정) → [11-04 §4](journal/2026-11-04.md)
- **회차 마감(개발 · 사용자 "진행사항 최신화 · commit · push")**: origin/main 28ccb74 · CI ✓ 3-OS · **GAP-042 교착 관련 코드 잔여 0** · 열린 것 = 사용자 결정 2(0.30.1 발행 · T-205) + 실기(RDP 재접속) → [11-04 §3](journal/2026-11-04.md)
- **GAP-042 ⓑ 구현 ✅ cd17f2d(개발)**: `platform/wintaskbar.rs` 서브클래스 선처리(`TaskbarCreated` → `DefWindowProcW`) · `guard_taskbar_created` 창 생성 19곳 · Win32 단위 시험 + 3-OS 정적 가드 · DR-38 · docs/27 이식 안내(형제는 요청 때) · gate full ★ 836/0 · CI **✗ Windows `budget` 단계**(check(ubuntu·macos) ✓ · plugins ✓ · fmt·clippy·test·smoke·selfcheck·T4 Windows 전부 ✓ · exe 8,148,480 B ≤ 10 MB ✓ · **`scripts/check-imports.ps1` 인박스 허용 목록에 `comctl32.dll` 미등재** → "NFR-B-5 위반" 판정 · 실제로는 comctl32 = Windows 인박스 DLL이라 거짓 양성 · 로컬 gate는 임포트 게이트를 안 돌려 못 잡음 · 개발 후속 커밋 = 허용 목록 + docs/27 주석 → 재CI) · 열린 결정 = 0.30.1 발행 여부 → [11-04 §2](journal/2026-11-04.md)
- **GAP-042 원인 확정(사용자 설치본 0.29.0 "응답 없음" · 1차 등재 fed8e3a → 철회 b728619 → 독립 재판독 동일 → 복원)**: 미니덤프(PowerShell `MiniDumpWriteDump`) + WinDbg cdb → **winit 0.30.13 `TaskbarCreated` 교착**(잠금 쥔 채 `AddTab` 동기 대기 → 테마 변경 → `WM_WINDOWPOSCHANGING` 재진입) · 계기 = RDP 재접속 · 0.30.0에도 있음 · 상류 #4563은 0.31에만 · **처방 ⓑ 우리 코드 보완 결정(사용자 · 포크·`[patch]` 없음 · dir3만 · `platform/` `SetWindowSubclass` 선처리 · 형제는 이식 안내 문서로)** · 개발 착수 → [11-04 §1](journal/2026-11-04.md)
- **세션 역할 확정(사용자)**: "개발" = 코드·빌드·시험·게이트·push·태그 · "협업" = 요구사항·리뷰·journal/DEVLOG/STATUS·커밋 문구·CI·채널 검수 → [11-04 §1-6](journal/2026-11-04.md)
- **저장소 최신화**: C:\Projects 10개 fetch · 5개 ff-pull(dir3 516 · nexa-sql 524 · beep 62 · ui 11 · clip 9) · 변경 분석 = 협업 보고서 · Bitbucket 11-12 SSH 호스트 변경 공지 → [11-04 §1-6](journal/2026-11-04.md)

## 2026-11-03

- **v0.30.0 공개 ✅(사용자)**: 가드 보강 90919ba(직전 판 검수 중 → 건너뜀) · 승격 dff5251 · gate 834/0 · CI ✓ · 선검증 ✓ · 태그 dff5251 · release run 41621963098(Release 자산 9 · linux-repo · brew · winget/choco 건너뜀 = 정책대로) → [11-03 §12](journal/2026-11-03.md)

- **회차 마감**: origin/main 00b61c5+기록 · 코드 14(0.30.0 후보) · 실기 GAP-040 ✅ · 7-Zip ✅ · WT = 제한 확정 · 미비 = 실기 5 · 결정 3 · 릴리스 0.30.0 실기 뒤 → [11-03 §11](journal/2026-11-03.md)

- **개발 이월 Windows 전부(사용자)**: 클립보드 가상 파일 붙여넣기 ✅ dc5b310(워커 · 마샬링 · undo · 이중 Release 시험 적발) · T-134 2차 ✅ 8496e5a(말줄임 통일) · T-93 잔여 ✅ d6f63ff(셸 프로세스 트리 메모리 · 보조 창 표면 전부) · T-94 = 이미 구현(정정) · T-95 플라이아웃 = 설계 결정 → 이월 → [11-03 §9](journal/2026-11-03.md)
- **T-147 ② 가상 파일 받기(사용자)**: Outlook 첨부 · zip 안 · MTP → Drop 반환 전 스테이징 동기 추출 → Staged 사건 → 이동 · 7-Zip 휘발 사본 확보 · `vfiles.rs`(3-OS) + `winvirtual.rs` · 시험 6 · 남은 = 클립보드 Ctrl+V → [11-03 §8](journal/2026-11-03.md)
- **A 항목 5개(사용자)**: T-161 ✅ 523d3ec · T-202 ④ 잔여 ✅ 94c9996(kill-resume-check.sh ★ OK) · T-134 1차 5d8603a(ndir-vfs 영어 · 가드) · **T-137 Windows ✅ 212dd36**(대체 데스크톱 · T4 45/0) · **T-147 ① ✅ 6386cd9**(글자 드롭 · `dnd.offer_text`) · 이월 = T-147 ② 가상 파일 · T-93~95 잔여 → [11-03 §7](journal/2026-11-03.md)
- **GAP-040 ✅**: Shift+Del 완전 삭제가 UI 스레드 동기 루프라 "응답 없음"(사용자 스크린샷) → 워커 + 틱 수거 · 상태줄 n/m · 실패분 [다시 시도]/[닫기] · 결정 = 잠금 사전 확인은 현재 유지(사용자) → [11-03 §6](journal/2026-11-03.md)
- **v0.29.0 공개 ✅(사용자)**: 버전 0.29.0 선택 · 승격 75ff1ef · gate full 819/0 · CI ✓ · 선검증 41587830952 ✓ · 태그 75ff1ef · release run 41588710450 전 잡 ✓ · 자산 9 · linux-repo · brew · choco Pending · winget #469333/#469334 · **GAP-041** 가드가 Portable 0.28.1 OPEN을 못 봄(검색 빈틈 · 수정) → [11-03 §5](journal/2026-11-03.md)
- **코드 5커밋**: eb561f3 콘솔 창 금지(`quiet_command` · 정적 가드) · d9bc687 DR-37 폴더 충돌 설정 + `--dir-conflict` · DR-36 완료 창 500 ms(가져오기 2000 유지 = 사용자 ⓐ) · 28c6fc1 GAP-034 상태줄 안내 4 s · **ba1fab1 GAP-039 창 묶음 투명도**(사용자 요청 · `window.blur_grace_ms`) · 70cf2c4 임시 폴더 정리 규칙(사용자 · disk-check ⑦ 나이 가드) · gate full 819/0 → [11-03 §2~§4](journal/2026-11-03.md)
- **세션 정리**: 이 세션 = "개발" · 11-02 18:43 멈춘 4묶음(미커밋 26파일) 확인 · 결정 1(`transfer.close_ms` 가져오기 ⓐ 2000 유지) → [11-03 §1 · §3](journal/2026-11-03.md)

## 2026-11-02

- **GAP-038 ✅ 91576ed**: 사용자 보고 — 폴더 Ctrl+C → Ctrl+V가 자기 안에 자기를 복사(붙여넣기 대상 = 선택 폴더 · 엔진 자기/하위 판정이 이동에만 · dir2 빈틈 계승 · 0.28.0/0.28.1 포함) → 부모에 순번 복제 "(2)" · 엔진은 복사도 `IntoSelf` · T3 + T1 · gate full 815/0 · CI 91576ed ✓ · fc62f7f ✓ · 사용자 실기 PID 24752(체크리스트 3) · 세션 역할 분담(사용자) · 0.28.2 = 사용자 결정 → [11-02 §4](journal/2026-11-02.md)
- **디스크 예산 규칙**(사용자): ded7080 · 79b0ebd disk-check.sh(⑥ 세션별 target) · CLAUDE.md §5 · docs/15 §2-9 · 측정 완료 = nexa-dir3 70.5 · **nexa-sql 245.5** · nexa-dir2 38.5 · nexa-ui 11.8 · C: Temp 56.3 GB · dir3 삭제 후보 58 GB · CI ded7080 재실행 ✓ → [11-02 §3](journal/2026-11-02.md)
- **회차 마감**: origin/main 8cc2c64 · main 전 커밋 CI ✓ · 공개 최신 v0.28.1 · 형제 저장소 차이 0 · 열린 결정 0 · 이월 = GUI 실기 나머지 · 0.28.1 채널 검수 · T-203 ⑤ → [11-02 §2](journal/2026-11-02.md)
- **v0.28.1 패치 공개 ✅**(GAP-036 · GAP-037): 태그 68d926b · 선검증 41320202068 ✓(perf-copy 첫 실행) · run 41320761542 전 잡 ✓ · 자산 9 · winget #468005/#468006 · choco 2건 검수 대기 · brew d567279 · linux-repo ✓ · 0.28.0 채널 승인 완료 · t203-bench 삭제 · T-203 ⑥ perf/copy-0.28.1.md · 04a318d bench-copy.sh 0 ms 표시 → [11-02 §1](journal/2026-11-02.md)

## 2026-11-01

- **마감 갱신 2**: origin/main 879e6c2 · CI 92812c6 run 41318842017 ✓ · 879e6c2 run 41318896076 ✓(3-OS) · 열린 결정 2(0.28.1 발행 = 개발 권고 · t203-bench 삭제) → [11-01 §25](journal/2026-11-01.md)
- **GAP-037 ✅ 92812c6**: 사용자 실기 — 선택된 폴더 쉐브론 클릭 = 이름 바꾸기(행 히트가 쉐브론 · 편집 칸을 안 거름 · T-149 ④ 회귀 · 0.28.0 포함) · T3 시험 · 0.28.1 = GAP-036과 묶어 사용자 결정 → [11-01 §24](journal/2026-11-01.md)
- **마감 갱신**: origin/main 7ea91bf · CI 168cac9 run 41317547028 ✓ · 7ea91bf run 41317599126 ✓(3-OS) · 열린 결정 2(0.28.1 · t203-bench 삭제) · C: 28 GB → [11-01 §23](journal/2026-11-01.md)
- **GAP-036 ✅ 168cac9**: 사용자 실기 — 내 PC 여유 공간이 갱신으로 안 바뀜(재열람이 용량 맵을 남겨 재조회 생략 · 10-18 회귀 · 0.28.0 포함) · T3 시험 추가 · 0.28.1 = 사용자 결정 → [11-01 §22](journal/2026-11-01.md)
- **Windows PC 회차 마감**: origin/main c82b952 · CI ✓ · 공개 최신 v0.28.0 · t203-bench 삭제 = 사용자 결정 대기 · 형제 저장소 차이 0 · 열린 결정 0 · 이월 = GUI 실기 6건 · T-203 ⑤ · 채널 검수 → [11-01 §21](journal/2026-11-01.md)
- **릴리스 후속**: CI 3-OS ✓(67fb104 · 71e2f38) · perf-copy.yml 첫 실행 ✓(run 41291607844 · 러너 Windows = seek Costly로 auto 0.8× · macOS auto 7.16×) · T-203 ⑥ = docs/perf/copy-0.28.0.md → [11-01 §20](journal/2026-11-01.md)
- **v0.28.0 공개 ✅**: 태그 d78a7e9 · run 41290929525 전 잡 10 ✓ · 자산 9 · winget #467764/#467765 OPEN · choco 2건 검수 대기 · brew 274552e · linux-repo ✓ → [11-01 §19](journal/2026-11-01.md)
- **T-203 ①~④ + D7 Windows 5회 중앙값**(브랜치 t203-bench · C: SSD auto 3.0×(small) · HDD small = fsync 지배 · 1회 관찰 철회) → [11-01 §18](journal/2026-11-01.md)
- **Windows 자동화 실측 ✓**(개발 · 8e548c2 · nexa-copy 재개 · 교차 볼륨 이동 + 검증 · 병합 = 최상위 항목 실패 · 앱 강제 종료 → 복원 · 작업 큐 · 해시 전수) → 사용자 실기 = GUI 6건 · 체크리스트 ④ 문구 정정 → [11-01 §17](journal/2026-11-01.md)
- **Windows 회차 · v0.28.0 배포 준비**: gate full ✓(810/0 · T4 45/0) · GAP-035 ✅ 8e548c2(Windows `process_alive` 접근 거부) · CI ✓ · 선검증 run 41278141759 ✓(초안 삭제) · 태그 주석 영어 보강(동작 변경 7 · Fixes) · rpm changelog 보강 · Windows 실기 체크리스트 8 · 태그 = 사용자 승인 대기 → [11-01 §16](journal/2026-11-01.md)
- **T-203 복사 성능 측정 편입 결정 7건**(전부 권고안 · CI 수동 + 릴리스 선검증 = 비율 기록 · 실기기 = OS별 · 벤치 보강 먼저) · Linux 1차 실측 = 참고용(fsync 없음) · 질문 규칙(Action Item 세분화) → [11-01 §15](journal/2026-11-01.md)
- **회차 마감**: CI 47340c7 ✓(3-OS · 회차 코드 전부 ✓) · 열린 결정 0 · 미진행 작업 5묶음 정리(STATUS) → [11-01 §14](journal/2026-11-01.md)
- **Linux 회차 후반**: T-199 창 투명도 Linux ✓(GAP-028 · ac2b2ff) · GAP-027 ✅ · GAP-029 ✅ · T-202 ④ 작업 큐 설계(docs/26 §12) · v0.28.0 재선검증 3회 ✓ · 태그 보류(사용자) · 0.27.0 노트 영어화 · **GAP-030 ✅**(재개 · 저널 started 줄 · 끊긴 이동 소실 재현 → 정책 무관 Skip 4ac8bd9) · **GAP-031 ✅**(Unix 교차 파일시스템 이동 3d4046f · 다른 마운트 드롭 기본 Copy) · **폴더 덮어쓰기 = 병합**(DR-35 · GAP-032 ✅ · 재현 3건 뒤 b12a137) · 시험 796/0 · 문서 통합 · 재선검증 4회차 ✓ · **작업 큐 슬라이스 1 · 2 · 3**(b7f77c2 · 2d86426 · eb8e127 · 47340c7) · GAP-033 ✅ · **작업 큐 ✅**(슬라이스 4 종결) · 디스크 사고 · 정리 · GAP-034 · 태그 보류(실기 대기) · 시험 808/0 → [11-01 §1~§13](journal/2026-11-01.md)

## 2026-10-31

- **Linux 회차 전반**: T-202 ① cdylib + 전 채널 동봉 · ② 재개 · ③ 속도 제한 · ⑤ 이동 검증 · ⑦ 미러 내용 비교 · GAP-026 · GAP-027 절반 · T-137 Linux T4 = Xvfb · 시험 790/0 → [10-31 §25~§31](journal/2026-10-31.md)
- **macOS 회차**: IOSurface 제시 · 부분 다시 그리기 · Finder 규칙 DnD 양방향 · 글자 드롭 · 번들 = 파일 + 앱으로 열기 · OS 아이콘/종류 이름 · 인-프로세스 Quick Look · NFD 검색/표시 · 패키징 검증 · T-114 · T-184 · T-201 · T-161 · T-187 ✅ · T-97 `ndir-xfer` + `nexa-copy --job/--progress/--report` · v0.28.0 승격 · 선검증 ✓ · 사고 2건(gate 적신호 push · 수정 없는 push) → [10-31 §0~§24](journal/2026-10-31.md)

## 2026-10-26

- **릴리스 뒤 마감 정리**(사용자 지시 · v0.27.0 공개 · 채널 4 · 기록 3커밋 · main = origin · 병합할 브랜치 없음 · 남은 것 = winget/choco 검수 · 설치본 교체) → [10-26 §24](journal/2026-10-26.md)

- **릴리스 v0.27.0 ✓**(fa12231 · 선검증 40279805020 · release run 40280642494 전 잡 ✓ · 공개 06:40:49Z · 자산 9 · brew 810f107 · winget #462011/#462012 OPEN · choco 0.27.0 pushed · linux-repo ✓) → [10-26 §23](journal/2026-10-26.md)

- **낮 마감 정리**(사용자 지시 · 코드 dir3 6 + nexa-ui 2 · 실기 ✓ 11건 · DR-33 · gate full ×3 · CI ✓ · main = origin · 병합할 브랜치 없음) → [10-26 §22](journal/2026-10-26.md)

- **사용자 결정 7건 DR-33**(3cab098 · 236 중복 = 주석(nexa-ui d60b8f5) · 정렬 삼각형 · Shift 없는 클릭 리셋 · 유휴 fps 현재 유지 · `ctxmenu.shell` always · dirwatch 두 결 · choco 0.24.0 건너뜀 · 전부 권장안) · STATUS 낡은 결정 대기 줄 해소 표시 · 매트릭스 내장 zip = NEW-058 분리(7ee2e86) → [10-26 §20~§21](journal/2026-10-26.md)

- **사용자 실기 ✓ ⑧ DEFLATE zip 압축/해제**(eed4dee 우클릭 › 압축 → 탐색기/7-Zip) — 10-26 실기 8건 전부 ✓ · 매트릭스 NEW-025 비고(상태 🚧 유지 = Linux xdg 항목 남음) → [10-26 §19](journal/2026-10-26.md)

- **행 메뉴 내장 zip "압축" = Windows/macOS에도**(eed4dee · 종전 Linux xdg 항목만 · 협업 기동 명령 실기 ✓ = 메뉴 항목 + a.zip DEFLATE) → [10-26 §18](journal/2026-10-26.md)

- **사용자 실기 ✓ 7건**(하위 폴더 검색 · 비교/미러 카드 · 일괄 이름 강조 · 성능 모드 3차 · 터미널 커서/여백 · 체크섬 · 중복 옵션) · 대기 = DEFLATE zip 열기 · 투명도 20 · Linux 항목 → [10-26 §17](journal/2026-10-26.md)

- **사용자 실기 ✓**: 이름 바꾸기 더블/트리플 클릭(9af55df) · 검색창 클립보드 · 우클릭 팝업(d0767d6) · 상자 Ctrl+Z/Y(9ab63a0) — 하위 폴더 검색 토글은 대기 유지 → [10-26 §16](journal/2026-10-26.md)

- **검색창 글 클립보드**(d0767d6 · Ctrl+C/X/V/A·Delete = 상자 글자 · 우클릭 편집 메뉴가 아래 목록으로 새던 것 처방) + **상자 Ctrl+Z/Y**(9ab63a0 · 협업 관찰 반영) → [10-26 §15](journal/2026-10-26.md)

- **이름 바꾸기 중 필드 더블클릭 = 단어 · 트리플 = 전체**(9af55df · 종전엔 파일 실행 · nexa-ui 238 3a7b200) → [10-26 §14](journal/2026-10-26.md)

- **CI ubuntu fonts = .deb 캐시**(7809832 · 미러 타임아웃 재발 2회 처방 · 협업 사전 검토 partial/·lock 권한 반영) · 첫 run 40254557879 캐시 미스 → "Cache saved" ✓ · 둘째 run 40255144145(e69da38) **"fonts installed from cache (3 debs)"** · fonts 단계 15초 · 3-OS ✓ → [10-26 §13](journal/2026-10-26.md)

- **빠른 필터 "하위 폴더 검색" 토글**(57a7efd · `list.filter_subdirs` 기본 off · 워커 `ndir-deep` 세대 취소 · 재열람 토글 재적용 결함 처방 · nexa-ui 237 b7be384 `SearchToggle::Scope`) · 협업 사전 검토 결함 없음 → [10-26 §12](journal/2026-10-26.md)

- **창 투명도(포커스 없을 때) 기본값 40 → 20**(27f8044 · 성능 향상 모드 = 0 유지) · nexa-ui 차수 236 중복(사용자 답 대기) → [10-26 §11](journal/2026-10-26.md)

- **아침 마감 정리**(사용자 지시 · 밤 커밋 15 + nexa-ui 2 표 · 전수 737/0 · CI ✓ · perf 회귀 0 · main = origin · 병합할 브랜치 없음 · MILESTONES/TODO/CLAUDE.md 최신화) → [10-26 §10](journal/2026-10-26.md)

- **밤 작업 ⓔ~ⓗ + 처방 2건**(f88f81a 전역 2개 → Panel 필드 · dd20de4 CI fonts 시도별 timeout · 3055e67 Unix 좀비 회수 · 5144d97 `compare.by_content`/`compare.mirror_delete` · edd1d44 미러 처방 · 5c9f688 DEFLATE 동적 허프먼 · d23d59d `compare.sync`/`trash.wait` 기동 명령 · bf28437 일괄 이름 바꾸기 바뀐 부분 강조 · nexa-ui 236) · 협업 검토 = 미러 결함 2건(중첩 삭제 목록 재현 · Windows 휴지통 워커 경쟁) → 처방 · **Windows 미러 실기 ✓**(휴지통 정확히 2개 · 잔상 없음) · DEFLATE 2차 독립 검증 ✓(zlib -6 대비 +2~3 %) · perf 기준선 회귀 0(기동 −52 %) · 코드 건강 결함 신호 없음 → [10-26 §9](journal/2026-10-26.md)

- **밤 작업 ⓓ Linux 실행 파일 직접 실행 `open.exec_direct`(기본 off · ELF만 · 스크립트는 xdg-open) · xdg-open 실패 토스트 · 와일드카드 안내**(880bb9c · DR-32 ①②) · 협업 검토 = Unix 좀비 2곳 → [10-26 §8](journal/2026-10-26.md)

- **밤 작업 ⓒ 내장 zip DEFLATE**(2af1dba · LZ77 + 고정 허프먼 · 외부 crate 0) · 협업 독립 해제기 3종 대조 ✓(Python zipfile · 7-Zip · Expand-Archive) → [10-26 §7](journal/2026-10-26.md)

- **macOS 빨강 처방**(a6ff7e5 · 필터 기본값 전역 단언) · **밤 작업 ⓑ 체크섬 검증 파일 + 중복 찾기 옵션**(fddcd4c) → [10-26 §6](journal/2026-10-26.md)

- **밤 작업 ⓐ 복사 벤치 T6 편입**(e610181 · 자동 4스레드 유지) · 성능 향상 모드 3차 + 터미널 커서/여백(0530a99) → [10-26 §5](journal/2026-10-26.md)

- **사용자 결정 4건 DR-32**(와일드카드 = 규칙 안내만 · Linux 실행 = 설정 + 실패 토스트 · 초성 검색 = nexa-sql과 같음 · WiX = 태그 때) · 밤 작업 계획 → [10-26 §4](journal/2026-10-26.md)

- **(협업) 빠른 필터 와일드카드 검증**(target\debug 실측 9건 ✓ · 정규식 켬 = 와일드카드 꺼짐) · 사용자 질문 "리눅스 더블클릭 실행" 답 → [10-26 §3](journal/2026-10-26.md)

- **마감 정리**(사용자 지시 · nexa-ui 235 + 26b5f3f · CI ✓ · 전수 725/0 · T4 38/0 · STATUS/MILESTONES/TODO/CLAUDE.md 최신화 · 사용자 선택지 = 초성 전용 규칙) → [10-26 §2](journal/2026-10-26.md)

- **빠른 필터 검색창 = nexa-ui 235 SearchBox 한 컨트롤 · 판정 = nexa-sql과 동일**(26b5f3f · 공백 낱말 전부 포함 · 한글 자모 연속 · 빠짐 = 부분열 퍼지 · 초성만 입력) · CONSUMER-CHANGES 235 d26dcbf → [10-26 §1](journal/2026-10-26.md)

## 2026-10-25

- **회차 마감 정리**(사용자 지시 · 전수 485ace3 gate full 725/0 · T4 38/0 · DR-31 착수 항목 전부 구현 표 · STATUS/MILESTONES/TODO/CLAUDE.md 현 단계 최신화 · main = origin · 병합할 브랜치 없음) → [10-25 §38](journal/2026-10-25.md)

- **드롭 메뉴 셸 항목 비동기**(485ace3 · 7-Zip 등 실행 중에도 창 그려짐) — **DR-31 착수 항목 전부 완료** · 보류 4건 + 고속 복사 측정은 그대로 · 태그 전 WiX 필요 · STATUS 갱신 → [10-25 §37](journal/2026-10-25.md)

- **Linux 내장 zip 압축**(94ff8fa · 외부 아카이버 없으면 zipwrite 작업 스레드 + 진행 창 · CI ✓) · 협업 검토 3건 → eaddde5(UTF-8 비트 11 단언 · store 명시 · 4 GiB 쓰기 전 판정) → [10-25 §36](journal/2026-10-25.md)

- **자가 점검 그룹 이름 번역 + 같은 뜻 라벨 보증 시험**(17cb55a · ko "Rename" 갈림 적발 → 통일) · **터미널 픽셀 스크롤**(9eb2984 · 트랙패드 px 누적 · 노치/키 스냅 · T-61 종결) → [10-25 §35](journal/2026-10-25.md)

- **일괄 이름 바꾸기 T-162 묶음**(8bb75d7 · 지우기/공백 정리 카드 · 연번 번호 기준 · 카드 켬/끔 + 복제 · 날짜 다중 줄 도움말 · DLG-084 기존 충족) · CI 0537afd/8bb75d7 ✓ → [10-25 §34](journal/2026-10-25.md)

- **nexa-copy 전 채널 동봉**(47569d8 · MSI/winget alias/choco shim/macOS 링크/deb·rpm · release.yml 스모크) · 협업 패키징 검토 ✓ · 태그 전 WiX 설치 필요(이 PC 없음) · **`cloud.*` 숨김**(969b33e) → T-125 ✅ → [10-25 §33](journal/2026-10-25.md)

- **T-125 ⓒ 영역별 글꼴 4키**(0f98e38 · 목록/상태줄/메뉴/대화상자 · 즉시 반영 · nexa-ui 232 소비) — T-125 ⓐⓑⓒ 완료 · CI 3734797 ✓ → [10-25 §32](journal/2026-10-25.md)

- **스크롤바 결함 처방**(nexa-ui 233 e86cc3b · 오버레이 바 유지/페이드 = 시간 기준 1 s + 0.3 s · CONSUMER-CHANGES 0e470a1 동작 변경) · **필터 바 → 검색창**(2269a12 토글 Aa/ab/.* · 퍼지 · 혜성 · 3734797 한글 자모열 퍼지 + "퍼지" 용어) · 협업 원본 대조 3건 반영 → [10-25 §31](journal/2026-10-25.md)

- **T-125 ⓐⓑ 설정 키 연결**(e76a608 글자 래스터 5키 · dd74050 `typeahead.scope`) · macOS CI 결정적 실패(OS별 기본값 하드코딩) → 4d15dca · nexa-ui 232 `FontSlot::{Menu, Dialog}`(CONSUMER-CHANGES 7d10141) · 사용자 지시 = 스크롤바 결함 우선 → [10-25 §30](journal/2026-10-25.md)

- **T-145 D/N 표기**(5ae8316) · **T-128 정렬 삼각형 + 클릭 추가 옵트인**(nexa-ui 231 a3dbc9e · CONSUMER-CHANGES a5e27de · 8b8bbdc 빨강 push → 9a30e1f 시험 수정) · docs/15 §3-1 "gate 판정 줄로만 커밋" → [10-25 §29](journal/2026-10-25.md)

- **사용자 결정 20건 = DR-31**(670ba8a · nexa-copy 전 채널 동봉 · T-125 모두 연결 · 정렬/표기 · 일괄 이름 변경 카드 묶음 · 픽셀 스크롤 · Linux zip · 보류 4건) · 다음 개발 순서 확정 · CI 재개 회차 전부 ✓ → [10-25 §28](journal/2026-10-25.md)

- **재개 회차 마감** — dir3 코드 20커밋 + nexa-ui 230 · 터미널 휠 고속 스크롤(3e11518 · T-61) · 협업 검토로 막은 결함 4건 · 결정 없는 개발 소진 → 사용자 결정 대기 → [10-25 §27](journal/2026-10-25.md)

- **설정 카드 허용값 문구**(86d573d · `pref.err.allowed`) · **라이선스 상태/등급 문구**(6ac558f · `license.state.*`/`license.tier.*`) · T-134 사용자 결정 2건(자가 점검 항목 이름 · 중복 키) → [10-25 §26](journal/2026-10-25.md)

- **툴바 툴팁 T3**(089ab72 · T-150 14/19 + 사유 5 종결) · **터미널 cd `/d` 판정 = 프로그램 이름 cmd**(6aed495 · T-134 남김) · CI d9214e2 ✓(T4 memory-window PASS) → [10-25 §25](journal/2026-10-25.md)

- **메모리 창 기동 명령 · 덤프**(d9214e2 · `view.memory` · `memwin` 덤프 · T4 memory-window · T-93 남김 ✅) · CI 62301c3/a809110 ✓ → [10-25 §24](journal/2026-10-25.md)

- **일괄 이름 바꾸기 창 묶음**(4d16d9b Move/ChangeExt 카드 · fa7beae 적용 열 전체 토글 · db12cda 크기 조절 · 62301c3 충돌 행 경고색 · a809110 Tab 순회) · nexa-ui 230 `RowSource::row_mark`(CONSUMER-CHANGES dbd7c6e) → [10-25 §23](journal/2026-10-25.md)

- **NFC ccc 정렬 + UAX #15 차단 규칙**(0e94d1f · §20 협업 지적 처방 · Python NFC 대조 7경우) · CI 91985b0/3b80b9d ✓ → [10-25 §22](journal/2026-10-25.md)

- **일괄 이름 바꾸기 연번 폴더마다 다시 시작**(3b80b9d · T-162 남김 · 프리셋 `pf=`) · NFC 표 생성 규칙 확정(428 + 196 = 624 · nfc.rs 주석) → [10-25 §21](journal/2026-10-25.md)

- **NFC 라틴 합성표 확장**(b54b343 · 624쌍 · 2단계 · T-187 NFC 범위 ✅) · 협업 독립 검산(488/636 · 생성 규칙 문서화 요청) → [10-25 §20](journal/2026-10-25.md)

- **T-95 `.git` 감시**(1505f27 → 협업 검토로 worktree `.git` 파일 누락 발견 → a0d35ce `dirinfo::git_dir`) · **T-101 터미널 WT 색 구성표·명령줄 따르기**(9a47b9f) → [10-25 §19](journal/2026-10-25.md)

- **재개 1차**: 이름 검증 `validate_name`(b031b0b · 예약 이름 + 위 첨자 · 255자) · zip CRC-32 검증(bb37a5a · 중앙 디렉터리 값 · 로그 창 안내) · 이름 바꾼 폴더 펼침 유지 + 상태줄 안내 결함(c9f3af4) · 협업 사전 검토 4건 반영 · gate full 700/0 → [10-25 §18](journal/2026-10-25.md)

- **10-24~25 Windows PC 회차 마감** — dir3 84커밋(코드 48) + nexa-ui 224/226/227/228/229 · 로그 창 툴팁 = nexa-ctl `Tooltip`(6a04288 · UIK-208) · gate full 697/0 · T4 37/0 · 남은 것 = 사용자 결정 5건 + 큰 설계 → [10-25 §17](journal/2026-10-25.md)

- **T-166 폴더 크기 계산 명령**(7ff3ee4 · 우클릭 · 토스트 합계) · 협업 빌드를 형제 세트째 분리(`_collab/` · nexa-ui 미커밋 섞임 방지) · CLI 묶음 CI 전부 ✓ → [10-25 §16](journal/2026-10-25.md)

- **미러 경로 구분자 정리**(89d7826) · **즐겨찾기 팝업 최근 폴더 구획 + `--include` 무일치 경고**(f6af818) · CI 320585b/8cbeee8 등 ✓ → [10-25 §15](journal/2026-10-25.md)

- **nexa-copy `--ask`**(9c946cc · 충돌마다 y/n/a/s/c · c = 130 · EOF = 건너뜀) · 협업 stdin 점검 5경우 ✓ · CLI 남은 것 = 패키지 동봉(사용자 결정) → [10-25 §14](journal/2026-10-25.md)

- **nexa-copy `--include/--exclude`**(320585b) · **`--mirror`**(8cbeee8 · 루트/홈/겹침 거부 · 삭제는 `--yes` 필요 · `;` 분리) — 협업 점검 발견(`;` 미지원) · 안전장치 제안 반영 · 수동 점검 ✓ → [10-25 §13](journal/2026-10-25.md)

- **CI fonts 단계 보호**(45fdea8 · timeout 8분 + 재시도) · **`--verify` 표시 보완**(5bacd28) · 88ceb01 ubuntu fonts 23분 근거 · 새 ci.yml 첫 run fonts 13초 → [10-25 §12](journal/2026-10-25.md)

- **nexa-copy `--verify` 1차**(f49622a · 크기 + SHA-256 재귀 · 불일치 종료 1 · 이동 검증 = 후보) · 협업 점검 표시 제안 3건 · ubuntu fonts apt 지연 2회째 → ci.yml 처방안 전달 → [10-25 §11](journal/2026-10-25.md)

- **T-96 진행 창 현재 파일 줄**(475cffa · 셋째 줄 · 창 높이 150) → [10-25 §10](journal/2026-10-25.md)

- **NEW-057 빠른 필터**(d6140ed · Ctrl+F · 펼친 폴더 규칙 (b) · 탭별 · 이동/복원 = 풀림 · 상태바 n/m) — T-163 Top 10 전부 ✅ → [10-25 §9](journal/2026-10-25.md)

- **NEW-056 최근 폴더**(88ceb01 · 이동 ▸ 최근 폴더 팝업 · 최대 20 · 메모리 + 종료 시 저장) · CI fa8f2b2/cdafc53/bfad3a4/9ba015a ✓ → [10-25 §8](journal/2026-10-25.md)

- **흔들림 처방**(fa8f2b2 · 전역 단언 3곳) · **T-200 ✅ 메뉴 구획 id화**(bfad3a4) · **여러 압축 파일 차례로 풀기**(9ba015a · T-187 ⑥ ✅) → [10-25 §7](journal/2026-10-25.md)

- **NEW-055 경로 복사 변형**(440e521 · 우클릭 ▸ 다른 형식으로 복사 4종) · CI 흔들림 2건 = 시험의 전역 상태 단언 경합(7d89e05 ndir-log · ecbf93c last_command · 처방 중) · docs/15 §2-8 시험 작성 함정 신설 → [10-25 §6](journal/2026-10-25.md)

- **NEW-054 패턴으로 선택/해제**(ecbf93c · `;` 글롭 · 대소문자 무시) · T-200 등재(`MENU_SECTIONS` id화) · 같은 작업 트리 공유 파일 규약 합의 → [10-25 §5](journal/2026-10-25.md)

- **T-96 완료 토스트 → 실행 취소**(019823e · 패널 토스트 클릭 = `edit.undo`) · CI 1b7ed98 ubuntu = fonts apt 정지(인프라 · 반복 시 timeout 합의) → [10-25 §4](journal/2026-10-25.md)

- **T-96 상태바 전송 진행 칸**(412dc0a · `xfer` 블록 · 전송 중에만 "T nn%" · 클릭 = 진행 창 · 보충 규칙 토큰 판정) → [10-25 §3](journal/2026-10-25.md)

- **T-166 3차 폴더 크기를 크기 열에**(1b7ed98 · `list.folder_size_col` 기본 off · 보이는 폴더 행만 뒤쪽 큐) · CI 6e25368 ✓ → [10-25 §2](journal/2026-10-25.md)

- **엔진 오류 문구 어휘화 `OpsError`**(6e25368 · 한글 리터럴 10곳 → 영어 어휘 · 앱 `ops_err_text` → `ops.err.*` i18n · nexa-copy 영어 출력) · CI a7d0772 ✓ → [10-25 §1](journal/2026-10-25.md)

## 2026-10-24

- **nexa-copy dry-run 1차**(a7d0772 · `plan_transfer` = 실행과 같은 자리 판정 · `-n` 탭 줄 보고) · 협업 점검 = 엔진 한글 리터럴 오류 문구가 영어 CLI에 노출(처방 대기) → [10-24 §24](journal/2026-10-24.md)

- **T-198 ✅ 로그 상세 마스크 전역 경합 처방**(0096e50 · ndir-log `test-local-mask` · dev-dependencies만 · 릴리스 불변) · gate full 674/0 · T4 37/0 → [10-24 §23](journal/2026-10-24.md)

- **nexa-copy 사용자 실기 ✓**(수동 실행 + Ctrl+C) · cad1208 프로세스 시험 3건 · CI d4205ae ✓ → [10-24 §22](journal/2026-10-24.md)

- **T-199 창 투명도 2값**(d4205ae · 포커스 0 · 비포커스 40 · 보조 창 = 포커스 값) · 검증 매트릭스 실기 ✓ 4행(cd98ac0) → [10-24 §21](journal/2026-10-24.md)

- **사용자 실기 ✓ 일괄**(T-193 · T-194 · T-195 · T-196 · T-197 · T-44 · T-100 · T-108 · 툴팁 잔상 · 떼어 내기/자리 틀 nexa-ui 226/228) · 남은 실기 = nexa-copy · Linux 4건 · 설치본 교체 · 다음 = 창 투명도 2가지 → [10-24 §20](journal/2026-10-24.md)

- **자리 틀 아래 선 원인 정정**(nexa-ui 228 0bcacc6 · ToolDock 바닥 선을 그리기 맨 앞으로) · **프레임 캡처 `capture:<파일>`**(45c4fb5 · 픽셀 검수) · 교훈 = 화면 결함은 픽셀로 검증 → [10-24 §19](journal/2026-10-24.md)

- **툴바 떼어 내기 = 놓을 때만 플로팅**(nexa-ui 226 · a192d07 · nexa-sql 상속 확인 43ee12e) · **자리 틀 아래 선**(nexa-ui 227 `placeholder_rect` · cc7115b) — 사용자 보고 2건 · 교훈 = 형제 동작 변경도 앱 재빌드 트리거 → [10-24 §18](journal/2026-10-24.md)

- **툴팁 잔상 처방**(472721d · 오버레이가 사라진 첫 프레임도 전체 다시 그리기 · 사용자 보고) · CI 7293954/82503d0 ✓ → [10-24 §17](journal/2026-10-24.md)

- **T-108 ✅ 툴바 그룹 플로팅 창**(82503d0 · 띄우기/떼기/붙이기 · `id@x:y` 복원 · 초기화 때 정리 · 실기 대기) · **nexa-copy Ctrl+C 취소**(7293954 · 종료 130) → [10-24 §16](journal/2026-10-24.md)

- **T-106 2/2 경로 제안 팝업 덤프 어휘**(fd5d2df · nexa-ui 224 `PathBar::suggestions` · T4 path-suggest ✓ · nexa-sql check ✓) · **T-100 값 추출 1차**(f34cf61 · 상수 10개 → 설정 키 · ndir-term `set_max_scrollback`) · Linux 병합 = 통합 완료 확인 → [10-24 §15](journal/2026-10-24.md)

- **Linux PC 동기(§14)** — 원격 20커밋 ff(45d6cf0 · Windows 회차 합류) · 합친 트리 gate full **658/0** · selfcheck 23/0 · T4 36/0 · CI 45d6cf0 ✓ · 병합할 브랜치 없음 → [10-24 §14](journal/2026-10-24.md)

- **회차 마감(Windows PC · §13)** — T-44 잔여 [편집 JSON…](5064a73) · macOS 취소 시험 처방(d22302b · 블록 복제는 중단할 틈이 없다) · **`nexa-copy` CLI 1차**(74f1007 · 별도 실행파일 · docs/24 §7) · gate full GREEN · 실기 대기 묶음 → [10-24 §13](journal/2026-10-24.md)

- **T-164 고속 복사 2차**(53cb878 · Linux `FICLONE`→`copy_file_range` · macOS `copyfile(ALL|CLONE)` 진행 콜백 · Linux 장치 판정 · docs/24 §6) · 협업 사전 리뷰 4건 반영(의사 파일 0바이트 · 폴백 = 보낸 바이트 0일 때만 · EPERM/EBADF · major 0 = 모름) · gate full GREEN → [10-24 §12](journal/2026-10-24.md)

- **T-197 열 폭 저장 경합**(f6fe763 · 동기 켜짐 = 활성 패널 기준 1벌 · 복원 뒤 재동기) · CI ✓ → [10-24 §11](journal/2026-10-24.md)

- **T-196 즐겨찾기 내보내기/가져오기**(af63f73 · NEW-053 · 한 줄 한 폴더 · 없던 것만 덧붙임) · CI 빨강 2건 처방 = macOS 비동기 시험 흔들림(f607d16 · 문턱 0 = 바로 pending) · T-196 시험 unix 기대값(db92084 → 3-OS ✓) · 교훈 docs/15 §2-3 7번 · 열 폭 저장 경합 사용자 승인 → T-197 → [10-24 §10](journal/2026-10-24.md)

- **T-195 설정 내보내기/가져오기**(9de4720 · NEW-052 · nexa-sql 131차 Portable 범위 · 파일 메뉴 · 설정 창 버튼 · `settings.export:`/`import:`) → [10-24 §9](journal/2026-10-24.md)

- **T-194 설정 창 "변경" 보기**(394dad1 · NEW-051 · nexa-sql 10-11 이식 · 기본값과 다른 설정만 · 켜는 순간 집합 고정 · 검색 결합 · `prefs.filter:`) · CI ✓ · 협업 앱 = 형제 worktree 빌드(메인 트리 미커밋 변경 회피) → [10-24 §8](journal/2026-10-24.md)

- **Windows PC 회차 시작** — 10-22 기록 리베이스 합류(3733f8e) · 형제 ff(nexa-ui 1a97634 · 222 dir3 영향 없음 확인) · gate full 652/0 · **T-193 열 폭 동기 폴더 유형별 예외**(b242e28 · NEW-050 · 내 PC ↔ 실제 폴더 각자 폭 · `panel{i}.drivew` · 드라이브 폭이 `colw`에 실리던 결함 수정) · 실기 대기 4건 → [10-24 §7](journal/2026-10-24.md)

- **10-24 Linux PC 회차 마감** — dir3 14커밋(T-192 · T-189 ✅ · T-139 · T-144 · T-102 · T-106 1/2 · T-108 1/2 · nexa-ui 221 소비) + nexa-ui 223 · 전수 643/0 · T-131 TODO 정정(selfcheck ctxmenu = 10-18 구현 → 잔여 없음) · 다음 후보 = T-100 · T-106 2/2 · T-108 2/2 → [10-24 §6](journal/2026-10-24.md)

- **T-108 1/2 툴바 배치 초기화**(e4ea8fb · `view.toolbar_reset` · 모양 설정 유지 · 남은 = 플로팅 창) · gate quick(T-139 판정 실증 · CI = 전수) → [10-24 §5](journal/2026-10-24.md)

- **T-102 창 투명도**(a8b3078 · `window.transparency` 0~90 · 3-OS 포트 · 보조 창 17 · 성능 향상 = 0 강제 · 실기 대기) · **T-106 1/2** 하네스 `ui.key` = 실제 키 경로(3926ad6) · **T-142** nexa-ui 시험 한도(a939ba9 · CONSUMER-CHANGES 223 + 221 dir3 칸 정정 1a97634) · gate full 643/0 → [10-24 §4](journal/2026-10-24.md)

- **T-139 게이트 형제 저장소 판정**(abe82c9 · 코드 변경만 full 사유) · **T-144 상태줄 깜빡임 · 부하 칸 = 상태줄 사각형만 다시 그리기**(8dc89b3) · gate full 641/0 · push dbcbfaf..8dc89b3 → [10-24 §3](journal/2026-10-24.md)

- **T-189 ✅**(②④⑥⑦ = 696100c 도크 선택 복제 제거 · 213627a 시각 열 분 단위 캐시 · abc0d3c 메뉴 열린 동안 부분 그리기(실기 필요 · 잔상) · 803e458 폴더 크기 캐시 상한 1024 · 앱 임시 캐시 7일 정리 · 보류 1 = 체크섬 창 metadata) · CI dbcbfaf ✓ → [10-24 §2](journal/2026-10-24.md)

- **Linux PC 재개** — nexa-ui 221 `PickerLabels` 필드 추가로 dir3 컴파일 실패 → f5b49ca(i18n 8키 · 파일 창 편집 동작) · **T-192** `ui.menus_close_on_blur`(c49b55d) · **T-189 ①③⑤**(e84a6b4 도크 미루기 상한 `dock.max_defer_ms` · fd1a95d 정보 도크 메타데이터 워커 `dock.info_wait_ms` · dbcbfaf 상태줄 부하 조회 워커) · gate full 634/0 · T4 36/0 → [10-24 §1](journal/2026-10-24.md)
## 2026-10-22

- **새 PC(laptop-v3noghf6) 세션 시작** — known_hosts 복구 · Rust 툴체인 사용자 설치 · v0.26.0 전 채널 게시 확인(winget #456730/#456731 MERGED · choco 2건 Approved) · nexa-ui 220차(8f81401 멀티라인 줄 높이) dir3 영향 없음 · gate full 639/0 · selfcheck 23/0 · T4 36/0 → [10-22 §1~§4](journal/2026-10-22.md)

## 2026-10-20

- **릴리스 v0.26.0**(태그 b31d3cd · run 39409869078 전 잡 ✓ · 자산 9 · brew f1dc8a6 · winget PR #456730 · #456731 · choco 0.26.0 2건 검수 대기 · 선검증 39409180559) · gate full 639/0 · T4 36/0 → [10-20 §2](journal/2026-10-20.md)

- **T-191 메뉴 영역 간 배타 + 닫는 클릭 동작 설정**(4d21f6c · NEW-049 · `ui.ctxmenu_exclusive`/`ui.ctxmenu_passthrough` 기본 on · 키 입력은 제외 · 통과 우클릭 메뉴 앵커 결함 수정) · gate full 639/0 · T4 36/0 · CI run 39404112488 ✓ · 🖐 실기 대기 → [10-20 §1](journal/2026-10-20.md)

## 2026-10-18

- **T-190 ① 부분 다시 그리기**(683b9ec · `gfx.partial_redraw` · 부분 paint ≈ 0.9 ms vs 전체 1.8~2.7 ms) → T-190 4건 모두 구현 → [10-18 §19](journal/2026-10-18.md)

- **T-190 ② 2단계**(59f3342 · 재열람 · F5 · 감시도 워커) · **② 1단계**(1826683) — 폴더 진입 열거 워커 · `list.async_read` · `list.async_wait_ms` 150 → [10-18 §19](journal/2026-10-18.md)

- **T-190 ③④**(3d8da00) — 자기 변경 무시 `watch.self_window_ms` · 유휴 정리 기본 300 s + `mem.idle_trim_scope` · docs/23 → [10-18 §19](journal/2026-10-18.md)

- **체감 개선 9차**(36d7057 · 아이콘 캐시 LRU · 폴링 감시 워커 · 복원 열거 1회) · **T-190 결정 = 4건 모두 진행 + 설정으로 제어**(사용자 10-19) → [10-18 §19](journal/2026-10-18.md)

- **체감 속도 · 구조 점검**(사용자 10-18) — perf 1~8차(a1a2c07 · ee11c6d · 8e3d887 · 03a2261 · 72f1cc3 · bab6725 · efd82df · 4f1f792 · d8d41f2 T4 결정성) · 흔들림 2건(2fef6b9 · db57075) · v0.25.0 perf-baseline 회귀 0 · 구조 점검 원장(열림 → T-189 · 큰 설계 결정 T-190) · docs/25 §8-3 · §9 체감 시나리오 → [10-18 §19](journal/2026-10-18.md)

- **릴리스 v0.25.0**(태그 ee11c6d · run 39134997042 전 잡 ✓ · 자산 9 · brew 4b937ab · winget PR #455404 · #455405 · choco 0.25.0 Submitted · `CHOCO_PUSH` true = 사용자 직접 승인) · 10-18 Windows 실기 전부 ✓ → [10-18 §18](journal/2026-10-18.md)

- **실기 ✓ 14건 추가**(일괄 이름 변경 창 전반 · 토스트 범위 · 폴더 비교 · "이후" 열) · 남은 Windows 실기 = 같은 이름 저장 확인(방식 변경 예정) · 주 창 플래시 · 모두 제거 확인 · 드래그 그림 · 스위치 폭 → [10-18 §17](journal/2026-10-18.md)

- **카드 초기화**(1696bed) · **일괄 창 여러 개 · 카드 0장 결함**(1f93ab3) · **rename 재시도 = NFC 시험 흔들림 원인**(2fef6b9 · 앱 워커 경쟁) · 실기 ✓ 다수(드래그 · 막대 · 플래시 · 다중 창) · gate full 627/0 → [10-18 §17](journal/2026-10-18.md)

- **맨 앞 자리 드래그 인디케이터 · 플래시 글꼴 기본 21**(6dd1f05) · gate full 625/0 → [10-18 §17](journal/2026-10-18.md)

- **플래시 메시지 공용 호스트**(26ae906 · nexa-sql `flashmsg` · 주 창 경로 바 옆 · 일괄 창 프리셋 플래시 · 성능 모드 즉시) · gate full 625/0 → [10-18 §17](journal/2026-10-18.md)

- **일괄 이름 변경 마무리 4건**(d2e5270 드래그 판정 · a6b2c56 불러옴 토스트 · 카드 열 막대 · 568ec9b 가려진 카드 클릭 차단 · 토스트 버튼 회피 · 5605470 여백) · 실기 ✓ `$2_$1` · gate full 623/0 → [10-18 §17](journal/2026-10-18.md)

- **일괄 이름 변경 카드 드래그 · 입력칸 편집 · 플레이스홀더**(fbcd7fc) · **정규식 `$N` 그룹 참조 결함 · 프리셋 카드 전부 저장**(75d2595 · ndir-ops) · gate full 623/0 → [10-18 §17](journal/2026-10-18.md)

- **일괄 이름 변경 프리셋 메뉴 · 편집 창 · 2중 확인**(c02a90c · Path Finder 꼴 · 덮어쓰기 3초 잠금) · 메뉴 라벨 끝 줄임표 제거 13키 · gate full 622/0 → [10-18 §17](journal/2026-10-18.md)

- **10-18 회차 요약** — 우클릭 DnD 탐색기 꼴 · Space · 빈 폴더 쉐브론 · 메모리 창 · macOS NFD · Quick Look · 토스트 범위 · 폴더 비교 4건 · 일괄 이름 변경 "이후" 열 · 게이트 cfg 격상 · 실기 ✓ 5건 → [10-18 §17](journal/2026-10-18.md)

- **우클릭 드롭 메뉴 앱 조립**(3e62836 · 사용자 "복사/이동 선택부터는 좌클릭과 동일 로직") — 셸 위임 제거 · 복사/이동 = 앱 전송 엔진 · 바로 가기 `.lnk` · 7-Zip 등 DragDropHandlers 직접 · 실기 ✓ 4건(Space · 빈 폴더 · 메모리 창 · 메뉴 아이콘 칸) · gate full 617/0 → [10-18 §16](journal/2026-10-18.md)

- **우클릭 셸 드롭 피드백**(f7e4be2 · 실기 "진행 상태가 안 보임") — 실행한 동사·개수·대상을 상태줄 + 토스트 · 셸 진행 창 소유자 = 메인 창 · 최적화 이동 보정 · gate full 617/0 → [10-18 §15](journal/2026-10-18.md)

- **NFC 표시·NFD 식별·NFC 변환 + Quick Look**(4b4abeb · T-185 · NEW-047 · NEW-048) · **macOS 미리보기 ↔ Quick Look 썸네일 · Preview 열기**(ac2780f · T-186) · gate full 616/0 · CI macOS ✗ → 6829a24 APFS 정규화 둔감 대응(ndir-ops nfc · 임시 이름 2단계) ✓ → [10-18 §12~§14](journal/2026-10-18.md)

- **우클릭 드래그 2차**: a27276e 수신부 우클릭 기억(OLE Drop 시점 키) · 27f01e6 Windows 셸 드롭 위임(7-Zip 등 · 놓은 폴더 기준) · be9f5b8 Linux/macOS 자체 드롭 메뉴(링크 · 풀기 · 스크립트 · XDND Ask) · gate full 610/0 → [10-18 §10 · §11](journal/2026-10-18.md)

- **사용자 요청 4건**(ea9d330 Space 입력 · be56227 빈 폴더 글리프 X-43 · df64859 메모리 창 [상세]/[최상위] · b3b4b34 우클릭 드래그) + d968728 T4 기대값 · 26e98f1 게이트 OS 조건부 cfg 격상 · gate full 608/0 · T4 36/0 → [10-18 §5~§9](journal/2026-10-18.md)

- **스위치 폭 맞춤**(4e3b3b4 · nexa-ui 211) · **Windows 드래그 그림**(a999a88 · T-147) · **macOS 파일 열기 전달**(930a505 · nexa-ui 212 · T-114) · ⚠ 미게이트 커밋 동반 push(b168555) → gate full 602/0 · CI ✓로 사후 확인 · push 전 범위 확인 규칙 → [10-18 §3 · §4](journal/2026-10-18.md)

- **자가 점검 ctxmenu 그룹 = 공급자 기준**(700fa99 · T-131) — Linux xdg 메뉴도 실제 점검(CI ubuntu PASS 3) · macOS SKIP · gate quick 363/0 → [10-18 §2](journal/2026-10-18.md)

- **저장소 최신화 · nexa-ui 192~213차 따라잡기** — 210차 `CtxItem.danger` 필드로 깨진 빌드 복구(fc9125d) · nexa-sql 1af10da 이식 macOS 클립보드 `LC_ALL=en_US.UTF-8`(2f7950d · 실기 = Mac) · gate full 598/0 · T4 36/0 → [10-18 §1](journal/2026-10-18.md)

## 2026-10-10

- **212차 마감 갱신** — CI 23f21fa · 1659dab ✓ = v0.24.0 회차 push 전부 녹색 · 코드 변경 없음 → [10-10 §16](journal/2026-10-10.md)

- **릴리스 v0.24.0**(태그 5b15e7e · run 38034962191 전 잡 ✓ · 자산 9 · brew 탭 264df84 · linux-repo ✓ · winget PR #450020 · #450021 · choco 보류 · 첫 영어 릴리스 노트) — 태그 전 선검증 `release.yml -f tag=` 초안(1차 입력 없음 ✗ → 2차 ✓) 교훈 · 420e440 xdnd 견고화 → [10-10 §15](journal/2026-10-10.md)

- **210차 Linux PC 회차 마감 갱신** — STATUS 시작점(199~210차 = T-130 · T-128 · T-131 P2 · T-147 Linux DnD 2~6차 실기 ✓ · 규칙 2 · DR-28~30 · 전수 f349dfa 594/0 · T4 36/0 · CI 전부 ✓) · 다음 = T-114 macOS 등 사용자 지시 대기 · 태그 전 macOS dmg 빌드 → [10-10 §14](journal/2026-10-10.md)

- **사용자 규칙 — 게시물 · 프로그램 내부 정보 = 영어**(DR-30 · f349dfa) — 릴리스 노트 · 동봉 README(한글본 README.ko.md) · dmg `INSTALL.txt` · uninstall 메시지 · brew caveats 영어화 · 개발 문서는 한글 유지 · 다음 릴리스부터 영어 노트 → [10-10 §13](journal/2026-10-10.md)

- **사용자 결정 — 파일 드래그 기본 동작 = 받는 쪽 규칙**(DR-29 · 수식키만 지정 · 노틸러스 외부 드롭 = 복사 · Windows = 탐색기) · 창 안 드래그 멈춘 채 Ctrl/Shift 실기 ✓ → [10-10 §12](journal/2026-10-10.md)

- **Linux DnD 실기 ✓**(노틸러스 ↔ 앱 복사/이동 · 받는 쪽 규칙 · Ctrl/Shift) · **창 안 드래그 멈춘 채 Ctrl/Shift 즉시 갱신**(76835cd · 틱 판정 결과를 버리던 결함) · 앱 PID 134426 → [10-10 §11](journal/2026-10-10.md)

- **T-147 Linux 6차**(ffc7258) — 사용자 "그냥 옮기면 시스템 기본 규칙대로(이동)" → 수식키 없음 = 동작 미지정(받는 쪽이 고름 · mutter 다리가 지정 동작을 사용자 지정으로 덮던 원인) · 상자 = 대상이 돌려준 동작 · 수신 T4 창 기준 주입 좌표(흔들림 제거) · 앱 PID 122733 → [10-10 §10](journal/2026-10-10.md)

- **T-147 Linux 5차**(0b503ff · 808c250) — Shift/Ctrl 제안 재통지(`XdndActionList` 갱신 + Leave→Enter) · 드래그 상자에 "복사 · …"/"이동 · …" + 테두리 색(사용자 "Windows처럼 이동/복사가 보이게") · 자동화 흔들림 2건 원인(합성 뗌 복구 · WM 좌표) 처방 · CI 438e3fb 재실행 ✓(흔들림 확정) · 앱 PID 105795 → [10-10 §9](journal/2026-10-10.md)

- **Linux 드래그 앤 드롭 실기 ✓**(사용자 10-10) — 앱 → 노틸러스 발신 · 이름 상자(1개 = 이름 · 2개 = "이름 외 1개") 정상 · Linux DnD 발신·수신·창 안·아이콘 ✓ · CI 438e3fb windows 단위 1건 흔들림 의심 → [10-10 §8](journal/2026-10-10.md)

- **T-147 Linux 4차**(438e3fb) — 사용자 "커서 안 바뀜 · 끄는 과정이 안 보임 · 복사는 됨" → 로그 판독(mutter 다리로 복사 성공 · 피드백 없음 · 뗌 미수신) · 드래그 이름 상자(override-redirect 창) · 버튼 폴링 복구 · T4 `xdnd-send` · `dnd-internal`(36/0) · 시험 594/0 → [10-10 §8](journal/2026-10-10.md)

- **T-147 Linux 3차 = XDND 발신 비모달 세션**(75e5f54) — 사용자 실기 "pointer grab failed: ALREADY_GRABBED"(winit 연결의 암시적 잡기) → 창 안 드래그 사건 위에 XDND 메시지만 얹고 응답은 10 ms 폴링 · 노틸러스 → 앱 폴더 행 ✓(사용자) · 시험 594/0 · 앱 PID 87926 → [10-10 §7](journal/2026-10-10.md)

- **T-147 Linux DnD 결함 2건 수정 + 자동화**(c888bf1) — 외부 드롭 자리 = X11 `QueryPointer` · 발신 판정 = 창 id(XWayland 오판 수정 · "XWayland 별도 기동" 안내 정정) · `xdnd.drop`/`xdnd.wait` · T4 `xdnd-drop`(34/0) · 옵트인 왕복 시험 · 시험 594/0 · 형제 저장소 규칙(4ba537d · 착수 전 ff-pull · 기능 단위 즉시 push) · 앱 PID 80179 → [10-10 §6](journal/2026-10-10.md)

- **사용자 결정 — "정렬 없음" = 이름 오름차순 수용**(DR-28 · PANEL-065 의도된 차이 · readdir 순서 임의) · 회차 CI 전부 ✓(1d47baf · 0f8c66c) → [10-10 §5](journal/2026-10-10.md)

- **T-131 P2 = 노틸러스 스크립트 "스크립트 ▸" · 복사/이동 대상 폴더…**(1d47baf · NEW-046 · 3-OS) — 노틸러스 규약 환경 4종 · 폴더 선택 창 → 전송 · 시험 593/0 · 앱 PID 70644 · **회차 마감(199~202차)** → [10-10 §4](journal/2026-10-10.md)

- **T-147 Linux 2차 = X11 XDND v5 발신**(a121c87 · x11rb · `platform/xdnd.rs`) — 모달 · XdndSelection 주인 창 · uri-list/text 제공 · 자기 창 = `live_drop` 실시간 수신 · X11 세션(XWayland 포함)만 · Wayland 창 = 창 안 드래그 그대로 · 시험 591/0 · 앱 PID 61744 → [10-10 §3](journal/2026-10-10.md)

- **T-128 정렬 후속**(888e126 · nexa-ui 191 227de04 · NEW-045) — 새 탭·복제 탭 정렬 상속 · 세션 `panel{i}.sort` 영속 · 내 PC 전체/여유 열 정렬 불가 · 순번 여백 · 시험 589/0 · 사용자 결정 2건(▲/▼ 도형 · Shift 없는 클릭 리셋) · 앱 PID 56919 → [10-10 §2](journal/2026-10-10.md)

- **T-130 설정 종속 2단계**(24d36c5) — `FORCES`(성능 향상 → 아이콘 · 폴더 크기 off · 단일 패널 → 정보 단일) · `CONSTRAINTS`(폴더 크기 대기열 ≥ 스레드) · `Dep::Gt`(S3) · `Settings::effective` · 설정 창 강제 카드 + 범위 덧줄 · 시험 588/0 · Linux 설치본 아이콘 = 개발 `.desktop`이 가림 → `--remove` → [10-10 §1](journal/2026-10-10.md)

## 2026-10-09

- **198차 Linux PC 회차 마감 갱신** — STATUS 시작점(195~197차 = 우클릭 아이콘 · xdg 순서 편집 · 창 안 드래그 · 코드 b16b2b4 · nexa-ui 990ae1c · 전수 587/0 · T4 33/0) · 다음 = T-130 → T-128 → T-114 → T-147 X11 → [10-09 §7](journal/2026-10-09.md)

- **T-147 Linux/macOS 1차 = 창 안 드래그**(b16b2b4) — winit 0.30.13 Wayland는 OS 드래그 수신·발신 모두 없음(wayland-client = DR-8로 불가) → 포인터만으로 같은 창 안 패널/폴더/탭 · Ctrl 복사/Shift 이동 · Esc · 기존 수신부 재사용 · 시험 587/0 · 앱 PID 133739 → [10-09 §6](journal/2026-10-09.md)

- **Linux xdg 셸 항목 순서/표시 편집**(140743c · T-131 잔여 ②) — `ctxmenu.layout` 블록 `xdg` · `xdgbg` · 순서 편집기 그룹 2 · 시험 586/0 · T4 33/0(ctx-layout) · T-131 남은 = P2 2건 · 앱 PID 128182 → [10-09 §5](journal/2026-10-09.md)

- **Linux 우클릭 항목 아이콘**(90d9406 · T-131 잔여 · nexa-ui 184 `icontheme::named_icon_file`) — 앱 = `.desktop` `Icon=` · 자체 항목 = freedesktop 이름 표 · 캐시 128 · 이 PC 배경 5 · 행 10 · 시험 585/0 · 앱 PID 121202 → [10-09 §4](journal/2026-10-09.md)

- **194차 Linux PC 회차 마감 갱신** — STATUS 시작점 Linux 기준 재작성(코드 50f2011 · nexa-ui a332468 · 전수 585/0 · T4 32/0 · CI 전부 ✓ · 실기 ⓐ~ⓔ · 다음 = T-131 잔여 → T-147 Linux → T-130) · MILESTONES M8 · TODO 순서 · 교훈 = nexa-ui 착수 전 fetch → [10-09 §3](journal/2026-10-09.md)

- **탭 최소 폭 · 닫기 뒤 여백 설정**(50f2011 · NEW-044 · 사용자 10-09) — `tabs.min_width` 80 · `tabs.close_pad` 2(40 %) · nexa-ui 182차 330710a(nexa-sql 세션) + 183차 3a2d923 · 시험 585/0 · 앱 PID 109290 → [10-09 §2](journal/2026-10-09.md)

- **클릭 동작 = 뗄 때**(DR-27 · 사용자 10-09) — nexa-ui 180차 5a04e13(nexa-sql 세션 · Checkbox · Switch · MenuBar) + 181차 71cde23(Radio · Combo · IconDrop · PosGrid · ColorPicker · Palette · Carousel · PathBar 세그먼트 · 메뉴 라벨 끌어 놓기) · dir3 9921d80(설정 창 밖 Up 전달) · 시험 584/0 · CI 14e57da ✓ = 3-OS 회복(xdg 시험 처방) → [10-09 §1](journal/2026-10-09.md)

## 2026-10-08

- **Linux PC 세션(192차)** — 실기 판정 자동화 T4 12개(ab2a724 · 즐겨찾기 · 팔레트 · 선택 반전 · 자연 정렬 · 압축 풀기 · 중복 · 폴더 비교 · 체크섬 · 폴더 크기 · 로그 창 · git 요약 · 대기/덤프 어휘) · T-113 개발 빌드 .desktop 설치 스크립트(d7c2205) · **GAP-022 Linux 휴지통 EXDEV**(319b12a · 다른 fs = `$topdir/.Trash-$uid`) · **T-131 Linux 우클릭 2차**(f0088b7 · 배경 메뉴 터미널/파일 관리자/속성 · 행 전자메일/파일 관리자에서 보기 · 터미널 탐지 13종) · 시험 584/0 · CI 37796267449 ✗(Windows T4 2개)로 **GAP-023 Windows 배경 메뉴 중복 찾기 · 폴더 비교 누락** 적발 → 5fec0ea 조립 한 길 → [10-08 §18](journal/2026-10-08.md)

- **자가 점검 메뉴 릴리스 숨김**(530c05b · 사용자 10-08) — `commands::DEV_ONLY` 단일 원천 · 메뉴바 · 팔레트 · 단축키 창 · 설정 키 카드 4곳이 `cfg!(debug_assertions)`로 갈림 · 명령은 그대로 · 릴리스 프로필 시험까지 통과 → [10-08 §17](journal/2026-10-08.md)

- **191차 마감 갱신** — STATUS 시작점(191차 · 설치본 ebcbd92 PID 31776 · 세션 nexa-dir3-07/ba · CI 6건 · 원격 main e64be8d · 병합할 브랜치 없음) · 191차 스택 · MILESTONES M8 메모리 2차 ✅ → [10-08 §16](journal/2026-10-08.md)

- **메모리 점검 2차**(d1090cf · nexa-ui 81a588a · T-179) — 미리보기 4K 사진 1장 = 힙 +35 MB 누적 → 축소본 캐시(유휴 뒤 Private 125.5 → 55.8 MB) · 우클릭 셸 확장 DLL 해제 · `ctxmenu.shell` · 미집계 분해 행 · 결정 대기 = `ctxmenu.shell` 기본값 · d25e24e 기동 명령 유휴 시계 되감기(재측정 유휴 뒤 WS 91 → 22 MB · 모듈 −24) · ebcbd92 분해 행 라벨 축약 · 설치본 교체 PID 31776 → [10-08 §16](journal/2026-10-08.md)

- **릴리스 v0.23.3**(태그 224139b · run 37755301042 전 잡 ✓ · 자산 9 · brew 탭 246d2e7 · winget PR #448738 · #448740) — 게시 상태 판정: choco 0.23.1 Submitted/Ready → `CHOCO_PUSH` false 유지 · winget 0.23.1 MERGED → `WINGET_PUBLISH` true 복귀 → [10-08 §14](journal/2026-10-08.md)

- **190차 마감 갱신** — 릴리스 v0.23.3까지 포함(원격 main ce9743d · 태그 224139b · 전수 224139b 588/0 · CI 5건 ✓ · 남은 = winget PR 2건 · choco 0.23.1 승인 뒤 수동 제출) · MILESTONES M7 v0.23.2/v0.23.3 → [10-08 §15](journal/2026-10-08.md)

- **190차 회차 정리** — git 갱신 방식 조사 → T-182 부하 처방(7498025) · T-183 자연 정렬 탭 보기 옵션(7dba73d) · 설치본 교체 main 4355764(PID 30488) · CI 3건 ✓ · 전수 588/0 · 두 세션 분담(코드 / 언어·문서·push) → [10-08 §13](journal/2026-10-08.md)

- **설치본 교체 = main 4355764**(git 부하 처방 + 자연 정렬 탭 보기 옵션 · PID 30488 · 이전 v0.23.2 본 .bak-20261008c) → [10-08 §12](journal/2026-10-08.md)

- **자연 정렬 = 다섯 번째 탭 보기 옵션**(7dba73d · T-183 · 사용자 10-08) — `list.view_scope` 범위 적용 · 설정 = 새 탭 기본값(켬) · 세션 bit4 · gate full 588/0 → [10-08 §11](journal/2026-10-08.md)

- **git 상태 부하 처방**(7498025 · T-182 · 사용자 10-08) — 정착 대기 · 시간 상한 · 실패 백오프 · 비활성 중단 = 폴더 감시 고급 설정 4키 · 외부 checkout 뒤 브랜치 이름 갱신 · **설치본 v0.23.2 교체**(PID 19616) → [10-08 §9 · §10](journal/2026-10-08.md)

- **릴리스 v0.23.2**(태그 4611735 · run 37708755317 전 잡 ✓ · 자산 9 · brew 탭 6c5e891 · **winget/choco 제외** = 변수 false) — 1차 run은 WiX 주석 `--`(WIX0104)로 Windows 실패 → 4611735 처방 + 로컬 build-msi 확인 → 재태그 → [10-08 §8](journal/2026-10-08.md)

- **189차 회차 정리** — 실기 4건 마감 · C 항목 전체(T-181 · T-180 · T-175 · GAP-021 · T-179 D·H · T-178 · T-176 ①~④) · 메모리 창 2건 · 성능 첫 기준선(📌 T6 46aa5ff) · 적발 3건(default-run · 폴더 크기 고리 · 유휴 D/N 깜빡임 = 결정 대기) · winget 0.23.1 MERGED · choco Pending → [10-08 §7](journal/2026-10-08.md)

- **프레임 계측** `NDIR_TRACE_FRAMES`(988f7fe · T-176 ④) → **폴더 크기 그리기 고리 제거**(46aa5ff · 120~170 fps → 250 ms 간격) · **성능 전수 첫 기준선**(📌 T6 46aa5ff · docs/25 §8-1) · 결정 대기 1건(유휴 D/N 깜빡임 하한) → [10-08 §6](journal/2026-10-08.md)

- **메모리 창 크기·바닥 줄**(ad8764b · 700×800 · 내용 맞춤 높이) · **T-176 시험 체계 차용** ①②③④(d2c5120 · a8e54bb · docs/25 절차서) · `default-run`(adcda7b · ndir bin 추가로 gate smoke 실패 처방) → [10-08 §5](journal/2026-10-08.md)

- **메모리 창 다시 그리기 생략**(e6adb65 · nexa-sql T-310 개념 · 표시 글 서명) · **T-178 콘솔 보조 `ndir.exe`**(b8916bc · PowerShell CLI 출력·캡처 정상 · MSI/zip 동봉) → [10-08 §4](journal/2026-10-08.md)

- **GAP-021 근본 처방**(b898cc4 · 실행 중 OS 테마 추종 = 2 s 레지스트리 폴링 + 포커스 복귀) · **T-179 D · H**(326b9dc · ZIP 스트리밍 inflate · 작업 끝 힙 반납) · 로컬 Rust 1.98.1 → 1.99.0(CI와 일치) → [10-08 §3](journal/2026-10-08.md)

- **C 3건** — T-181 Homebrew Cask `brew style` 6건(3e14445) · T-180 git 후속 3키(f7a1fb3) · T-175 체크섬 알고리즘별 스레드 병렬(62b254c) → [10-08 §2](journal/2026-10-08.md)

- **실기 4건 완료 처리**(사용자 10-08 · 메모리 창 전용 워킹 셋 · 테마/언어 시스템 값 · 플래시 설정 · 런처 폴더 항목) · C 항목 개발 순서(T-181 → T-180 → GAP-021 → T-175 → T-179 D/E/G/H → T-178 → T-176) → [10-08 §1](journal/2026-10-08.md)

## 2026-10-07

- **10-07 회차 정리(188차)** — 코드 7 · 기록 7 · nexa-ui 176/177 · gate full 3회 · 설치본 v0.23.1(PID 19676) · 남은 = winget/homebrew 재실행 · choco 검수 · 실기 4건 → [10-07 §10](journal/2026-10-07.md)
- **릴리스 v0.23.1**(태그 3c306ee · run 37641251716) — Release 공개(자산 9) · linux-repo ✓ · choco 2건 Submitted · winget **#448255/#448256** · brew 탭 **d806a48**(1회차 winget/homebrew는 GitHub 쓰기 장애 15:07~15:18Z → 2분 재시도 루프 → attempt 3 전 잡 ✓) · T-181 brew style 7건 → [10-07 §9](journal/2026-10-07.md)
- **테마/언어 "시스템 (OS 현재 값)" + 메뉴 열 때 OS 테마 재판정**(3c306ee · nexa-ui 176 `MenuBar::set_label` · GAP-021 완화) · nexa-ui 177 셸 아이콘 시험 5회 재시도(CI windows 흔들림) · 버전 0.23.1(6914810) → [10-07 §9](journal/2026-10-07.md)
- **설치본 4e558e0 교체(PID 23128)** · 메모리 창 전용 워킹 셋 after = 작업 관리자와 20~32 KB 차 ✓(PID 기준 조회 · 인스턴스 이름 조회 함정 기록) → [10-07 §8](journal/2026-10-07.md)
- **런처 폴더 항목 → 활성 패널 이동**(T-174 · 5cec87c) · 묶음 push 7705785 · gate full 576/0 → [10-07 §6~§7](journal/2026-10-07.md)
- **"확인 없이 진행" 지시 → 기본값 확인 대기 해제(구현값 유지) · T-173 ✅ 5aef7f2(CLAUDE.md §3)** → [10-07 §5](journal/2026-10-07.md)
- **플래시 설정 5종**(bce31ce · nexa-sql 차용 · 라이선스 창 배선) · **시스템 테마 Dark 기동 고정 결함**(d933046 · Windows 레지스트리 우선 · 남은 한계 GAP-021 · nexa-sql에도 전달) → [10-07 §3~§4](journal/2026-10-07.md)
- **세션 재연결**(개발 nexa-dir3-42 · 협업 nexa-dir3-fe) · **메모리 창 "전용 워킹 셋(작업 관리자 기준)" 행**(196f71f · NEW-002 후속 · 전용(커밋) 23.7 MB vs 작업 관리자 6.3 MB 축 차이) → [10-07 §1~§2](journal/2026-10-07.md)

## 2026-10-05

- **git 요약 Starship 계열 · 사건 기반 갱신 + 30 s 안전망**(NEW-005 3차 · 348da08 · `--no-optional-locks` · `--show-stash` · 5 s 타임아웃 · T-180 후속) → [§86](journal/2026-10-05.md)
- **10-06 회차 정리**: T-107 터미널 환경 차단(8ef5a29) · 도크 이동 글리프 최종(7a85b46 · nexa-ui d0aaf25) · 완료 = T-138 · T-92 · T-166 2차 · T-167 2차 · T-179 A·F·J · T-107 · 시험 549 → 571 → [§85](journal/2026-10-05.md)
- **도크 이동 글리프 다듬기**(8390774 · nexa-ui 163/164) · **터미널 색 사라짐 원인 = 환경 변수 상속**(NO_COLOR · CLAUDE_* → T-107) → [§84](journal/2026-10-05.md)
- **링크 화살표 = 실제 링크만**(8ec8e20) · **도크 "폴더로 이동" 글리프**(6319042 · nexa-ui 162) → [§83](journal/2026-10-05.md)
- **폴더 크기 작업 큐**(T-166 2차 · 5359834 · 동시 2 · 큐 50 · 빠른 이동 건너뛰기 250 ms · 측정 대기 중 · 시험 571/0) → [§82](journal/2026-10-05.md)
- **디버그 빌드 창 제목** "Nexa Dir (Debug)"(5b72a5d · 보조 창 15종 접두 통일 · log_win "Nexa SQL" 잔재 수정) · 로그 토글 "보기" 그룹(92ad81f · 5a615e4) → [§80~§81](journal/2026-10-05.md)
- **도구 모음 로그 창 토글 ≡**(e9aaff6 · 블록 `log` · 열림 상태 동기) → [§80](journal/2026-10-05.md)
- **토글 문구 · 범위 툴팁**(13f9225 · "파일 또는 폴더" · "— 범위: 폴더") → [§79](journal/2026-10-05.md)
- **보기 메뉴 테마 · 언어 하위 메뉴**(cb5b03b · 사용자 10-06) → [§78](journal/2026-10-05.md)
- **로그 창**(T-92 · f2f2f1d · ndir-log 파일 I/O 0 · F10 · `log.*` 13 · 개발자 상세 게이트 · 계측 1차 4곳 · 시험 567/0) → [§77](journal/2026-10-05.md)
- **명령 팔레트**(T-138 · 6379e5a · nexa-ui 161 `Palette` · Ctrl/Cmd+Shift+P · COMMANDS 자동 생성 · MRU · 한글 IME · 시험 557/0) → [§76](journal/2026-10-05.md)
- **명령 팔레트 · 로그 창 사전 분석**(T-138 · T-92 착수 · nexa-sql palette.rs → nexa-ctl 승격 · nsql-log 의존 0 이식 · 결함 2) · 9994462/39e8378 CI ✓ → [§75](journal/2026-10-05.md)
- **메모리 절감 묶음**(9994462 · nexa-ui 86bc94a · 셸 메뉴 선행 구축 기본 끔 · 유휴 60 s 트림 · 글꼴 상주 계측 · 전후: select Private 58.3 → 11.3 MB · 핸들 1,084 → 317 · 스레드 42 → 13 · idle 17.1 → 11.1 MB) → [§74](journal/2026-10-05.md)
- **체크섬 창 개편**(55038ef · 여러 파일 표 · 자동 계산 상한 512 MB · 워커 우선순위 낮춤) · 메모리 전후 비교 before 기준값(`membench.ps1`) → [§73](journal/2026-10-05.md)
- **메모리 원인 확정 · 누수 주기**(선행 구축 끄면 Private 50 → 13 MB · 핸들 994 → 412 = J 1순위 · 일회성 · 폴더 이동당 스레드 +1도 J의 부수 효과(셸 확장 COM/스레드 풀 · 자체 누수 아님)) → [§72](journal/2026-10-05.md)
- **메모리 원인 지목**(실사용 재현 · 파일 1개 선택 = Private +34 MB · 핸들 +480 = 셸 메뉴 선행 구축이 확장 DLL 적재 · T-179 개선 묶음 A~J 사용자 선택 대기) → [§72](journal/2026-10-05.md)
- **메모리 점검 1차**(사용자 10-06 · 격리 비교 = 새 기동 차이 작음 · WS 2/3 = 글꼴 mmap · 실사용 Private 57 MB 미반환 · 핸들 +450 · dir2 재니터 트림 없음 · 개선안 A~I · `mem.dump` 8b45b33 · 현지 시각 표시 e8ec834) → [§72](journal/2026-10-05.md)
- **v0.23.0 릴리스 공개**(3차 성공 · 1차 = 셸 스크립트 실행 비트 18b9eac · 2차 = 창 서브시스템 + pwsh 파이프 panic bd801ff · winget PR #447018/#447019 · choco 검수 대기 · brew 29bf953 · pkg.sosomlab.com 71741e2 · T-178 CLI 보조 exe) → [§70](journal/2026-10-05.md)
- **배포 준비 완료**(T-160 · 64fd96c · winget/choco/brew/linux-repo 파이프라인 · render 게이트 4종 · 사용자 준비물 대기 · choco 제거 인자 실측 반영 afa18c3) · 9b3b0f0 CI ✓ → [§69](journal/2026-10-05.md)
- **키 이동 디바운스**(T-177 · 9b3b0f0 · 도크 갱신 60 ms · 마지막 선택만) · **배포 재개 사전 조사**(T-160 · 기준 nexa-clip · 조치 17건 · 시크릿 3 + 변수 2 등록 필요 · Inno → MSI 전환) → [§68](journal/2026-10-05.md)
- **nexa-sql 시험 체계 조사**(층 · V0~V3 · 회귀선 · 누수 기울기 · code-health · dir3 차용 후보 → T-176) → [§67](journal/2026-10-05.md)
- **실기 점검표**(이번 회차 신규 10건 · 41항목 · 조작/기대/결과 칸) → [§66](journal/2026-10-05.md)
- **T6 전체 성능 1회**(release · 기동 2,749 ms · 복사 3.1배 · 해시 5종 함께 32 MB/s → T-175 · 트리 10만 프레임 안 · [perf-2026-10-05](journal/perf-2026-10-05.md)) → [§65](journal/2026-10-05.md)
- **회차 마감 정리**(코드 14 · 기록 20 · 시험 504 → 548 · 외부 crate 0 · CI 전부 녹색 · 사용자 확인 대기 4종 · 다음 제안 순서 T-174 → 미러 삭제 → 압축 만들기 → 일괄 이름 변경 2차 …) → [§64](journal/2026-10-05.md)
- **폴더 비교 · 동기화 1차**(NEW-042/043 · a39d3a1 · 크기+시각 2초 · 결과 창 · →/←/⇄ · 자동 재비교) · c84ff2d CI ✓ · 개발 회차 마감(대상 7건 1차 완료 · 남은 = 압축 만들기) → [§63](journal/2026-10-05.md)
- **폴더 비교 · 동기화 사전 조사**(T-171/T-172 · 경쟁 도구 4종 · 두 패널 `root_path` · 행 색 훅 없음 · `copy_onto_with_progress` + 휴지통) → [§62](journal/2026-10-05.md)
- **중복 파일 찾기 1차**(NEW-041 · c84ff2d · 크기 → 앞 64 KiB CRC32 → SHA-256 · 묶음/✓ · 보존 규칙 · 휴지통) → [§61](journal/2026-10-05.md)
- **압축 풀기 1차**(NEW-040 · 89ae2e7 · zip Store/Deflate · tar · gz/tgz · 자체 inflate · zip slip 차단 · 우클릭 "압축 풀기 ▸") · 중복 찾기 사전 조사(T-170) · 704c399 · 89ae2e7 CI ✓ → [§59~§60](journal/2026-10-05.md)
- **압축 풀기 사전 조사**(T-169 · 목록 전용 · 디코더 0 · 1차 제안 = zip Store/Deflate + tar + gz/tgz · nexa-gfx `inflate_raw` 재사용) → [§58](journal/2026-10-05.md)
- **폴더 즐겨찾기 1차**(NEW-039 · 704c399 · Ctrl+D 넣기/빼기 · Ctrl+B 팝업 · 이동 메뉴 · 없는 폴더 회색 · `nav.favorites`) · T-174 런처 폴더 항목 결함 → [§57](journal/2026-10-05.md)
- **즐겨찾기 사전 조사**(T-168 · 런처는 폴더 패널 이동 없음 · 권장 = 별도 목록 ★ 팝업 + Ctrl+D) · 0953f27 CI ✓ → [§56](journal/2026-10-05.md)
- **체크섬 1차**(NEW-038 · 0953f27 · 직접 구현 5종 · 체크섬 창 = 진행 · 비교 · 복사 · 작업 슬롯 1 · `hash.algos`) · 85e405d CI ✓ → [§55](journal/2026-10-05.md)
- **폴더 크기 계산 1차**(NEW-037 · 85e405d · 정보 도크 자동 · 점진 표시 · 감시/전송 뒤 무효화 · `dock.folder_size`) · 체크섬 방침 = 창 안 진행 막대 + 직접 구현 5종 → [§54](journal/2026-10-05.md)
- **폴더 크기 설계 결정**(T-166 · 정보 도크 자동 · `DirSizes` · 감시 무효화 · `dock.folder_size`) · docs/01 통지 구조 정정(`EventLoopProxy` 미사용) · T-173 → [§53](journal/2026-10-05.md)
- **폴더 크기 사전 조사**(T-166 · dir2 없음 · 재사용 틀 = 전송 `TransferShared` + 단일 슬롯 · nexa-ui 진행 = `SegProgress`뿐 · ⚠ `EventLoopProxy` 미사용 = 문서 서술과 다름) · c2999b7 CI ✓ → [§52](journal/2026-10-05.md)
- **자연 정렬 토글**(c2999b7 · 도구 모음 보기 옵션 "1 2 ↓" · `view.natural_sort` · 일괄 이름 변경 미리보기도 같은 순서) → [§51](journal/2026-10-05.md)
- **내장 해시 분석**(T-167 · sha2는 이미 포함 = SHA-256/512 ≈ 0 KB · 권장 7종 합계 20~40 KB · 사용자 요건 = 별도 스레드 · 진행 확인 · 한 번에 한 작업) → [§50](journal/2026-10-05.md)
- **사용자 지정 대상 7건 등재**(폴더 크기 · 체크섬 · 즐겨찾기 · 압축 · 중복 찾기 · 폴더 비교 · 동기화 = NEW-037~043 · T-166~172 · 보류 권장 해제) · f214492 CI ✓(T-165 확인) → [§49](journal/2026-10-05.md)
- **선택 반전**(NEW-036 · f214492 · 편집 메뉴 · Ctrl+Shift+A · 보이는 행 기준) · 병렬 복사 중단 시험 결정화(133fc0c · b54ce4f macOS 흔들림 → 재실행 ✓ · T-165) → [§48](journal/2026-10-05.md)
- **자연 정렬**(NEW-035 · b54ce4f · `cmp_natural` · `list.sort_natural` 기본 켬 · file2 < file10) · 0d416f8 CI ✓ → [§47](journal/2026-10-05.md)
- **일괄 이름 변경 1차**(T-162 · 0d416f8 · 덮어쓰기 방지 `apply_renames` · 맞바꾸기/연쇄 임시 이름 2단계 · 날짜 현지 시간대 · 충돌 행만 건너뜀 · 첫 칸 포커스 · Enter/Space · 실행 취소 `RenameBatchOp`) → [§46](journal/2026-10-05.md)
- **고속 복사 전략 계층 1차**(NEW-007 · f458537 · Windows `CopyFileExW` + 폴더 안 파일 병렬 · 다른 OS = 루프 + 수정 시각/권한 보존 · 고급 설정 3키 · docs/24 · 16 KiB×4,000개 15~19초 → 4~5.5초) · 일괄 이름 변경 · 남은/인기 기능 사전 분석(§44 · T-162/163) · T-164 고속 복사 2차 → [§45](journal/2026-10-05.md)
- **더블클릭 = 단어 · 트리플 = 줄 선택**(정보 · 미리보기 · 터미널 · nexa-ui 159 · a837ac5) · **실행 때 콘솔 창 제거**(windows_subsystem + AttachConsole · e03f712) · T4 부하 흔들림 관찰(T-161) · 사용자 검토 요청 2건(T-162 일괄 이름 변경 · T-163 남은/인기 기능) → [journal 10-05 §43](journal/2026-10-05.md)
- **메인 창 OS 입력기 연결**(종전 = 한 번도 안 붙여 경로 바 한글 불가 · 작업 표시줄 한/영 표시 무반응 · `ime_sink` 모달 > 편집 > 터미널 > 목록 · nexa-ui 158 `typeahead_ime` · c8fe23d) · §35 앱 한/영 토글 = 앱 조합 모드 전용으로 정정 → [journal 10-05 §42](journal/2026-10-05.md)
- **드롭 대상 = 파일 행 위면 그 파일이 든 폴더**(`drop_folder_of` · 트리 하위 폴더 묶음 강조 · 사용자 요청 · d25ff18) → [journal 10-05 §41](journal/2026-10-05.md)
- **배포 요청(T-160) 사전 분석**: linux-repo는 정식 latest 릴리스 + 고정 자산 이름(dir3 deb/rpm 이름 그대로 가능) + dispatch 신호 · dir3 release.yml은 늘 초안 → 공개로 바꿔야 linux-repo가 봄 · nexa-clip = 태그 즉시 공개 · winget/choco/brew(kiros33/homebrew-tap) 자동 게시 · dir2 = winget 0.22.0 · choco 0.20.0(0.21.0 대기) · 사용자 결정 = 패키지 ID · 버전 · 게시 승인 → [journal 10-05 §40](journal/2026-10-05.md)
- **수식키 남은 3건**(빈 곳 Shift+우클릭 확장 동사 · 터미널 Shift+우클릭 로컬 메뉴 · 터미널 Ctrl+V 붙여넣기 · 512021e · T-153) · 개발 세션 회차 마감 · STATUS "다음 할 일" = 다음 회차 후보 8묶음 → [journal 10-05 §39](journal/2026-10-05.md)
- **메뉴 항목 아이콘**(Windows 아이콘 글꼴 글리프 · 폴백 코드 도형 · 우클릭/보조/메뉴 바/입력 칸 편집 메뉴 · `menu.icons` NEW-034) · **성능 향상 모드가 행·메뉴 아이콘을 끈다**(`list.row_icons` NEW-033 · 잠금 · 저장값 유지) · d4aca0d · T-99 2차 일부 → [journal 10-05 §38](journal/2026-10-05.md)
- **자체 드롭 수신부**(winit 드롭 끄기 + IDropTarget · 커서 이동/복사/금지 실시간 · 폴더 행만 강조 · 상태줄 이동/복사 안내 · 머물면 열기 재구현 · 5ba67cf · T-154/155/157) · **덮어쓰기 질문에 대상 폴더**(3f82b21 · T-156) · 성능 향상 모드 분석(아이콘 끄는 키 자체가 없음) → [journal 10-05 §37](journal/2026-10-05.md)
- **경로 입력 확장**(`$HOME` · `${VAR:-기본}` · `${VAR%패턴}` · `$(basename …)`/`$(Split-Path …)` 내장 흉내 · `~` · 상대 경로 · 셸 실행 없음 · bcb706b · T-152 ✅) · 사용자 추가 요청 7건 등재(T-153~158 · 수식키 · 드래그 머무름 실기 실패 · 이동/복사 식별 · 충돌 창 · 강조 · 로그) · 탐색기 드롭 규칙 · 로그 보는 방법 분석 → [journal 10-05 §36](journal/2026-10-05.md)
- **타입어헤드 보완**(한글 조합 · 한/영 키 · ↑/↓ 일치 항목 순환 + 유지 리셋 · 설정 nexa-sql 기준 2000 ms · `typeahead.enabled` NEW-032 · 종전 설정 미적용 결함 수정 · nexa-ui 157 · adea995 · T-151) · 경로 입력 확장 사전 분석(T-152) → [journal 10-05 §35](journal/2026-10-05.md)
- **끌어오다 머물면 열기**(`transfer.dnd_hover_ms` 3초 · 배경 탭 전환 > 접힌 폴더 펼침 · 123a430 · T-147 · SHELL-067) · 개발 세션 회차 마감 → STATUS "다음 할 일" = 다음 회차 후보 기준 → [journal 10-05 §34](journal/2026-10-05.md)
- **드래그 수신 보강**(끌어오는 동안 지금 포인터 · Ctrl/Shift 추적 · 목록 가장자리 자동 스크롤 · 놓는 자리 · 수식키가 낡던 한계 해소 · c0084e2 · T-147 · Windows) · 실기 9항목 → [journal 10-05 §33](journal/2026-10-05.md)
- **메뉴 바도 순환 이동**(`menu.wrap_around` · nexa-ui 156 · 1990a54 · T-143 ✅) · **Linux T4 CI 필수 단계**(관찰 2회차 20/20 · 7de27b1 · T-117 ✅) · 회차 요약(T-148 6/6 · T-149 13건 · T-150 13/19) → [journal 10-05 §32](journal/2026-10-05.md)
- **도크 정보 "디스크 할당 크기"**(Windows 압축/클러스터 올림 · Unix st_blocks · 폴더/온라인 전용/네트워크 제외 · 1b0b1a4 · T-149 18 일부 · SHELL-081) → [journal 10-05 §31](journal/2026-10-05.md)
- **메뉴 글자 키**(`&` 니모닉 → 첫 글자 · 하나 = 실행 · 여럿 = 순환 · 설정 `menu.char_jump` 기본 on · NEW-031 · nexa-ui 155 · 8370165 · T-149 16) · T-117 관찰 1회차 = Linux 러너 X 런타임 없음 → 3a0157b → [journal 10-05 §30](journal/2026-10-05.md)
- **T4 시나리오 OS 분기**(`.scn` 모든 키에 `@windows`/`@linux`/`@macos`/`@unix` · ctx-menu · launcher 분기) · **CI Linux xvfb T4 관찰 단계**(continue-on-error · 산출물 t4-linux) · 864a0de · T-117 → [journal 10-05 §29](journal/2026-10-05.md)
- **드래그 발신 1차**(Windows OLE · 선택 파일을 다른 프로그램으로 끌어다 놓기 · CF_HDROP · 원본 안 지움 · d24bc51 · T-147 · 실기 6항목 대기) · §27 정정 철회(협업 세션 오류) · T-117 사전 분석 → [journal 10-05 §28](journal/2026-10-05.md)
- **T-147 DnD 사전 분석**(dir2 = CF_HDROP만 발신 · 텍스트 드롭 수신 없음 · 7-Zip 지연 렌더링 스테이징 · VMware/WT 근거 0 → 실측 필요 · dir3 = winit 드롭 끄기 + OleInitialize 필요) · CI 36ee393 · 77ffa74 녹색 → [journal 10-05 §27](journal/2026-10-05.md)
- **T-150 시험 보강 +13**(X버튼 · 타입어헤드 · 커서 아래 휠 · 항상 맨 위 · 붙여넣기 대상 · F3/Tab/Ctrl+Tab 키 경로 · 세션 디바운스 · 터미널 cd · 키 라우팅 · 선택 드래그 스크롤 · 잘라내기 흐림 · OS 테마 · 히트 존 · 36ee393 · 77ffa74) · T-147 DnD 사전 분석 착수 → [journal 10-05 §26](journal/2026-10-05.md)
- **펼친 하위 폴더도 감시**(현재 폴더 + 펼친 폴더 64개 · 두 패널 합집합 · 펼침 유지 재열람 · 4bf2a2f · T-149 8 · WINB-014 · 서명 프로브는 미이식) · T-150 시험 보강 착수 · T-149 나머지는 그 뒤 → [journal 10-05 §25](journal/2026-10-05.md)
- **우클릭 글자 편집 메뉴 3곳**(이름 바꾸기 필드 6항목 · 터미널 복사/붙여넣기/모두 선택 · 도크 글 복사/모두 선택 · e9f8948 · T-149 12 · CMD-086~096) · T-150 시험 후보 19건 목록 전달 → [journal 10-05 §24](journal/2026-10-05.md)
- **긴 이름 · 값의 끝 말줄임(`…`)**(nexa-ui 154 nexa-grid `ellipsize_end` · 이름 칸 · 일반 칸 · 0a766f4 · T-149 5 · N-02) → [journal 10-05 §23](journal/2026-10-05.md)
- **느린 재클릭 = 이름 바꾸기**(탐색기 관례 · 선택된 항목 1초 뒤 재클릭 → 더블클릭 시간 뒤 편집 · 키/끌기/새 클릭 = 취소 · `app/slowclick.rs` · 25a7a2a · T-149 4 · CMD-407) → [journal 10-05 §22](journal/2026-10-05.md)
- **경로 바 `shell:` 별칭**(`shell:startup` · `shell:downloads` · `shell:::{GUID}` → 실경로 · Windows SHParseDisplayName · 다른 OS = 없음 · ce75896 · T-149 19 · KEY-131) → [journal 10-05 §21](journal/2026-10-05.md)
- **이름 편집 · 경로 편집 · 전송 중 감시 재열람 미루기**(`reload_deferred` · 미룬 폴더는 다음 틱에 합침 · 통지 유실 없음 · 5eda239 · T-149 14 · WINC-151) → [journal 10-05 §20](journal/2026-10-05.md)
- **여러 폴더에 걸친 선택의 우클릭 = 캐럿 항목의 부모 폴더 것만 대상**(`context_targets` · 트리 보기 셸 메뉴 대상 오류 방지 · 99c4be6 · T-149 13 · WINA-084) → [journal 10-05 §19](journal/2026-10-05.md)
- **열 머리글 우클릭 = "파일 컬럼…" → 열 배치 편집 창**(종전 = 배경 셸 메뉴 · dca2406 · T-149 11 · CMD-097~099 ✅ 복귀) → [journal 10-05 §18](journal/2026-10-05.md)
- **휴지통 삭제 일부 실패 = 남은 항목 선택 + [다시 시도]**(`Trash::remaining` · 지워진 것만 실행 취소 기록 · 1233db2 · T-149 10 · CMD-112) → [journal 10-05 §17](journal/2026-10-05.md)
- **배경 탭 낡음 해소**(전환 · 닫기로 드러난 탭 = 다시 읽기 · 캐럿/스크롤 유지 · 이름 편집 중 미룸 · 126c4ad · T-149 7 · PANEL-015/016) → [journal 10-05 §16](journal/2026-10-05.md)
- **탭 더블클릭 = 설정 동작(닫기/고정/잠금) · 탭 바 빈 곳 더블클릭 = 새 탭**(`tabs.dblclick`을 읽는 곳이 없던 것 · 3587451 · T-149 3) → [journal 10-05 §15](journal/2026-10-05.md)
- **드라이브/볼륨 변경 → "내 PC" 재열람**(`Disk::volumes_stamp` 3-OS 폴링 포트 · WM_DEVICECHANGE 대응 · ba98ee9) · **T-148 6/6 종결**(SHCNE는 클라우드 묶음으로 이관) → [journal 10-05 §14](journal/2026-10-05.md)
- **결함 2건 수정**(Shift+F10 · 메뉴 키 행 메뉴 = 키 경로 · 명령행 시작 경로 KEY-301) · **ICO 디코더**(nexa-ui 153 · .ico 미리보기 · 사용자 아이콘) · 5e150a5 · T-148 5/6 → [journal 10-05 §13](journal/2026-10-05.md)
- **검증 매트릭스 정합성 정리**(☐/🚧 73행 코드 대조 · 21행 정정 · ✅인데 틀린 3행 → 🚧) · dir2 대비 누락 목록(T-149) · WINA/B/C 시험 후보 19건(T-150) → [journal 10-05 §12](journal/2026-10-05.md)
- **T-148 4/6**: Shift+우클릭 확장 동사(SHELL-004) · 터미널 RTF 복사(Windows) · 삭제 전 잠금 확인(WINB-024 · 3버튼) · IME 조합 창 = 캐럿(GAP-014 · T-105) · 6ff7410 · e66a973 · 2cc7c11 · ⚠ 결함 발견 2(Shift+F10 명령 ID 불일치 · 명령행 경로 인자 미동작) → [journal 10-05 §11](journal/2026-10-05.md)
- **사용자 결정 3건**: 클라우드 = 목록 등재 · 대기(T-72 · T-129 · Q-6) · DnD = 요구 확정(보내기 · 받기 · 가상 머신 · Windows Terminal · T-147 P0) · "그 밖" 6건 = 진행(T-148) · 6건 사전 분석(dir3 `WM_DEVICECHANGE` 0건 발견 · RTF 내보내기는 이미 이식 · dir2엔 ICO 디코더 없음) → [journal 10-05 §9](journal/2026-10-05.md)
- **Windows PC 세션 마감**(10-04 ~ 10-05 · dir3 코드 13 · nexa-ui 145~152 · 병합할 브랜치 없음) — STATUS 시작점 재작성 · 후속 T-144~146 · 분담 = 세션 시작 때 `ListAgents` 확인 → [journal 10-05 §8](journal/2026-10-05.md)
- **글꼴 이름 탐색 = 실제 이름까지**(nexa-ui 152 · 파일명 접두 실패 시 name 테이블 · TTC 얼굴) — "굴림체" 미적용 · ⚠ 기본값 Consolas가 D2Coding으로 그려지던 것(파일명 consola.ttf) 같은 원인 · 기본 터미널 글꼴이 실제 Consolas로 바뀜 → [journal 10-05 §7](journal/2026-10-05.md)
- **빠른 실행 아이콘의 바로 가기 화살표 제거**(전역 링크 오버레이가 앱 실행 별칭 wt.exe · pwsh에 번지던 것 · nexa-ui 151 `IconKey::PathPlain` · 파일 목록 화살표 유지 · 57943de) → [journal 10-05 §6](journal/2026-10-05.md)
- **`term.font_face` 쉼표 목록 결함 수정**(목록 전체를 이름 하나로 찾아 OS 기본으로 떨어지던 것 · `split_face_list`) · **터미널 글꼴 설정 즉시 적용**(`NEEDS_RESTART` 제거 · 고정폭 체인 즉시 재구성) · 87b4740 → [journal 10-05 §5](journal/2026-10-05.md)
- **터미널 글꼴 크기 = Linux 경로와 같은 계산**(따르기 끔일 때 본문 지표 환산 + Mono 보정 1.15배 + 줄 높이 +3으로 너무 크던 것 · 크기 원천만 다름) · "터미널 글꼴 크기 기준" 결정 해소(끔 = Linux 기준 · 켬 = WT pt) · 716f0b3 → [journal 10-05 §4](journal/2026-10-05.md)
- **상태줄 메모리 칸(M) 폭**: 견본 128.0GB 하나(`MEM_HINT`) · 숫자와 단위 빈칸 제거(`11.6GB`) · CPU 100.0% 기준 유지(사용자 확정) · 1e4520b · e7cd2b4 → [journal 10-05 §3](journal/2026-10-05.md)
- **메뉴 ∧/∨ 띠 누르고 있기 = 계속 이동**(350 ms 뒤 70 ms마다 · nexa-ui 150) · **설정 `menu.wrap_around`**(메뉴 ↑/↓ 순환 · 기본 on · NEW-030) · ⚠ **gate.sh 시험 판정 오판 수정**(런처 시험 자식의 `error: Unrecognized option: 'version'` 줄 → 종료 코드 + 실패 수) · dff8a77 · 094997f → [journal 10-05 §2](journal/2026-10-05.md)
- **사용자 요청 5건 묶음**: 상태줄 CPU · 메모리 사용률 단계 색(적음 ~ 심각 · 위험/심각 = 빨강 바탕 · nexa-ui 149 `tint`) · 메모리 창 [힙 정리] "정리 중…" 잠금 + 결과 줄 · 설정 `scroll.fast_keys`(키보드 ↑/↓ 고속 스크롤 · NEW-029) · 메뉴 ∧/∨ 띠 hover/클릭 3행 · D/N 두 줄 1 px 간격 가운데(nexa-ui 148) · 6c42c90 → [journal 10-05 §1](journal/2026-10-05.md)

## 2026-10-04

- **상태줄 D/N 칸 = 삼각형 표식(고정 자리) + 속도 단계 깜빡임 0~9**(nexa-ui 147 `StatusMarker` · `rate_level` · 송수신 없으면 깨우지 않음 · ⚠ 깜빡임 = 창 전체 다시 그리기 · 14c6866 · T-94) → [journal 10-04 §29](journal/2026-10-04.md)
- **전송 결과 안내에 전체 대상 수**("전체 3 · 전송 2 · 건너뜀 1 · 취소됨" · `result_parts` · `ops.total` 3언어 · daa499d · T-96 일부) · 로그 확인 방법 질문 → T-92 우선순위 근거 → [journal 10-04 §28](journal/2026-10-04.md)
- **전송 취소 = 손대지 못한 항목도 건너뜀**(막대 진한 회색 · 결과 안내 건너뜀 수 = 엔진 + 미처리 · `skipped_total` · 엔진 결과 불변 · 89df13a · T-96 일부) → [journal 10-04 §27](journal/2026-10-04.md)
- **전송 창 — 덮어쓰기 질문 중에도 앞 항목 결과 즉시 반영**(질문 틱에서 스냅숏 갱신을 건너뛰던 것 · `sync_progress_win`을 틱 맨 앞으로 · 9137085 · T-96 일부) → [journal 10-04 §26](journal/2026-10-04.md)
- **메모리 창 개편**(T-93 3차 · 42ccb5a · 누적 정보 + 60 표본 그래프 + 영역 색 막대 · 기능별 묶음 6 · 영역 13 · ▲/▼ 변화량 · [힙 정리] · 창 닫힘 = 비용 0 · nexa-ui 146 `Font` 메모리 조회) · Windows PC 세션 분담 재정렬 → [journal 10-04 §25](journal/2026-10-04.md)
- **우클릭 메뉴 스크롤**(nexa-ui 145 · 오버레이 막대 · 양 끝 맞춤 · ∧/∨) · **경로/이름 복사 = dir2 기준**(셸 자리 대체 · 이름 복사 바로 아래 · 화면 순서 · 943e6e8) · 사용자 보고 2(클릭 느림 · 기본 아이콘) · nexa-fs 흔들림 재현 안 됨 → [journal 10-04 §24](journal/2026-10-04.md)
- **보기 메뉴 택일 항목 ● 표시**(다섯 묶음 전부 표시 없던 결함) · **성능 향상 모드 1차**(`perf.boost` = 시스템 상태 모니터링 칸 제거 · 조회 중지 · T-99 · NEW-008) → [journal 10-04 §23](journal/2026-10-04.md)
- **첫 덮어쓰기 질문도 진행 창 안**(657679c 결함 — 진행 창 생성 전 판정 · 사전 확인 창 제거) · Command Palette 검토 등재(T-138) · gate.sh 형제 문서 커밋도 full 유발(T-139) → [journal 10-04 §22](journal/2026-10-04.md)
- **전송 [닫기 (N)] = 기본 버튼 색**(nexa-ui 144) · **덮어쓰기 질문을 진행 창 안에서**(Wayland에서 대화상자가 진행 창을 덮던 것 · T-96 일부) · ⚠ T4 delete-confirm 패닉 2회째(T-136) · 반복 시나리오 창이 사용자 화면을 가림(T-137 · xvfb 없음) → [journal 10-04 §21](journal/2026-10-04.md)
- **두 줄 칸 여백 최소화**(줄 글꼴 9.5 → 12 px · 잉크 실측 · nexa-ui 143 띠 누적 비율 분할) → [journal 10-04 §20](journal/2026-10-04.md)
- **디스크 · 네트워크 칸 = 두 줄**(위 ↑ 빨강 · 아래 ↓ 파랑 · 9.5 px 고정 · nexa-ui 142 `StatusSeg.rows`) · 값/단위 글꼴 차등(§18) 철회 → [journal 10-04 §19](journal/2026-10-04.md)
- **시스템 상태 칸 글꼴**(값 = 상태줄 −1 · 단위 = −2 · 폭도 그 크기로 · 아래쪽 맞춤 · nexa-ui 141 `font_delta`) → [journal 10-04 §18](journal/2026-10-04.md)
- **상태줄 우클릭 = 툴바와 같은 메뉴**(상태바 편집… · 설정…) · 새 게이트 첫 quick 적용 · nexa-ui 139 · 140차(다른 PC) ff-pull 뒤 full 통과 → [journal 10-04 §17](journal/2026-10-04.md)
- **게이트 단계화**(DR-26 · `scripts/gate.sh` auto/quick/full · 사용자 "전수는 기록 없음 · 오래됨 · 핵심 변경 · 중요 시점에만") · docs/18 §3 단일 원천 재작성 · docs/15 DoD ④ → [journal 10-04 §16](journal/2026-10-04.md)
- **i18n 사용자 결정 4건**(KB 유지 · ja OK 유지 · 런처 시드 라벨 유지 · 대체 언어 = 시스템 언어 → 영어) · `load_with_system` · **상태줄 팝업 토글**(같은 칸 다시 누르면 닫힘) · ⚠ T4 delete-confirm 타이밍 흔들림 1회(관찰) → [journal 10-04 §15](journal/2026-10-04.md)
- **Git 상태 요약**(탭 상태바 `↑앞섬 ↓뒤짐 ●변경` · porcelain v2 워커 · T-95 2차) · **메모리 창 영역 세분**(아이콘 캐시 · 터미널 버퍼 · T-93 2차 일부) · macOS 디스크 칸은 Mac 실기로 미룸 · 묶음 마감 → [journal 10-04 §14](journal/2026-10-04.md)
- **i18n 정리**(T-134 c 언어 전환 미반영 10곳 전부 · a · b 일부) · **툴바/빠른 실행 우클릭 메뉴**(T-133 · 빠른 실행 항목 추가/편집/삭제 = NEW-028) · 사용자 "잔여 업무 모두 진행" → [journal 10-04 §13](journal/2026-10-04.md)
- **10-04 마감**: 옛 상태줄 배치의 앱 메모리 칸 위치 수정(dd0b62c) · CI 3fe457e 녹색 · STATUS "다음 세션 시작점" 115차 기준으로 다시 씀(결정 대기 · 실기 판정 남은 것 · 대기열) → [journal 10-04 §12](journal/2026-10-04.md)
- **상태줄 약어 C · M · D · N + 칸 클릭 상세 팝업**(↑ 빨강 · ↓ 파랑 · 기본 너비 확보 = nexa-ui 137 StatusPart) · 맨 우측 앱 메모리 + 라이선스 · **메모리 창 1차**(T-93 · 영역 2 + 기타) · Dir CPU % → [journal 10-04 §11](journal/2026-10-04.md)
- **상태줄 칸 안 항목**(메모리 = Dir + 시스템 · 디스크 = 쓰기 · 읽기 · 네트워크 = 다운 · 업 · 순서 편집 = 그룹/자식) · **DR-25(DR-23 정정)** · ⚠ 협업 세션 `pkill`이 T4 시나리오를 죽인 사고 → 자기 PID만 종료 → [journal 10-04 §10](journal/2026-10-04.md)
- **상태줄 = 시스템 전체 부하 + 네트워크 다운/업**(platform/sysload 3-OS · macOS 디스크 후속) · 칸 순서 편집 창(`statusbar.layout` · 상태줄 우클릭) · 설정 재배치(일반 › 상태바 · 탭 › 일반/상태바) · DR-23 정정 필요 → [journal 10-04 §9](journal/2026-10-04.md)
- **툴바 아이콘 그림 90 % · hover = 아이콘 강조색 · 토글만 옅은 회색 배경**(사용자 요청 3 · `toolbar.icon_scale_pct` · nexa-ui 136 · NEW-027) → [journal 10-04 §8](journal/2026-10-04.md)
- **툴바 토글 켜짐 = 처음 모양으로 원복**(사용자 최종 · 기본 accent · line/#0000FF는 선택지로 · NEW-026 경과 4단계 마감 · 교훈 = 색 결정은 시안 먼저) → [journal 10-04 §7](journal/2026-10-04.md)
- **툴바 토글 켜짐 선 색 = #0000FF**(사용자 "토글 색이 너무 이상해… #0000FF로" · `toolbar.on_color` line · 새 키 `toolbar.on_line_color` · 초록 철회) → [journal 10-04 §6](journal/2026-10-04.md)
- **툴바 토글 켜짐 정정**(사용자 "배경은 원복하고 선만 초록으로") — 채움 = 강조색 26 % 그대로 · 테두리 + 아이콘 선 = 스위치 초록(해석 확인 대기) · nexa-ui 135 `on_line_color` → [journal 10-04 §5](journal/2026-10-04.md)
- **툴바 토글 켜짐 = 스위치 초록 채움 + 흰 아이콘**(사용자 A안 · `toolbar.on_color` green|accent · nexa-ui 134 · NEW-026 · 농도 설정은 accent일 때만 풀림) → [journal 10-04 §4](journal/2026-10-04.md)
- **macOS 휴지통 결함 수정**(T-135 · `trash_outcome` 순수 판정 · 폴백은 원본이 남았을 때만 · 실제 휴지통 시험 = CI 전용) · CI fbb6b62(procload 3-OS 첫 실행) · e73e06a 성공 → [journal 10-04 §3](journal/2026-10-04.md)
- **상태줄 칸 [탭][CPU][메모리][디스크 I/O][라이선스] · 패널마다 탭 상태바**(T-94 · T-95 1차 · platform/procload 3-OS · .git/HEAD 브랜치) · T-135 macOS 휴지통 원인 = resultingItemURL nil → 폴백 ENOENT(운영 결함) → [journal 10-04 §2](journal/2026-10-04.md)
- **언어 전환 열 제목 · 세션 복원 패널 기본 열 수정** · 상태 열 정렬(`SortKey::Status`) · nexa-ui 133 StatusBar 칸(⚠ clippy 빨강 5분) · T-134 i18n 조사(언어 전환 미반영 10곳 · 하드코딩 · 중복 키) · ⚠ macOS 휴지통 시험 흔들림 2회째(T-135) → [journal 10-04 §1](journal/2026-10-04.md)

## 2026-10-03

- **열 경계 더블클릭 자동 맞춤**(T-132 · dir2 이식 · 상한 `list.col_autofit_max` 연결) · ⚠ 열 폭을 끄다 창을 벗어나면 40으로 줄던 결함 수정 · 상태 열 폭 = 머리글 실측 · 런처 아이콘 기본 20 · 새 요청 4건(탭 상태바 · 상태바 정보 · 툴바/런처 우클릭 · i18n) → [journal §118](journal/2026-10-03.md)
- **Linux 우클릭 메뉴 통합 1차**(T-112 · NEW-025): 기본 앱으로 열기 · 다른 앱으로 열기 ▸ · 압축… · 속성(D-Bus) — .desktop · mimeapps.list · shared-mime-info · 실행은 실기 대기 · 2차 = T-131 · ⚠ 세션 열 폭 이주 관찰(size 40) · 새 요청 T-132 열 더블클릭 자동 맞춤 → [journal §117](journal/2026-10-03.md)
- **기본 열 = 이름 · 상태 · 크기 · 수정한 날짜 + "상태" 열**(T-126 · 권장안 · nexa-ui 132 아이콘 셀 · NEW-024) · GAP-018 클라우드 링크 오판 수정 · 세션 열 폭 key 이주 · ⚠ main CI 빨강 3차(WT 프로필 · 3a48673 복구) → [journal §116](journal/2026-10-03.md)
- **설정 종속 UX 1단계**(T-120 · NEW-023): 조건 Ne/OneOf · 여러 부모(AND) · 전이 잠금(기존 버그 수정) · DEPENDS 9 → 19 · 잠긴 이유 덧줄 · 잠긴 카드 초기화 막기 · 강제 값 표시(터미널 글꼴) · 사용자 값 보관 · 2단계 = T-130 → [journal §115](journal/2026-10-03.md)
- **컬럼 이동 표식**(T-123 · nexa-ui 131 · NEW-022) · ⚠ GAP-016 끌어 바꾼 컬럼 순서가 다른 탭 · 반대 패널 · 세션에 전파 · Esc 취소 → [journal §114](journal/2026-10-03.md)
- **탭 패널 간 드래그**(T-122 · 놓을 때 이동 · 끄는 중 대상 탭 바 강조 + 삽입선 · Esc 취소 · dir2 미리 보기 이동과 의도된 차이) · GAP-018 플레이스홀더 링크 오판 · GAP-019 SHELL-085 미이식 · GAP-020 열 배치 설정 기동 미적용 → [journal §113](journal/2026-10-03.md)
- **다중 정렬 머리**(T-127 · 표시 = 칸 오른쪽 끝 · 순번은 다중일 때만 · nexa-ui 130 · NEW-021 · PANEL-077과 의도된 차이) · ⚠ GAP-017 확장자 열이 종류로 정렬되던 것 수정 · T-126 사전 분석 → [journal §112](journal/2026-10-03.md)
- **탭 여러 줄 기본**(T-121 · `tabs.multiline` · 한 줄 ◀ ▶ 자리 3택 nexa-ui 129 · NEW-020) · ⚠ 탭 바 배율 결함 수정 · macOS 휴지통 시험 1회 실패(재발 감시) · 새 요청 T-126 · T-127 → [journal §111](journal/2026-10-03.md)
- **Linux 런처 = 앱 아이콘**(T-104 ✅ · nexa-ui 128 .desktop → 테마) · Unix 루트 `/` 탭 제목 · 경로 바 루트 세그먼트(⚠ nexa-ui 동작 변경) → [journal §110](journal/2026-10-03.md)
- **열 너비 동기화 수정**(T-124 · 열 key별 · 설정 창에서 켜도 즉시 · 같은 패널 전 탭) · GAP-016 열 순서 경로 미연결 → [journal §109](journal/2026-10-03.md)
- **네비 버튼 SVG(Windows 모양) · 도크 종류 칸 hover**(nexa-ui 127) · GAP-015 연결 안 된 설정 키 · 새 요청 T-121~T-124 · CI 빨강 2차 완전 복구(e5790ca · Windows 분기 단언) → [journal §108 · §106](journal/2026-10-03.md)
- **터미널 줄 바꿈 기본 끔**(`term.wrap` · 의도된 차이) → [journal §107](journal/2026-10-03.md)
- **⚠ main CI 빨강 2차**: 테마 기본 system이 windows · macos 러너의 light 테마를 타 `layout_golden` 실패 → ac7590b 픽스처 dark 고정 · docs/18 규칙(OS 상태를 타는 기본값 = 픽스처 고정) → [journal §106](journal/2026-10-03.md)
- **시간 설정 단위**(T-116 · 바꿀 키 없음 · 감시 시험) · **대소문자 구분 정렬 툴바 토글**(T-119 · 탭 보기 옵션 4종 · NEW-019) → [journal §105](journal/2026-10-03.md)
- **보기 관리 방법 4택**(전체 · 좌/우 패널 · 탭 · **폴더 = 기본** · NEW-018): 같은 폴더면 좌우 공통 · 폴더별 기억(세션 `dirview` · 상한 300) · `ui.theme` 기본 system → [journal §104](journal/2026-10-03.md)
- **스플리터 3종**(T-115 · nexa-ui 126 SplitBand · NEW-017): 패널 ↔ 도크 · 도크 좌우 추가 · 같은 두께 · hover 서서히 accent · 서로의 분할선 스냅 · 범위 불일치 수정 → [journal §103](journal/2026-10-03.md)
- **탭별 보기 옵션**(T-111): 숨김 · Dot · 폴더 우선의 주인 = 탭 · 설정 = 새 탭 기본값 · 보호 파일 = 전역 · `list.view_scope` 기본 tab(의도된 차이) · 세션 `panel{i}.views` → [journal §102](journal/2026-10-03.md)
- **툴바 "항상 위" → 새로 고침 그룹**(T-110 · dir2와 의도된 차이) · ⚠ main CI 빨강(T4 order-editor 기대값) → c1dc5a3 복구 · Linux 게이트에 T4 추가(Windows 전제 3개 제외) → [journal §101](journal/2026-10-03.md)
- **Linux PC 세션 분담**: 개발 세션(코드 · 커밋 · push) + 협업 세션(문서 · 빌드 · 재시작 · 사전 분석) · 같은 트리 규칙 · Wayland 앱 아이콘 = 사용자 영역 .desktop · 다음 슬라이스 T-110~T-114 → [journal §100](journal/2026-10-03.md)
- **Unix 점 파일 = 숨김**: 숨김 토글이 점 파일까지 · "점 파일 표시"는 Windows에만(설정 창 · 보기 메뉴 · 툴바) · NEW-016 · 화면 확인 대기 → [journal §99](journal/2026-10-03.md)
- **터미널 Linux 맞춤**: 선 쉐브론(nexa-ui 123 · T-109) · 시스템 고정폭 글꼴(이름만 · 크기 = `term.font_size`) · 한글 폴백 em(nexa-ui 125) · 칸 폭 반올림(⚠ Windows 실기 필요) · ➜ 넘쳐 그리기 · 탭 클릭 포커스 → [journal §98](journal/2026-10-03.md)
- **Linux 행 아이콘 = 아이콘 테마**: nexa-ui 124차 `icontheme`(freedesktop · PNG) · Yaru 실기 "완료" · 런처 바 아이콘은 잔여(T-104) → [journal §97](journal/2026-10-03.md)
- **10-03 마감 · Linux에서 이어가기**: STATUS 맨 위 "Linux에서 이어갈 때" 절 · TODO "다음 세션" 표(T-103~T-109) · 마감 게이트 17/17 → [journal §96](journal/2026-10-03.md)
- **Unix "내 PC"**: `/` · 홈 · 마운트된 볼륨(Linux mounts · macOS /Volumes · 시스템 자리 제외) · 홈 행 종류 = 폴더 · NEW-015 · 실기 대기 → [journal §95](journal/2026-10-03.md)
- **Linux 첫 실기 결함 2건**: 경로 바 Unix 구분자·세그먼트 경로(nexa-ui 122차) · 대체 쉐브론 크기 +3 · 그릴 수 있는 쌍 고르기 · 런처/행 아이콘은 후속(T-104) → [journal §94](journal/2026-10-03.md)
- **⚠ 목록 Enter · Alt+↓ 무반응 수정**: 키맵이 `nav.activate`로 가로챘는데 분기가 없었음 → `key_chord` 분리 · `nav.activate` = 캐럿 행 활성화 · 메뉴 열림 = 통과 · T3가 키맵 경로 그대로 · 실기(`ui.key`) Enter/Alt+↓/.lnk 진입 ✅ · Alt+←→↑ 실기는 사용자 확인 대기 → [journal §93](journal/2026-10-03.md)
- **링크 화살표 · 종류 "바로가기"**: nexa-ui 121차 `set_link_overlay`(SHGFI_LINKOVERLAY · 기본 꺼짐 · nexa-sql 시험 729) · dir3 앱 시작 때 켬 · 정션/심링크 행 경로 키 조회 · .lnk 종류 "바로가기" · 캡처 ✅(.lnk · 정션 · C:\Documents and Settings) · GAP-008 해소 → [journal §92](journal/2026-10-03.md)
- **사용자 결정**: `list.show_protected` 기본 off(숨김) 유지 확정 — dir2와 다른 의도된 차이 · docs/22 · 23 · 매트릭스 반영 → [journal §91](journal/2026-10-03.md)
- **⚠ CI 빨강 복구 · 흔들림 제거 · `cmd.activate`**: .lnk 시험이 러너 TEMP 8.3 짧은 이름 때문에 windows CI에서만 실패 → canonicalize 비교 · 고속 스크롤 시험을 순수 계산(`scroll_configs`)으로(전역 경쟁 제거) · `cmd.activate` 명령(캐럿 행 활성화) · docs/18 시험 규약 2줄 → [journal §90](journal/2026-10-03.md)
- **폴더 바로 가기 = 앱 안 이동**: .lnk 대상이 폴더면 활성 패널 이동(IShellLinkW::GetPath · Resolve 안 부름) · 파일 대상/해석 불가 = OS 열기 · macOS/Linux 무변화 · GAP-007 해소(dir2에 없던 Explorer 동작) · 실기 Enter 이동 확인 · ⚠ 흔들리는 시험 1건(고속 스크롤 전역 · 10회 중 1) 개발 세션 인계 → [journal §89](journal/2026-10-03.md)
- **T4 가짜 클립보드**: `NDIR_FAKE_CLIPBOARD=1`(프로세스 안 텍스트·파일 클립보드) · ndir-check가 모든 시나리오에 주입 → 게이트 전후 OS 클립보드 순번 10592 → 10592(무변화) 확인 · 시험 클립보드 접촉 위반 완전 해소 → [journal §88](journal/2026-10-03.md)
- **⚠ 시험의 실제 클립보드 접촉 수정**: `cargo test`가 사용자 텍스트 클립보드를 읽고 덮어쓰던 것을 시험 빌드 가짜로(호출부 25곳 · `test_build_never_touches_the_os_clipboard`) · T4 `edit.copy` 2곳은 아직 실제 파일 클립보드에 씀(env 가짜 예정) → [journal §87](journal/2026-10-03.md)
- **경로 편집 메뉴 · 더블클릭**: 편집 중 경로 바 우클릭 = 텍스트 메뉴 6항목(실행 취소 · 잘라내기 · 복사 · 붙여넣기 · 삭제 · 전체 선택 · 글자 편집만) · 더블클릭 = 전체 선택 · GAP-012 해소(dir2 win.rs:7472-7532 · 8638-8647) → [journal §86](journal/2026-10-03.md)
- **경로 자동완성**: dir2 `pathinput.rs` 그대로 이식(expand_env · suggest_folders) · 입력마다 폴더 제안(최대 20) · 제안 클릭 = 이동 · Esc = 팝업만 닫기 · 제출 시 %VAR%/$env:VAR 확장 · GAP-013 해소 · GAP-009 CI(ubuntu·macos) 통과 확인 → [journal §85](journal/2026-10-03.md)
- **바로 가기 확장자 숨김 · Unix 폴더 심링크 진입**: .lnk/.url/.appref-ms를 이름 칸에서 숨김(확장자 열 유지 · 이름 바꾸기 때 복원 · Windows만 · GAP-006) · Unix 폴더 심볼릭 링크를 폴더로 열거해 들어갈 수 있게(GAP-009 · CI에서 시험) → [journal §84](journal/2026-10-03.md)
- **보호된 OS 파일 숨기기 · ShellExecuteW**: `list.show_protected`(기본 숨김 · 숨김+시스템 = 보호 · macOS UF_HIDDEN/SF_RESTRICTED · Linux 해당 없음 · NEW-014) · Windows 열기를 `cmd /C start` → ShellExecuteW(GAP-010 · 이름의 & ^ % 위험 제거) → [journal §83](journal/2026-10-03.md)
- **키보드 메뉴 캐럿 자리 · 가짜 가로 막대 · 아이콘 칸 결론**: Shift+F10 행 메뉴 = 캐럿 행 옆(SHELL-003) · nexa-ui 120차 ContextMenu 폭 수정(소비자 기록 · nexa-sql 시험 729) · conhost는 Nerd 아이콘 1칸 → dir3 1칸 + 넘쳐 그리기 유지 → [journal §82](journal/2026-10-03.md)
- **우클릭 1회 표시 · 구분선 · 메뉴 스크롤 · 내부 설정**: 셸 항목 준비 뒤 완성 메뉴 한 번(대기 중 상태줄 표시 · 3 s 상한) · 빈 구분선 정리 · 창보다 긴 메뉴 스크롤 · `license.gates` = INTERNAL(설정 창·검색·JSON 제외) · `NDIR_TERM_TRACE` · `pty CxR` 덤프 · `ops.wait`(copy-paste.scn 흔들림 해소) → [journal §81](journal/2026-10-03.md)
- **캡처 판정 반영 · 소비자 기록 원칙**: nexa-ui 119차(글꼴 매칭 Regular 우선 · ⚠ 동작 변경 · nexa-sql 시험 729) · 툴바 기본 농도 26/12/20 % · 네비 폭 26 · 터미널 이탤릭 · 줄 높이 = 글꼴 줄 높이 · DR-24 + nexa-ui/nexa-license `docs/CONSUMER-CHANGES.md` 신설 → [journal §80](journal/2026-10-03.md)
- **터미널 WT 따라가기 1차 · 디자인 판정**: WT settings.json 글꼴 목록·크기 · 아이콘 넘쳐 그리기 · `term.follow_windows_terminal` · 시험 +2(182) · 캡처 판정(칸 폭 일치 · 줄 높이 큼 · 아이콘 작음 · 긴 이름 줄바꿈) · 글꼴 매칭이 Bold 파일을 잡는 문제 · 네비 간격 22 vs 26 · 툴바 테두리 사슬 → [journal §79](journal/2026-10-03.md)
- **네비 dir2 기준 · 툴바 부드러운 상태 · 경로 바 갭**: nexa-ui 118차 소비 · 네비 MDL2 em 13 + 잉크 가운데 + hover 배경 · 쉐브론 em 9 · 툴바 hover/켜짐 = 옅은 채움·테두리·알약(고급 설정 5) · 터미널 시작 중 캐럿 숨김 · GAP-011~014 등재 · GAP-011 ⚠(경로 편집 중 Ctrl+C/X/V/Z가 파일 명령) 즉시 수정(`path_edit` · 시험 +1 = 180) → [journal §78](journal/2026-10-03.md)
- **⚠ BUG-001 데이터 손실 수정**: 정션/심볼릭 링크를 다른 볼륨으로 이동하면 링크 대상 파일이 지워지던 결함(dir2에도 있음) → `is_link`/`remove_link` · 이동·복사·완전 삭제가 링크를 따라 들어가 지우지 않게 · 시험 +1 · GAP-006~010(.lnk·링크 처리) 등재 → [journal §77](journal/2026-10-03.md)
- **시작 중 유지 · 툴바 여백 · 스크롤 5건**: 터미널 got_output = 보이는 글자 기준(ConPTY 선행 제어 시퀀스 무시) · `toolbar.icon_pad`(기본 1 · 툴바 30) · dir2 스크롤 조치 호스트 반영(고속 스크롤 설정 · 시스템 휠 줄 수 · 터미널 휠 누적 · 도크 tick · F3 휠 누적) · 시험 +1(179) → [journal §76](journal/2026-10-03.md)
- **터미널 3건**: 펌프 시간 예산 6 ms + backlog 재개 · ConPTY 버퍼 VecDeque + 256 KiB 역압(출력 폭주 중 Ctrl+C 즉시) · 첫 출력 전 "{셸} 시작 중…"(DR-20) · 고정폭 체인에 설치된 Nerd Font 자동 폴백 + `term.fallback_fonts` · 시험 +2(178) → [journal §75](journal/2026-10-03.md)
- **툴바 그룹 도크 · 크기/간격 설정 · 값 분류 원칙**: nexa-ui 117차 소비 · 툴바 = `ToolDock` 5그룹(손잡이 드래그 이동 · 배치 저장) · `toolbar.icon_size/item_gap/group_gap/row_gap` · `launcher.icon_size/item_gap` 즉시 반영 · 도크 `::PC::` → 내 PC · 시험 +3(176) · docs/23 값 분류 원장(상수 52 · 고급 70 · 설정 13) + DR-19 · DR-20 1초 규칙 → [journal §74](journal/2026-10-03.md)
- **행 셸 아이콘 · 재열람 선택 복원 · 신규 기능 원장**: nexa-ui 116차 `set_icon_resolver` 소비 · `RowSource::icon`(dir2 아이콘 키) + `app/row_icons.rs` 아이콘 계층(직접 설정 `list.icon_overrides` → 파일 → 확장자 → 시스템 → 자체) · `TreeSource::reload` 정렬·펼침·선택 복원 · 시험 +5(173) · GAP-003/005 해소 · docs/22 NEW-001~009 · DR-15~18 · M9 · matrix-audit가 NEW도 감사 → [journal §73](journal/2026-10-03.md)
- **네비 MDL2 · 쉐브론 두부 · ctx.wait**: nexa-ui 115차(아이콘 글꼴 체인 · `set_marker_glyphs`) 소비 · `app/fonts.rs::init_icon_glyphs`(MDL2 있으면 dir2 PUA · 없으면 유니코드 대체) · 네비 dir2 글리프 · 기동 명령 `ctx.wait`(고정 대기 제거) · 시험 +1(168) · GAP-005 적발(감시 재열람이 선택을 안 살림 · PANEL-036 🚧) → [journal §72](journal/2026-10-03.md)
- **우클릭 가속 + 메뉴 아이콘**: dir2 X-61 이식 — 전용 메뉴 STA 스레드 `ndir-ctxmenu` · 선택 300 ms 머묾 선행 구축(배경 포함 · 감시 변경 무효화) · 즉시 열림 + "불러오는 중" 뒤 채움 · `invoke_async` · `hbmpItem` 아이콘 칸 · 구축 1.2~1.4 s → 캐시 조회 µs · 시험 +4(167) · SHELL-014~016 ✅ · 011 🚧 · GAP-003/004 등재 → [journal §71](journal/2026-10-03.md)
- **T-91 누락 문서·QA 표·성능 기준선**: port/52(UIX 23 · 빈칸 2 = FilePicker 주입 · 패널 행 아이콘) · 92(실기 QA 18 · OS 칸 오탐 보정) · 98(dir2 릴리스 대조) · 99(커버리지 96 %) · `perf-baseline.sh` 버그 3 수정 · 기동 2,935 ms(ctxmenu 1,884) · exe 5.06 MiB · 감사 4,289 덮음 100 % → [journal §70](journal/2026-10-03.md)
- **T-32 Toast 승격**: 앱 `toast.rs` → nexa-ui 114차 `nexa_ctl::controls::toast`(DR-2) · FolderTree/FilterBox = dir2에 실체 없음 → 범위 밖 ⚠ → [journal §69](journal/2026-10-03.md)
- **T-31 B 장식/굵은 셀**: nexa-ui 113차 `select_font_styled`(italic) · dir3 `apply_font_decor`(folder_bold/header_bold/header_italic 적용) · 터미널 SGR 1 굵게 그리기 · T3 +1 · UIC-311/313 ✅ · 315 ⚠ 수용 → [journal §68](journal/2026-10-03.md)
- **T-31 클립 스택**: nexa-ui 112차 `RasterCtx` 클립 스택 실제 구현(모든 어휘) + nexa-grid `paint_grid` 경계 클립 → dir3 T3 `panel_grid_pushes_its_bounds_as_clip` · 매트릭스 UIC-310 ✅ → [journal §67](journal/2026-10-03.md)
- **T-90 5차**: 남은 접두 묶음 행 28 → 원장 전 ID 덮음 → [journal §66](journal/2026-10-03.md)
- **T-90 4차**: 접두별 묶음 행 44(✅/🚧/⚠/☐ 사유) → [journal §65](journal/2026-10-03.md)
- **T-90 3차**: CMD 원장 대조 시험(45 대응) + CMD 묶음 행 9 → 덮음 37 % → [journal §64](journal/2026-10-03.md)
- **T-90 2차**: 원장을 읽는 전수 시험 2종(i18n 키 498 · settings 키 66) + 집단 행 4 → 덮음 29 % → [journal §63](journal/2026-10-03.md)
- **T-90 1차 매트릭스 전수 감사**: `scripts/matrix-audit.py`(원장 4,266 ID ↔ 매트릭스 대조 · 90 집계 생성 · 91 미착수 전수 생성 · `--check` 게이트) — 첫 실측 덮음 16 % → [journal §62](journal/2026-10-03.md)
- **DnD 1차 수신**: `app/dnd.rs`(winit DroppedFile → 틱 처리 · 폴더 행/패널 폴더 대상 · Ctrl/Shift/볼륨 판정 · 거부 규칙 · 전송 엔진) · 시험 +1(163) → [journal §61](journal/2026-10-03.md)
- **SHELL-044 잘라내기 흐림**: `TreeSource::is_ghosted` + `sync_cut_marks`(잘라내기/복사/전송 완료/포커스 복귀) · 시험 +1(162) → [journal §60](journal/2026-10-03.md)
- **T-63 매니저 1차**: 설정 창 플러그인 [설치…](파일 창 → 검증 → 사용자 폴더) · [삭제](사용자분) · 공급자 캐시 무재시작 재구성 · 시험 +1(161) → [journal §59](journal/2026-10-03.md)
- **fix(test)**: 자가 점검을 돌리는 단위 시험 2종을 CI 부분집합(`ci: true`)으로 — 실제 휴지통/셸 COM 동시 사용 교착(병렬 실행) 제거 → [journal §58](journal/2026-10-03.md)
- **T-52 macOS 시스템 휴지통**: `SystemTrash`(trashItemAtURL + 세션 기록 복원 · HomeTrash 폴백) · 시험 +1(macOS CI) → [journal §57](journal/2026-10-03.md)
- **T-53 Linux 파일 클립보드**: `clipboard_x11.rs` 다중 타깃(uri-list · gnome-copied-files · kde cut) + `platform/linux.rs::X11Files` · 시험 +1 → [journal §56](journal/2026-10-03.md)
- **T-52 macOS 파일 클립보드**: `platform/macclip.rs`(NSPasteboard 파일 URL · 앱 전용 cut 타입 + changeCount) · 시험 +1(macOS CI) → [journal §55](journal/2026-10-03.md)
- **T-52/53 폴더 감시 네이티브**: `platform/linuxwatch.rs`(inotify) · `platform/macwatch.rs`(kqueue) — 비차단 fd + 틱 poll · 폴백 · 소실 재구독 · OS별 시험 +2 → [journal §54](journal/2026-10-03.md)
- **SHELL-008 새로 만들기 ▸**: 행 메뉴 서브메뉴(폴더 · 텍스트 문서 · OS/사용자 템플릿) · `platform::Templates` 포트(Windows 레지스트리 ShellNew · 사용자 폴더 · XDG) · `create_new_at` + 템플릿 materialize · 시험 +3(160) → [journal §53](journal/2026-10-03.md)
- **T-30 B 런처 exe 아이콘**: `app/launcher_icons.rs`(nexa-fs IconService 비동기 · 16px Image · 글리프 폴백 · 150 ms 폴링) · 덤프 `launcher icons` · 시험 +2(157) → [journal §52](journal/2026-10-03.md)
- **T-63 B 플러그인 설정 페이지**: 설정 창 플러그인 분류 = 플러그인당 nexa-ctl `Checkbox`(해제 = `plugins.disabled`) + 로드 오류 줄 · 시험 +1(155) → [journal §51](journal/2026-10-03.md)
- **T-71 순서/표시 편집 창**: `order.rs`(모델 · dir2 문법) · `order_win.rs`(툴바/컬럼/컨텍스트 메뉴 공통 · 실시간 통지) · `app/order.rs` · 툴바 `toolbar.layout` 반영 · 컨텍스트 메뉴 `ctxmenu.layout` · 새 키 `list.col_layout` + 세션 `cols` · 시험 +6(154) → [journal §50](journal/2026-10-03.md)
- **T-82 패키징 3-OS**: `packaging/{lib.sh, linux, macos, windows}`(nexa-sql 이식 · MSI + 포터블 zip · pkg/dmg · deb/rpm · 동봉 `plugins/`) · `scripts/{third-party-notices, check-imports}` · `release.yml` · 브랜딩 PNG 세트 · §3-4 결정 확정 → [journal §49](journal/2026-10-03.md)
- **T-71 일괄 이름 변경 창**: `bulk_win.rs`(카드 스택 6종 · 실시간 미리보기 · 충돌 · 적용 토글 · 프리셋 콤보) · `app/bulk.rs`(적용 + undo 1건 · 프리셋 파일) · 시험 +2(148) → [journal §48](journal/2026-10-03.md)
- **T-05 `check-all.sh`**: 형제(nexa-ui · nexa-license) → dir3 게이트 전체(fmt·clippy·test·check-3os·smoke·selfcheck·시나리오) + `summary.txt` · `--quick` · `.ps1` 래퍼 → [journal §47](journal/2026-10-03.md)
- **T-70 전송 진행 창**: nexa-ui 111차 `SegProgress`(세그먼트 바) · `progress_win.rs`(취소 · 닫기 카운트다운) · 워커 항목별 진행 공유 · 시험 +2(146) → [journal §46](journal/2026-10-03.md)
- **사용자 피드백 — 글자 크기·전각 현상**: nexa-ui 110차 `Font::em_to_px` + `app/fonts.rs`(설정 em → 높이 px · 슬롯별 prefs · 고정폭 글꼴 `FontSet.mono`) → [journal §45](journal/2026-10-03.md)
- **T-62 C-3 미리보기 창 드래그 문자 선택**: 앵커/확장/확정 · 자동 스크롤 · 선택 배경 · Ctrl+C/A → [journal §44](journal/2026-10-03.md)
- **T-51 B-2c 휴지통 복원(삭제 undo)**: `Trash::restore` · `winrecycle.rs`(셸 undelete) · Linux `.trashinfo` 복원 · `TrashOp` 히스토리 · selfcheck 왕복 · 시험 +3(142) → [journal §43](journal/2026-10-03.md)
- **T-51 B-2b Windows 폴더 감시**: `winwatch.rs`(ReadDirectoryChangesW 스레드 · 중지 이벤트 · 오버플로 지속 · 죽음 관측 재구독) + 폴링 폴백 · `Watcher::poll_interval_ms`(250/1000) · selfcheck fs 감시 항목 · 시험 +2(139) → [journal §42](journal/2026-10-03.md)
- **T-51 B-2a 배경 셸 메뉴**: 포트 `bg_items`/`invoke_bg` · winshell `CreateViewObject` + 생성 감지 · 빈 영역 우클릭 = 셸 배경 항목 상단 + 고유 항목 · 새로 만들기 → 선택 + 이름 바꾸기 · selfcheck ctxmenu → [journal §41](journal/2026-10-03.md)
- **T-81 nexa-license 발급기 보강**: `mail_text` 제품 분기(nexa-dir = GUI 안내) · `id_prefix_for`(NDL) · E2E nexa-dir · 문서 정정(LIC-169) · 태그 → [journal §40](journal/2026-10-03.md)
- **T-30 A 툴바 SVG 아이콘**: dir2 `assets/toolbar` 13종 그대로 · `icons.rs`(nexa-ui 109차 `render_mask` → `ToolIcon::Mask` 테마 틴트 · 배율별 재렌더) · 글리프 폴백 · 시험 +3(135) → [journal §39](journal/2026-10-03.md)
- **T-62 C-2 SVG 래스터·인라인 이미지**: nexa-ui 108차(`nexa-gfx::svg` CPU 래스터 · `draw_image_hint` 캐시 · Adapt 전달) · `render_svg_impl` 3-OS(BMP 해시 파일) · preview_win 인라인 이미지 · `tree: text` · 시나리오 `mermaid` → [journal §38](journal/2026-10-03.md)
- **T-62 C-1 압축 그리드 창**: `archive_win.rs`(nexa-grid VirtualRows · 컬럼 8 · 정렬 · TSV 복사 · 상태 줄) · F3/↗ Archive → 그리드 · 덤프 `archive` · 시나리오 `archive-grid` · Linux CI 런처 시드 시험 수정 → [journal §37](journal/2026-10-03.md)
- **T-80 라이선스 창**: `license_win.rs`(표 · 요청 코드 · 파일 열기/제거) · About 대화상자([라이선스…]) · `file_win.rs`(nexa-dlg FilePicker 호스트 · 설정 찾아보기 공용) · `help.license` · 기동 명령 `license.install/dump` · i18n 3언어(ja 신규) · 시나리오 `license` → [journal §36](journal/2026-10-03.md)
- **T-42 퀵 런처 바**: `launcher.rs`(3-OS 시드 · `launcher.items` 파싱/직렬화 · Command 실행) · 도구 모음 아래 24 밴드 · `launch:<i>` · 설정/메뉴 즉시 반영 · 시나리오 `launcher` → [journal §35](journal/2026-10-03.md)
- **T-61 B 터미널 보강**: `TermStyle`(글꼴 크기 · 줄 바꿈 끄기 = 고정 열 + 가로 스크롤) · HTML 복사(`term.copy_format` · CF_HTML) · TUI 마우스 모드 SGR 보고(누름/뗌/휠) · `term.*` 설정 즉시 반영 → [journal §34](journal/2026-10-03.md)
- **T-51 B-1 Windows 셸 컨텍스트 메뉴**: `platform/winshell.rs`(IContextMenu → HMENU 열거 → 포트 항목 · 서브메뉴 2단 · InvokeCommand · `windows` crate) · 행 메뉴 상단 합류 + verb 가로채기 · 실기 시험 → [journal §33](journal/2026-10-03.md)
- **파일 행/배경 컨텍스트 메뉴**: `app/ctxmenu.rs`(dir2 §2-1/§2-2 앱 고유 항목 · 경로/이름 복사 · 폴더에 붙여넣기 · undo/redo 설명) · 우클릭/Shift+F10 · `ctx.pick`/덤프 `ctx` · 시나리오 `ctx-menu` → [journal §32](journal/2026-10-03.md)
- **T-62 B 독립 미리보기 창**: `preview_win.rs`(스타일드 7종 · 스크롤 · Esc · Ctrl+C) + `app/previewcmd.rs`(F3/↗ · 시임 · 압축 요약 · 암호 마스킹 대화상자 루프) · View 메뉴 등재 · 덤프 `pvwin` · 시나리오 `preview-window` → [journal §31](journal/2026-10-03.md)
- **T-29 A 대화상자 창**: `dlg_win.rs`(버튼 N · 마스킹 입력 · 모달) + `app/dialogs.rs`(요청 큐 · 결과 분기) — 영구 삭제 확인 · 전송 충돌 4버튼(작업 스레드 채널) · 기동 명령 `dlg.pick/dlg.type` · 시나리오 `delete-confirm` → [journal §30](journal/2026-10-03.md)
- **M6 B 새 폴더/새 파일 · 인라인 이름 바꾸기**: `create_new`(CreateOp · 생성 즉시 이름 바꾸기) · F2 → nexa-grid rename → `apply_rename`(RenameOp) · 편집 필드 Edit 명령 · 기동 명령 `ui.type`/`ui.press` · 시나리오 `new-rename` → [journal §29](journal/2026-10-03.md)
- **M6 A 파일 작업**: `app/ops.rs` — 복사/잘라내기(OS 클립보드 + 앱 내 사본) · 붙여넣기 = `ndir_ops::transfer` 작업 스레드 · 완료 토스트/재열람 · undo/redo(휴지통 삭제 주입) · 충돌 = 건너뜀(확인 창 T-29) · 덤프 `ops` · 시나리오 `copy-paste` → [journal §28](journal/2026-10-03.md)
- **T-54 자가 점검 창**: Help ▸ 자가 점검 — 작업 스레드 점검 · 판정 색 표 · 다시 점검/복사 · 명령·키·i18n 등재 · 덤프 `check` · 시나리오 `selfcheck-win` · CI plugins 잡 실행 비트 수정 → [journal §27](journal/2026-10-03.md)
- **T-63 A + T-07 플러그인 빌드·CI 검증**: `plugins.list` + `plugin-build.{sh,ps1}` · CI `plugins` 잡(wasm32 빌드 → 자가 점검 plugin으로 로드 검증) · 설정 창 플러그인 목록 설명 줄 → [journal §26](journal/2026-10-03.md)
- **M5 T-62 A 플러그인 런타임**: `src/preview/`(dir2 ABI 바이트 호환 wasmi 런타임 · 시임 · 압축 공급자 · 암호 슬롯) · 동봉 `plugins/*.wasm` 2종 무수정 로드 · 도크 미리보기 = 시임 소비 · 자가 점검 `plugin` · `preview.dump`/`list.select` · 시험 +18 · 시나리오 `preview-plugin` → [journal §25](journal/2026-10-03.md)
- **M5 T-61 A 도크 터미널**: Pty 포트 3-OS(ConPTY 수동 extern · forkpty) · `termview.rs` VT 셀 렌더·선택·스크롤백 · 키/마우스/→ cd 동기 · 기동 명령 `term.*` · ConPTY 실기 교훈 2(파이프 std 핸들 누수 · 종료 flush) · 시험 +7 · 시나리오 `term-echo` → [journal §24](journal/2026-10-03.md)
- **M5 T-60 하단 도크**: `InfoDock` 2개 = dir2 전폭 밴드 배치(높이 %·분할 %·단일 정보·숨김) · 정보 8줄/미리보기 텍스트·이미지 경로/터미널 자리 · `update_status` 길목 갱신 · `dock.dump` · 시험 +4 · 시나리오 `dock-info` → [journal §23](journal/2026-10-03.md)
- **PANEL-044 내 PC 전용 열**: 드라이브 열(이름·종류·전체·여유 · 진입/이탈 시점만 교체 · 타일 용량 바) = Disk 포트 소비 · 시험 +3 → [journal §22](journal/2026-10-03.md)
- **M4 T-51 A 휴지통·클립보드·용량**: 휴지통 3-OS(SHFileOperationW · freedesktop Trash · ~/.Trash) · Windows CF_HDROP 파일 클립보드 · statvfs 용량(Linux/mac) · `edit.delete` 배선 · selfcheck trash · 시험 +4 → [journal §21](journal/2026-10-03.md)
- **M4 T-50 플랫폼 포트**: `platform/` 포트 9종 + `Platform::native/fake` + ADR-0001 · 폴링 감시 자동 재열람 · 외부 열기(Opener) · Windows 드라이브 용량 · selfcheck shell/open/fs 실제 항목 · 시험 +5 → [journal §20](journal/2026-10-03.md)
- **M3 T-43 2차 탭 메뉴·열 폭 동기**: 탭 잠금/고정/복제/분리·부착 + 우클릭 컨텍스트 메뉴(nexa-ctl) + 다른 패널로 이동 + 열 폭 동기 + 세션 잠금/고정 · 시험 +2 · 내 PC 용량 열은 M4 ⚠ → [journal §19](journal/2026-10-03.md)
- **M3 T-44 설정 창·단축키 창**: nexa-sql `prefs_win`/`keys_win` 복사(SQL 미리보기·확장·`Msg` 제거 · i18n 키) · 보조 창 호스트 배선(`app/windows.rs`) · `apply_setting` 한 길 + **적용 누락 감시 시험** · i18n +19×3 · 시나리오 `prefs-open` → [journal §18](journal/2026-10-03.md)
- **T-06 `ndir-check` 러너**: `.scn` 시나리오(격리 홈·샘플 트리·`@ready…assert…quit`·검사식) 5개 PASS · 의존 0 · CI Windows 단계 · 상대 경로 함정 적발 → [journal §17](journal/2026-10-03.md)
- **M3 T-46 기동 명령·패닉 훅**: `@ready/@idle/@after` · `quit:<코드>` · `assert.<대상>:<식>`(실패 = exit 3) · `ui.click:@영역` · 덤프 6(panel/list/tabs/status/menu/layout) · `crash.rs`(crash-<unix>.txt + 다음 기동 안내) · 창 실증 exit 5/3 → [journal §16](journal/2026-10-03.md)
- **M3 T-45 세션**: dir2 `session.cfg` 형식 그대로(`session.rs` · 미사용 키 보존) · 창 생성 전 복원(실패 탭 건너뜀 · 실행 인자 우선) · 디바운스 저장(nexa-conf SaveScheduler 1 s/5 s) · 종료 저장 · 창 2회 실행 실증 → [journal §15](journal/2026-10-03.md)
- **M3 T-43 1차 dir2 패널 구조**: `panel.rs`(패널별 탭 바·네비 4버튼·경로 바·목록 · 탭별 히스토리 · 위로 = 떠난 폴더 선택 · 홈 = 내 PC) + `nav.rs`(dir2 그대로) + 스플리터 드래그/50 % 스냅 + dir2 배치 수치(툴바 28 · 상태 22 · 열 5) · 시험 52 → [journal §14](journal/2026-10-03.md)
- **M3 T-41 창 없는 AppCore**: `layout_for`/`paint_into` 최소 분리 + 배치 골든 1장 + `RecordCtx`/입력/기동 명령 시험 5(창 0 · 0.1 s) · 적발 3(열 넘침·창 없는 layout·플랫폼 단언) → [journal §13](journal/2026-10-03.md)
- **M3 T-40 앱 골격**: nexa-sql 호스트 껍질 9파일 복사 + dir2 아이콘 + `App`/`layout`/이벤트 루프 + `ndir-tree` 파일 목록 + 메뉴 5·툴바 13·명령 한 길 + `NDIR_STARTUP_CMD`/`layout.dump` — **창이 뜨고 폴더를 다닌다**(Windows 실증 · 시험 +38) → [journal §12](journal/2026-10-03.md)
- **M2 T-26·27(nexa-ui 106차)**: `nexa-explorer` — dir2 PathBar·InfoDock·OverlayBars 이식(시험 25) → [journal §11](journal/2026-10-03.md)
- **M2 T-25(nexa-ui 105차)**: `nexa-grid` 크레이트 — dir2 VirtualRows 엔진 이식(테스트 52) + DrawCtx 어댑터 + Invalidations 틱 → [journal §10](journal/2026-10-03.md)
- **M2 T-20~24(nexa-ui 103·104차)**: InputEvent 확장 · RecordCtx · MenuBar/Toolbar/TabBar 보강 · StatusBar 신규 — nexa-ctl 391 · nexa-sql check ✓ → [journal §9](journal/2026-10-03.md)
- **M1 T-17 · M1 완료**: 명령 표 48 + 키맵 엔진 + `key.<id>` 전수 등재(설정 창 "단축키" 페이지) · 충돌 시험이 macOS ⌘Y 충돌 적발 → ⇧⌘Y → [journal §8](journal/2026-10-03.md)
- **M1 T-16**: `ndir-license` — nsql-license 복제(제품 `nexa-dir` · Feature 0 · 시험 8) + 자가 점검 license 5항목 → [journal §7](journal/2026-10-03.md)
- **M1 T-13~15**: `ndir-settings` — nexa-sql 엔진 복사 + dir2 86키 레지스트리(dir2 기본값) + 곁 표 + JSON + dir2 `settings.cfg` 가져오기 · 곁 표 무결성 시험 신설 · i18n 79키 추가 → [journal §6](journal/2026-10-03.md)
- **M1 T-12**: `ndir-i18n` — dir2 `.lang` 3종 + 빌드 시 키/자리표 검사 + 3-OS OS 언어 + 전역 표 · `{1}` 자원 결함 수정 · 테스트 166 → [journal §5](journal/2026-10-03.md)
- **M1 T-10·11**: dir2 코어 5크레이트(`ndir-core/vfs/tree/ops/term`) 전수 이식 — 테스트 156 green · 3-OS clippy ✓ · lint 적응만(Debug·expect) → [journal §4](journal/2026-10-03.md)
- **M0 착수**: 형제 저장소 최신화 + 복원 태그 · 이식 원장 23문서(docs/port) · 규칙 문서(CLAUDE·01·10·15·16·18) · 현황 4층 · 워크스페이스·bin 뼈대·CI 3-OS → [journal](journal/2026-10-03.md)
