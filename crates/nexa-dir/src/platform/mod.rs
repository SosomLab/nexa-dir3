//! 플랫폼 층 — **OS 분기는 이 폴더 안에만**(DR-5 · docs/port/40 SKEL-404 · port/44 CI-103 · ADR-0001).
//!
//! 포트(trait) 9종: [`Shell`](기본 셸 탐지) · [`Pty`] · [`ContextMenuProvider`] · [`Trash`] · [`FileClipboard`] · [`DragSource`] · [`Watcher`] ·
//! [`Opener`] · [`Disk`](드라이브 용량 — PANEL-044 때문에 DR-5 8종에 더함). 기기 ID는 nexa-license 내장.
//! 운영 = [`Platform::native`](`windows.rs`/`macos.rs`/`linux.rs` + 공용 폴백) · 시험 = [`Platform::fake`](`fake.rs` · 기록·주입).
//! 규칙: 미지원·다른 OS = `Err(PlatformError::Unsupported)`/`None` → 호출부가 사유 문구를 한 번 안내(docs/18 §7) · 호출부는 OS를 모른다 ·
//! OS 분기 **판정**은 순수 함수([`pick_shell`] 등 · MC/DC 시험).

// 포트 계약은 T-51~53·M5(터미널)·M6(파일 작업)이 차례로 소비한다 — 그때까지 미사용 경고를 끈다(계약 전체를 한 번에 세우는 것이 DR-5).
#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

/// bplist00 해석(순수 · 3-OS 시험 · 쓰는 곳은 macOS Terminal.app 프로필).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) mod bplist;
pub(crate) mod fake;
#[cfg(all(unix, not(target_os = "macos")))]
mod linux;
#[cfg(target_os = "linux")]
mod linuxwatch;
#[cfg(target_os = "macos")]
mod macclip;
#[cfg(target_os = "macos")]
mod macdrag;
#[cfg(target_os = "macos")]
mod macmenu;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub(crate) mod macql;
#[cfg(target_os = "macos")]
pub(crate) mod mactextdrop;
#[cfg(target_os = "macos")]
mod macwatch;
pub(crate) mod procid;
pub(crate) mod procmem;
pub(crate) mod sysload;
#[cfg(unix)]
mod unixpty;
pub(crate) mod vfiles;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
mod windrag;
#[cfg(windows)]
mod windrop;
#[cfg(windows)]
mod winpty;
#[cfg(windows)]
mod winrecycle;
#[cfg(windows)]
mod winshell;
#[cfg(windows)]
mod wintaskbar;
#[cfg(windows)]
mod wintemplates;
#[cfg(windows)]
mod winvirtual;
#[cfg(windows)]
mod winwatch;
#[cfg(all(unix, not(target_os = "macos")))]
mod xdnd;
// 순수 해석이라 어느 OS에서나 컴파일·시험한다 — 쓰는 곳은 Linux 메뉴 공급자뿐.
#[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
pub(crate) mod xdgapps;

/// OS 자원(셸 메뉴 COM · 폴더 감시 스레드 · PTY · 자가 점검 전체)을 쓰는 **시험 직렬화 뮤텍스** — `cargo test` 병렬 실행에서 두 개가 겹치면
/// 교착했다(10-03 로컬 실증 · 운영은 Platform 1개라 무관). 해당 시험은 첫 줄에서 `let _g = os_test_guard();`.
#[cfg(test)]
pub(crate) static OS_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
pub(crate) fn os_test_guard() -> std::sync::MutexGuard<'static, ()> {
    OS_TEST_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// 창을 띄우지 않는 자식 프로세스(Windows = 콘솔 창 없음 `CREATE_NO_WINDOW` · 그 밖 = 그대로) — `git` 같은 명령줄 도구를
/// 조용히 돌릴 때(탭 상태바 Git 상태 · NEW-005).
pub(crate) fn quiet_command(program: &str) -> std::process::Command {
    #[allow(unused_mut)]
    let mut cmd = std::process::Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

/// 시스템 휴지통 호출 한 건의 판정(macOS `trashItemAtURL` — 순수 · T-135).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TrashOutcome {
    /// 휴지통으로 갔다 — 휴지통 안 경로(모르면 `None` = 복원 기록 없음).
    Trashed(Option<PathBuf>),
    /// 옮겨지지 않았다(원본이 그대로 있다) — 폴백(직접 옮기기)을 시도해도 된다.
    Fallback,
}

/// `api` = 호출 결과(`Ok(결과 경로)` · `Err` = 오류를 돌려줌) · `still_exists` = 호출 뒤 원본이 아직 있는가.
/// 성공인데 결과 경로가 없을 수 있고(Apple 문서) 오류를 돌려주고도 실제로는 옮겨졌을 수 있다 — 어느 쪽이든 **원본이 없으면
/// 옮겨진 것**이다(종전 = 결과 경로가 없으면 실패로 보고 폴백 → 이미 없는 원본을 rename 해 ENOENT · CI macOS 2회).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn trash_outcome(api: Result<Option<PathBuf>, ()>, still_exists: bool) -> TrashOutcome {
    match (api, still_exists) {
        (Ok(Some(t)), _) => TrashOutcome::Trashed(Some(t)),
        (Ok(None) | Err(()), false) => TrashOutcome::Trashed(None),
        (Ok(None) | Err(()), true) => TrashOutcome::Fallback,
    }
}

/// 포트 호출 실패 — `Unsupported`(이 OS/빌드에 구현 없음 · 안내만) · `Failed`(구현이 있으나 실패 · 사유).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PlatformError {
    Unsupported(&'static str),
    Failed(String),
}

impl std::fmt::Display for PlatformError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlatformError::Unsupported(what) => write!(f, "unsupported: {what}"),
            PlatformError::Failed(why) => f.write_str(why),
        }
    }
}

/// 셸 하나(실행 파일 · 인자 · 표시 이름).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ShellSpec {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub label: String,
}

/// 셸 컨텍스트 메뉴 항목(OS 셸이 주는 것 — id · 라벨 · 활성 · verb(가로채기 판정) · 서브메뉴 · 구분자).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ShellMenuItem {
    pub id: String,
    pub label: String,
    pub enabled: bool,
    /// canonical verb(`GetCommandString(GCS_VERBW)` · 없으면 빈 문자열) — cut/copy/paste/delete/rename/copyaspath는 앱이 가로챈다.
    pub verb: String,
    pub children: Vec<ShellMenuItem>,
    pub separator: bool,
    /// 항목 아이콘(셸 확장이 준 비트맵 · dir2 SHELL-011) — 없으면 `None`(아이콘 칸은 메뉴가 하나라도 있으면 전 행에 예약).
    pub icon: Option<ShellIcon>,
}

/// 셸 메뉴 항목 아이콘 — straight RGBA(`w*h*4`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ShellIcon {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

/// 셸 메뉴의 대상(선행 구축 · 재사용 판정의 열쇠 — dir2 `MenuReq::same_menu`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MenuTarget {
    /// 선택 항목들.
    Rows(Vec<PathBuf>),
    /// 선택 항목들 + **확장 동사**(Shift+우클릭 · dir2 SHELL-004 `CMF_EXTENDEDVERBS` — "경로로 복사" · "PowerShell 창 열기" 등
    /// 평소 숨는 항목까지). 캐시 · 구축 · 실행이 평소 메뉴와 따로 간다(대상이 다르다).
    RowsExtended(Vec<PathBuf>),
    /// 폴더 배경.
    Bg(PathBuf),
    /// 폴더 배경 + **확장 동사**(Shift+우클릭 · dir2 win.rs:2875 — "여기에 PowerShell 창 열기" 등 평소 숨는 항목).
    BgExtended(PathBuf),
    /// 우클릭 드래그로 놓은 자리(놓은 폴더 + 끌고 온 것들) — 셸 DragDropHandlers(7-Zip 등) 항목(10-18). 기본 동사(복사·이동·바로 가기)는 앱 자체.
    Drop { dest: PathBuf, paths: Vec<PathBuf> },
}

/// 터미널에서 수식키 없는 Ctrl+V가 **붙여넣기**인가 — Windows(dir2 · Windows Terminal 관례)만. 다른 OS의 터미널에서 Ctrl+V는
/// "다음 글자를 그대로"(0x16)라 셸로 보낸다(붙여넣기 = Ctrl+Shift+V · ⌘V).
pub(crate) fn term_ctrl_v_pastes() -> bool {
    cfg!(windows)
}

/// 셸 메뉴 비동기 통지(`ContextMenuProvider::poll`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MenuEvent {
    /// 구축 끝 — 항목 목록(실패 = 빈 목록).
    Items {
        target: MenuTarget,
        items: Vec<ShellMenuItem>,
    },
    /// 실행 끝 — 배경 메뉴가 항목을 정확히 1개 만들었으면 그 경로.
    Invoked {
        target: MenuTarget,
        result: Result<Option<PathBuf>, String>,
    },
}

/// PTY 세션(M5 터미널이 쓴다) — 읽기/쓰기/크기/종료.
pub(crate) trait PtySession {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<()>;
    /// 읽을 것이 없으면 `Ok(0)`(비차단).
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize>;
    fn resize(&mut self, cols: u16, rows: u16) -> std::io::Result<()>;
    fn kill(&mut self);
    /// 프로세스가 아직 살아 있는가(종료 감지 → 안내 · 재시작). 기본 = 항상 참(가짜).
    fn alive(&self) -> bool {
        true
    }
    /// 셸 프로세스 id(T-93 셸 자식 프로세스 메모리 · 메모리 창) — 모르면 `None`(가짜).
    fn pid(&self) -> Option<u32> {
        None
    }
}

/// 기본 셸 탐지(Windows `pwsh` → `powershell` → `cmd` · Unix `$SHELL` → `/bin/sh`).
pub(crate) trait Shell {
    fn candidates(&self) -> Vec<ShellSpec>;
    fn default_shell(&self) -> Option<ShellSpec> {
        self.candidates().into_iter().next()
    }
}

pub(crate) trait Pty {
    fn spawn(
        &self,
        shell: &ShellSpec,
        cwd: &Path,
        cols: u16,
        rows: u16,
    ) -> Result<Box<dyn PtySession>, PlatformError>;
}

pub(crate) trait ContextMenuProvider {
    /// 메뉴 소유 창(셸 확장의 대화상자 부모) — 창이 생기면 호스트가 한 번 알린다. 기본 = 무시.
    fn set_owner(&self, _hwnd: isize) {}
    fn items(&self, paths: &[PathBuf]) -> Result<Vec<ShellMenuItem>, PlatformError>;
    fn invoke(&self, id: &str, paths: &[PathBuf]) -> Result<(), PlatformError>;
    /// 폴더 **배경** 메뉴(dir2 SHELL-009 · 보기·새로 만들기·붙여넣기·속성). 기본 = 없음(자체 항목만).
    fn bg_items(&self, _dir: &Path) -> Result<Vec<ShellMenuItem>, PlatformError> {
        Ok(Vec::new())
    }
    /// 배경 항목 실행 — 셸이 그 폴더에 항목을 **정확히 1개** 만들었으면(새로 만들기) 그 경로(호스트가 선택 + 이름 바꾸기).
    fn invoke_bg(&self, id: &str, _dir: &Path) -> Result<Option<PathBuf>, PlatformError> {
        Err(PlatformError::Failed(format!(
            "not a background item: {id}"
        )))
    }

    // ── 비차단 경로(dir2 X-61 "우클릭 가속" · SHELL-014/015) — 기본 구현 = 동기 경로 그대로(가짜 · 다른 OS) ──

    /// **선행 구축**: 선택이 머물면 호스트가 미리 시킨다(비차단 · 결과는 구현 쪽 캐시). 기본 = 아무것도 안 함.
    fn prepare(&self, _target: &MenuTarget) {}
    /// **유휴 해제**(T-179 J-b): 들고 있는 네이티브 메뉴 객체(COM · HMENU)를 놓는다 — 항목 캐시는 남겨 다음 우클릭은 즉시 뜨고,
    /// 실행 때만 다시 구축한다. 기본 = 아무것도 안 함.
    fn release(&self) {}
    /// **비차단 조회**: `Some` = 지금 줄 수 있음 · `None` = 구축 중(끝나면 `poll`이 `Items`를 준다 — 호스트는 자체 항목만 먼저 띄운다).
    /// 기본 = 동기 `items`/`bg_items`.
    fn try_items(&self, target: &MenuTarget) -> Option<Vec<ShellMenuItem>> {
        Some(
            match target {
                MenuTarget::Rows(paths) | MenuTarget::RowsExtended(paths) => self.items(paths),
                MenuTarget::Bg(dir) | MenuTarget::BgExtended(dir) => self.bg_items(dir),
                MenuTarget::Drop { dest, paths } => Ok(self.drop_items(dest, paths)),
            }
            .unwrap_or_default(),
        )
    }
    /// **비차단 실행**: true = 접수(결과는 `poll`의 `Invoked`) · false = 미지원(호출자가 동기 `invoke`/`invoke_bg`). 기본 = false.
    fn invoke_async(&self, _id: &str, _target: &MenuTarget) -> bool {
        false
    }
    /// 비동기 통지 1건(없으면 `None`). 호스트가 틱에서 비울 때까지 부른다.
    fn poll(&self) -> Option<MenuEvent> {
        None
    }
    /// 이 포트가 "압축" 항목(`xdg.compress`)을 **외부 아카이버**로 처리할 수 있는가. false(기본)면 호스트가 내장 zip 쓰기로
    /// 처리한다(DR-31 ⑳ⓑ · 10-25). Windows/macOS는 셸 메뉴가 자체 항목을 내므로 해당 없음.
    fn has_external_archiver(&self) -> bool {
        false
    }
    /// 준비분 폐기(폴더 내용이 바뀜). 기본 = 무시.
    fn invalidate(&self) {}
    /// 진행 중인 구축/실행이 있는가(호스트가 틱을 유지). 기본 = 없음.
    fn busy(&self) -> bool {
        false
    }
    /// 자체 드롭 메뉴(셸 위임이 없는 OS)에 OS가 덧붙이는 항목(Linux = 노틸러스 스크립트 ▸ …) — 실행은 [`Self::invoke_drop`] · 기준 폴더 = 놓은 폴더.
    fn drop_items(&self, _dest: &Path, _paths: &[PathBuf]) -> Vec<ShellMenuItem> {
        Vec::new()
    }
    /// [`Self::drop_items`] 항목 실행 — `dest` = 놓은 폴더(작업 폴더) · `paths` = 끌고 온 것들.
    fn invoke_drop(
        &self,
        _id: &str,
        _dest: &Path,
        _paths: &[PathBuf],
    ) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported("drop item"))
    }
}

/// 자체 드롭 메뉴가 실행한 것(안내용 · 10-18): 링크/바로 가기 · OS 항목(DragDropHandlers = 7-Zip 등). 복사·이동은 앱 전송 엔진(진행 창)이 안내한다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DropVerb {
    Link,
    Other,
}

/// 드롭 메뉴 "여기에 링크/바로 가기 만들기"(10-18): Windows = `.lnk`(IShellLink) · Unix = 심링크 · 그 밖 = 미지원.
pub(crate) fn links_supported() -> bool {
    cfg!(any(windows, unix))
}

/// 링크 하나 만들기 → 만든 경로(Windows `<이름>.lnk` · Unix 같은 이름 심링크).
pub(crate) fn create_link(target: &Path, dest_dir: &Path) -> Result<PathBuf, String> {
    let name = target.file_name().ok_or_else(|| "no name".to_string())?;
    #[cfg(windows)]
    {
        let lnk = dest_dir.join(format!("{}.lnk", name.to_string_lossy()));
        windows::create_shortcut(target, &lnk)?;
        Ok(lnk)
    }
    #[cfg(unix)]
    {
        let to = dest_dir.join(name);
        std::os::unix::fs::symlink(target, &to).map_err(|e| format!("{}: {e}", to.display()))?;
        Ok(to)
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = (name, dest_dir);
        Err("links are not supported on this OS".into())
    }
}

/// 휴지통 워커 결과 채널(`Trash::trash_async`).
pub(crate) type TrashRx = std::sync::mpsc::Receiver<Result<usize, PlatformError>>;

pub(crate) trait Trash {
    /// 휴지통으로 — 옮긴 개수.
    fn trash(&self, paths: &[PathBuf]) -> Result<usize, PlatformError>;
    /// 휴지통 작업을 **워커**에서(10-18 체감 점검 · 큰 트리·다른 볼륨 삭제가 UI를 멈추지 않게) — 결과 채널. 기본 = `None`(호출부가 동기로).
    fn trash_async(&self, _paths: Vec<PathBuf>) -> Option<TrashRx> {
        None
    }
    /// 휴지통에서 **원래 경로**로 복원(삭제 undo · dir2 SHELL-049) — 복원한 개수(없으면 0). 기본 = 미지원.
    fn restore(&self, _original: &[PathBuf]) -> Result<usize, PlatformError> {
        Err(PlatformError::Unsupported("trash.restore"))
    }
    /// **삭제 전 잠금 확인**(dir2 WINB-024 `probe_locked`): 다른 프로그램이 쓰고 있어 지금 지울 수 없는 항목들. 폴더는 자신만 본다
    /// (하위 항목은 보지 않는다). 기본 = 없음(검사하지 않는 OS · 파일을 열어 둔 채 지울 수 있는 Unix).
    fn probe_locked(&self, _paths: &[PathBuf]) -> Vec<PathBuf> {
        Vec::new()
    }
    /// **삭제 뒤에도 남아 있는 항목**(dir2 X-35 `on_delete_message`: 셸 일괄 삭제의 반환값으로는 항목별 성패를 알 수 없어
    /// "아직 있는가"가 판정 원천이다) — 호출부가 이것으로 성공/실패를 가른다. 기본 = 파일 시스템 조회.
    fn remaining(&self, paths: &[PathBuf]) -> Vec<PathBuf> {
        paths
            .iter()
            .filter(|p| p.symlink_metadata().is_ok())
            .cloned()
            .collect()
    }
}

pub(crate) trait FileClipboard {
    /// (경로 목록, 잘라내기 여부) · 없으면 `None`.
    fn read_files(&self) -> Option<(Vec<PathBuf>, bool)>;
    fn write_files(&self, paths: &[PathBuf], cut: bool) -> Result<(), PlatformError>;
}

pub(crate) trait DragSource {
    /// OS 드래그 시작(끝날 때까지 막힘) — 결과 = 옮김/복사/취소. `image` = 포인터를 따라다닐 드래그 그림(앱이 그린 이름 상자 ·
    /// Windows = 셸 `IDragSourceHelper` 10-18 · 없으면 OS 기본 커서만).
    fn begin_drag(
        &self,
        paths: &[PathBuf],
        image: Option<DragImage>,
        // 오른쪽 버튼 드래그(탐색기 꼴 · 그 버튼을 뗄 때 놓는다 · 대상이 복사/이동 메뉴를 연다 · 10-18).
        right: bool,
    ) -> Result<DragOutcome, PlatformError>;
    /// 이 OS에 **외부로 내보내는** 드래그가 있는가 — 없으면(Linux · macOS · T-147) 호스트가 **창 안 드래그**(패널 ↔ 패널 · 폴더 행 ·
    /// 탭 머묾)를 포인터만으로 흉내 낸다(`App::dnd_internal_*`). 기본 = 있음.
    fn supports_os_drag(&self) -> bool {
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DragOutcome {
    Cancelled,
    Copied,
    Moved,
}

/// 폴더 변경 감시 — `watch`로 대상 집합을 바꾸고 `poll`로 바뀐 폴더를 거둔다(자체 스레드·타이머 없음 · 호스트 틱이 부른다).
pub(crate) trait Watcher {
    fn watch(&mut self, dirs: &[PathBuf]);
    fn poll(&mut self) -> Vec<PathBuf>;
    /// 호스트가 `poll`을 부르는 간격(ms) — 폴링 프로브 1000 · OS 통지 250(디바운스 역할).
    fn poll_interval_ms(&self) -> u64 {
        1000
    }
}

pub(crate) trait Opener {
    /// 연결 프로그램으로 열기.
    fn open(&self, path: &Path) -> Result<(), PlatformError>;
    /// 파일 관리자에서 보기(선택 상태).
    fn reveal(&self, path: &Path) -> Result<(), PlatformError>;
    /// Quick Look(10-18): 선택한 파일들을 OS 훑어보기로 연다 — macOS `qlmanage -p` · Linux GNOME Sushi(`sushi`) · 없는 OS/환경 = Unsupported(호출부가
    /// 앱 미리보기 창으로). 돌려주는 값 = 자식 프로세스(호출부가 토글로 닫는다 = kill).
    fn quick_look(&self, _paths: &[PathBuf]) -> Result<std::process::Child, PlatformError> {
        Err(PlatformError::Unsupported("quick look"))
    }
    /// OS 기본 뷰어로 열기(10-18 · macOS = Preview.app `open -a Preview` — 도크 미리보기 메뉴 "Preview에서 열기"). 없는 OS = Unsupported.
    fn open_in_viewer(&self, _path: &Path) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported("viewer"))
    }
    /// 앱으로 열기(T-114 잔여 · 10-31 — `.app` 행 위 드롭): macOS `open -a <앱> <항목…>` 한 번(비차단 · 뒤늦은 실패 통지). 없는 OS = Unsupported.
    fn open_with(&self, _app: &Path, _paths: &[PathBuf]) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported("open with"))
    }
    /// 그 앱이 이 항목들을 **모두** 받는가(macOS LaunchServices `URLsForApplicationsToOpenURL` — Finder가 드롭 때 아이콘을 강조하는 규칙).
    /// 모르는 OS/환경 = None(호출부 = 드롭을 종전대로 부모 폴더에).
    fn app_accepts(&self, _app: &Path, _paths: &[PathBuf]) -> Option<bool> {
        None
    }
    /// 뷰어가 있는가(메뉴 표시 판정).
    fn viewer_available(&self) -> bool {
        false
    }
    /// 바로 가기 파일(Windows `.lnk`)이 가리키는 대상 경로 — 해석할 수 없거나 이 OS에 그런 파일이 없으면 `None`(GAP-007 ·
    /// 호출부는 대상이 폴더일 때 앱 안에서 이동하고, 아니면 [`Self::open`]으로 연다).
    fn link_target(&self, _path: &Path) -> Option<PathBuf> {
        None
    }
    /// **`shell:` 특수 폴더 별칭** → 실제 폴더 경로(dir2 shellpath.rs — 탐색기와 같은 이름: `shell:startup` · `shell:downloads` ·
    /// `shell:sendto` · `shell:::{GUID}`). 모르는 이름 · 파일 시스템 경로가 없는 가상 폴더 · 이 스킴이 없는 OS = `None`
    /// (호출부는 원문 그대로 열어 보고 "열기 실패 = 자리 유지"로 처리한다).
    fn resolve_alias(&self, _input: &str) -> Option<PathBuf> {
        None
    }
}

/// 드라이브 용량 묶음 `(루트, (전체, 여유))` — `Disk::space_async`의 채널 항목.
pub(crate) type DriveSpaces = Vec<(String, (u64, u64))>;

pub(crate) trait Disk {
    /// (전체, 여유) 바이트 · 모르면 `None`.
    fn space(&self, root: &Path) -> Option<(u64, u64)>;
    /// 여러 루트의 용량을 재어 채널로(10-18 체감 점검 · 내 PC: 끊긴 네트워크 드라이브는 조회가 몇 초 멈춘다 → Windows는 워커 스레드).
    /// 기본 = 지금 동기로 재서 바로 보낸다(가짜 · 미지원 OS).
    fn space_async(&self, roots: Vec<String>) -> std::sync::mpsc::Receiver<DriveSpaces> {
        let (tx, rx) = std::sync::mpsc::channel();
        let v: DriveSpaces = roots
            .into_iter()
            .filter_map(|n| self.space(Path::new(&n)).map(|s| (n, s)))
            .collect();
        let _ = tx.send(v);
        rx
    }
    /// **볼륨 구성 지문** — 드라이브/볼륨이 붙거나 떨어지면 값이 바뀐다(dir2 WINC-061 `WM_DEVICECHANGE` 대응: "내 PC"를 보는 패널이
    /// 이 값이 바뀌면 다시 읽는다). 디스크 I/O 없이 싸게(Windows = `GetLogicalDrives` 비트맵 · Unix = 마운트 목록).
    /// 0 = 모름(다시 읽지 않는다).
    fn volumes_stamp(&self) -> u64 {
        0
    }
    /// **디스크 할당 크기**(dir2 SHELL-081 — 탐색기 속성의 "디스크 할당 크기"): 파일이 실제로 차지하는 바이트(압축 · 스파스 반영)를
    /// 클러스터 단위로 올린 값. 모르면 · 물으면 안 되는 경우(네트워크 경로 = 왕복이 UI를 멈춘다 · 클라우드 온라인 전용 파일 ·
    /// 폴더)는 `None` → 호출부가 그 줄을 생략한다.
    fn size_on_disk(&self, _path: &Path) -> Option<u64> {
        None
    }
    /// [`Disk::size_on_disk`]를 **다른 스레드에서** 부를 수 있는 함수(T-189 ③ 정보 도크 워커) — 상태 없는 OS 구현만 `Some`.
    /// `None`(기본 · 가짜) = 호출부가 UI 스레드에서 `size_on_disk`를 부른다(종전).
    fn size_on_disk_fn(&self) -> Option<fn(&Path) -> Option<u64>> {
        None
    }
}

// ───────────────────────── 드롭 수신(자체 수신부 — Windows `windrop` · 다른 OS는 winit 기본 수신 + 포인터 조회)

/// 끌려온 것이 창 위에서 겪는 일 — 좌표는 **창 안**(내용 영역) 기준.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DropEvent {
    Enter {
        paths: Vec<PathBuf>,
        at: (i32, i32),
        ctrl: bool,
        shift: bool,
    },
    Over {
        at: (i32, i32),
        ctrl: bool,
        shift: bool,
    },
    Leave,
    Drop {
        paths: Vec<PathBuf>,
        at: (i32, i32),
        ctrl: bool,
        shift: bool,
        /// 오른쪽 버튼으로 놓았다(탐색기 꼴 · 호스트가 그 자리에 복사/이동/취소 메뉴를 연다 · 10-18).
        menu: bool,
    },
    /// 글자 드롭(T-147 ① Windows · 11-03): 파일(CF_HDROP)이 없고 CF_UNICODETEXT/CF_TEXT만 있을 때 — 놓는 순간 한 번(들어옴/위에 있음은
    /// 효과 "복사"만 답하고 사건을 내지 않는다). 호스트는 `App::apply_text_drop`(경로면 이동/선택 · 글이면 터미널 입력)으로 처리.
    Text {
        text: String,
        at: (i32, i32),
    },
    /// 우리 스테이징에 **이미 확보된** 항목(T-147 ② · 11-03): 가상 파일(Outlook 첨부 · zip 안)을 `Drop` 반환 전에 추출했거나, 지연 렌더링
    /// 소스(7-Zip)의 휘발 사본을 rename으로 확보했다 → 호스트는 **이동**으로 대상에 옮긴다(스테이징 자연 소거). 거부되면 `restore`의
    /// (스테이징, 원경로)는 원위치로, 나머지(추출물)는 지운다.
    Staged {
        paths: Vec<PathBuf>,
        at: (i32, i32),
        restore: Vec<(PathBuf, PathBuf)>,
    },
}

/// 포인터가 어느 패널 요약 위에 있는가(글자 · 가상 파일처럼 경로 판정이 없는 소스의 "복사" 효과용).
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn zone_hit(zones: &[DropZone], at: (i32, i32)) -> bool {
    zones.iter().any(|z| {
        let (x, y, w, h) = z.rect;
        at.0 >= x && at.0 < x + w && at.1 >= y && at.1 < y + h
    })
}

/// 놓았을 때 일어날 일(= 커서 모양): 불가 · 복사 · 이동.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum DropChoice {
    #[default]
    None,
    Copy,
    Move,
}

/// 복사/이동 규칙(순수 · 탐색기 관례 · dir2 `op_for`): **복사 키 = 복사 · 이동 키 = 이동 · 그 밖 = 같은 볼륨이면 이동 / 다르면 복사**.
/// 인자는 OS 매핑을 거친 키([`drag_mods`] — Windows/Linux Ctrl·Shift · macOS Option·Cmd). 복사 키가 이동 키보다 먼저다(둘 다 = 복사 —
/// dir2 계승 · 탐색기의 "바로 가기 만들기"는 없다).
pub(crate) fn drop_choice(ctrl: bool, shift: bool, same_volume: bool) -> DropChoice {
    if ctrl {
        DropChoice::Copy
    } else if shift || same_volume {
        DropChoice::Move
    } else {
        DropChoice::Copy
    }
}

/// 패널 한 칸의 요약(창 안 사각형 + 그 패널의 현재 폴더) — 다른 프로그램의 드래그에 **즉시** 효과를 답하려고 수신부가 본다
/// (정확한 대상 · 금지 판정은 앱이 사건을 거둘 때 다시 한다).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DropZone {
    pub rect: (i32, i32, i32, i32),
    pub root: PathBuf,
}

/// 수신부와 앱이 나눠 쓰는 상태: 쌓인 사건 · 패널 요약 · 지금 끌려오는 경로.
#[derive(Debug, Default)]
pub(crate) struct DropShared {
    pub events: Vec<DropEvent>,
    pub zones: Vec<DropZone>,
    pub dragging: Vec<PathBuf>,
}

thread_local! {
    /// 드래그 중 볼륨 판정 메모(마지막 쌍 1개 · GAP-031 뒤 Unix `same_volume`은 stat을 부른다 — 포인터 이동마다 같은 쌍을 다시 묻지 않게).
    static VOLUME_MEMO: RefCell<Option<(PathBuf, PathBuf, bool)>> = const { RefCell::new(None) };
}

/// 드래그 효과 판정용 [`ndir_ops::same_volume`](같은 (원본, 대상) 쌍이면 메모 · 쌍이 바뀔 때만 다시 판정) — 느린 마운트 위에서 포인터 이동마다
/// stat이 돌지 않게(11-01 협업 지적). 새 쌍의 첫 판정은 여전히 stat(응답 없는 마운트 = 실기).
pub(crate) fn same_volume_memo(a: &Path, b: &Path) -> bool {
    VOLUME_MEMO.with(|m| {
        if let Some((pa, pb, r)) = m.borrow().as_ref() {
            if pa == a && pb == b {
                return *r;
            }
        }
        let r = ndir_ops::same_volume(a, b);
        *m.borrow_mut() = Some((a.to_path_buf(), b.to_path_buf(), r));
        r
    })
}

/// 요약만으로 정하는 효과: 포인터가 어느 패널 위에도 없으면 불가 · 끌려오는 것이 그 폴더 자신이거나 그 폴더를 품으면 불가 ·
/// 아니면 [`drop_choice`](볼륨 판정은 [`same_volume_memo`]).
pub(crate) fn zone_choice(
    zones: &[DropZone],
    dragging: &[PathBuf],
    at: (i32, i32),
    ctrl: bool,
    shift: bool,
) -> DropChoice {
    let Some(zone) = zones.iter().find(|z| {
        let (x, y, w, h) = z.rect;
        at.0 >= x && at.0 < x + w && at.1 >= y && at.1 < y + h
    }) else {
        return DropChoice::None;
    };
    let Some(first) = dragging.first() else {
        return DropChoice::None;
    };
    if dragging
        .iter()
        .any(|s| s == &zone.root || ndir_ops::is_same_or_sub(s, &zone.root))
    {
        return DropChoice::None;
    }
    drop_choice(ctrl, shift, same_volume_memo(first, &zone.root))
}

/// 실시간 수신기 — 우리 창에서 시작한 드래그가 도는 동안 앱이 걸어 둔다(사건을 그 자리에서 처리하고 효과를 답한다).
pub(crate) type DropSink = Box<dyn FnMut(&DropEvent) -> DropChoice>;

thread_local! {
    static LIVE_SINK: RefCell<Option<DropSink>> = const { RefCell::new(None) };
}

/// `f`가 도는 동안 실시간 수신기를 걸어 둔다(끝나면 걷는다) — `f` = OS 드래그 호출.
pub(crate) fn with_live_drop_sink<R>(sink: DropSink, f: impl FnOnce() -> R) -> R {
    LIVE_SINK.with(|s| *s.borrow_mut() = Some(sink));
    let out = f();
    LIVE_SINK.with(|s| *s.borrow_mut() = None);
    out
}

/// 실시간 수신기가 걸려 있으면 사건을 그리로 넣고 판정을 돌려준다(없으면 `None`). 수신기를 잠시 꺼내 부른다(부르는 동안
/// thread_local을 빌려 두지 않는다 — 수신기 안에서 다시 들어와도 안전). Windows OLE 수신부(`windrop`)와 X11 발신부가 자기 창
/// 위를 지날 때(`xdnd`) 쓴다.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn live_drop(ev: &DropEvent) -> Option<DropChoice> {
    let mut sink = LIVE_SINK.with(|s| s.borrow_mut().take())?;
    let choice = sink(ev);
    LIVE_SINK.with(|s| {
        let mut slot = s.borrow_mut();
        if slot.is_none() {
            *slot = Some(sink);
        }
    });
    Some(choice)
}

/// 수신부가 만든 사건의 갈 곳: 실시간 수신기가 걸려 있으면 그리로(앱이 바로 처리) · 아니면 큐에 쌓고 요약으로 효과를 정한다.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn drop_dispatch(shared: &Rc<RefCell<DropShared>>, ev: DropEvent) -> DropChoice {
    if let Some(choice) = live_drop(&ev) {
        return choice;
    }
    let mut sh = shared.borrow_mut();
    let choice = match &ev {
        DropEvent::Enter {
            paths,
            at,
            ctrl,
            shift,
        } => {
            sh.dragging.clone_from(paths);
            zone_choice(&sh.zones, &sh.dragging, *at, *ctrl, *shift)
        }
        DropEvent::Over { at, ctrl, shift } => {
            zone_choice(&sh.zones, &sh.dragging, *at, *ctrl, *shift)
        }
        DropEvent::Leave => {
            sh.dragging.clear();
            DropChoice::None
        }
        DropEvent::Drop {
            paths,
            at,
            ctrl,
            shift,
            ..
        } => {
            let c = zone_choice(&sh.zones, paths, *at, *ctrl, *shift);
            sh.dragging.clear();
            c
        }
        // 글자 · 확보된 항목 = 볼륨·자기/하위 판정이 없다 → 늘 복사(dir2 SHELL-062 가상 소스와 같은 규칙) · 적용은 앱이 다음 틱에.
        DropEvent::Text { .. } | DropEvent::Staged { .. } => DropChoice::Copy,
    };
    sh.events.push(ev);
    choice
}

/// 발신 드래그가 경로 글자(CF_UNICODETEXT)도 내는가(T-147 ① · 설정 `dnd.offer_text` HIDDEN · 기본 켬 — Windows Terminal 등 글자만 받는
/// 대상에 경로를 떨어뜨릴 수 있다 · 파일을 먼저 보는 대상은 CF_HDROP을 고른다). 앱이 설정에서 넣는다 · `windrag`가 읽는다.
static DRAG_OFFERS_TEXT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

pub(crate) fn set_drag_offers_text(on: bool) {
    DRAG_OFFERS_TEXT.store(on, std::sync::atomic::Ordering::Relaxed);
}

#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn drag_offers_text() -> bool {
    DRAG_OFFERS_TEXT.load(std::sync::atomic::Ordering::Relaxed)
}

/// 메인 창에 자체 드롭 수신부를 단다 — Windows만(창은 `with_drag_and_drop(false)`로 만들어져 있어야 한다). 다른 OS · 실패 =
/// `None`(winit 기본 수신 경로를 쓴다).
pub(crate) fn register_drop_target(
    window: &winit::window::Window,
) -> Option<Rc<RefCell<DropShared>>> {
    #[cfg(windows)]
    {
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        match window.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(h) => windrop::register(h.hwnd.get()),
            _ => None,
        }
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        None
    }
}

/// 부모 프로세스의 콘솔에 붙는다 — Windows의 **창 프로그램**(콘솔 없음)이 터미널에서 실행됐을 때 `--version` · `--selfcheck` 같은
/// 출력이 그 터미널에 보이게(nexa-clip `console::attach_parent`와 같다). 부모에 콘솔이 없으면(탐색기 · 바로 가기) 조용히 실패한다 —
/// 그게 "콘솔 창이 뜨지 않는" 정상 경로다. 부모가 표준 출력/오류 핸들(파이프 · 파일)을 넘겼으면 **붙지 않고 그 핸들을 그대로 쓴다**
/// (붙으면 핸들이 콘솔로 바뀌어 `$v = & exe --version` 같은 캡처가 비게 된다 — T-160 2차 release 스모크). 다른 OS = 아무것도 안 함.
pub(crate) fn attach_parent_console() {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn AttachConsole(pid: u32) -> i32;
            fn GetStdHandle(which: u32) -> *mut std::ffi::c_void;
        }
        const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
        const STD_ERROR_HANDLE: u32 = -12i32 as u32;
        let given = |h: *mut std::ffi::c_void| !h.is_null() && h as isize != -1;
        // SAFETY: 인자 하나짜리 단순 호출들 — 실패는 무시한다.
        unsafe {
            if given(GetStdHandle(STD_OUTPUT_HANDLE)) || given(GetStdHandle(STD_ERROR_HANDLE)) {
                return;
            }
            AttachConsole(u32::MAX);
        }
    }
}

/// 터미널 셸에 **물려주지 않을** 환경 변수(순수 · T-107 · 사용자 10-06 "터미널 색이 사라졌다"): 앱을 띄운 쪽(AI 에이전트 ·
/// CI)의 `NO_COLOR` · `CLAUDECODE` · `CLAUDE_*`가 PTY 셸(PowerShell · PSReadLine · ls)까지 내려가 색을 끈다. 사용자 셸은 사용자
/// 환경 그대로여야 한다.
pub(crate) fn pty_env_blocked(name: &str) -> bool {
    name == "NO_COLOR" || name == "CLAUDECODE" || name.starts_with("CLAUDE_")
}

/// 지금 프로세스 환경에서 차단 변수를 뺀 목록(이름 · 값) — PTY 생성 때 환경 블록/unsetenv의 원천.
pub(crate) fn pty_env() -> Vec<(std::ffi::OsString, std::ffi::OsString)> {
    std::env::vars_os()
        .filter(|(k, _)| !k.to_str().is_some_and(pty_env_blocked))
        .collect()
}

/// 작업 집합을 운영체제에 돌려준다(유휴 트림 · dir2 M2-8 `trim_resident` 계승 · T-179 A). Windows =
/// `SetProcessWorkingSetSize(-1, -1)`(미사용 페이지를 대기 목록으로 — 작업 관리자의 "메모리"가 곧바로 준다 · 되돌아올 때
/// 소프트 페이지 폴트 비용) · 다른 OS = 아무것도 안 함(힙 반납은 `procmem::trim`이 한다).
pub(crate) fn trim_working_set() {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentProcess() -> *mut std::ffi::c_void;
            fn SetProcessWorkingSetSize(
                process: *mut std::ffi::c_void,
                min: usize,
                max: usize,
            ) -> i32;
        }
        // SAFETY: 의사 핸들에 문서화된 호출 — 실패는 반환값으로만 알려지고 부작용이 없다.
        unsafe {
            SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
        }
    }
}

/// 지금 스레드의 우선순위를 낮춘다(긴 계산 워커 — 체크섬 · 사용자 10-06 "해시가 프로세스를 잡아먹는다"). Windows =
/// `THREAD_PRIORITY_BELOW_NORMAL` · 다른 OS = 아무것도 안 함(nice는 프로세스 단위라 건드리지 않는다).
pub(crate) fn lower_thread_priority() {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentThread() -> *mut std::ffi::c_void;
            fn SetThreadPriority(thread: *mut std::ffi::c_void, priority: i32) -> i32;
        }
        const THREAD_PRIORITY_BELOW_NORMAL: i32 = -1;
        // SAFETY: 의사 핸들에 단순 호출 — 실패는 무시한다.
        unsafe {
            SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
        }
    }
}

/// 지금의 포인터 자리(화면 좌표)와 수식키 — **다른 프로그램에서 끌어오는 동안**의 상태를 묻는다(T-147 수신 보강).
/// winit은 OS 드래그 중에는 포인터 이동 · 수식키 사건을 주지 않고 `HoveredFile`/`DroppedFile`에도 자리가 없다 →
/// 놓는 자리 · 복사/이동 판정을 위해 직접 읽는다. 읽을 수 없는 OS = `None`(호출부는 마지막으로 본 값으로 간다).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PointerState {
    pub x: i32,
    pub y: i32,
    /// **복사 키**가 눌려 있다(OS 매핑 뒤 — Windows/Linux Ctrl · macOS Option · [`drag_mods`]). 이름은 Windows 유래.
    pub ctrl: bool,
    /// **이동 키**가 눌려 있다(Windows/Linux Shift · macOS Cmd).
    pub shift: bool,
}

/// [`PointerState`] 조회(화면 좌표 · 물리 px) — Windows = `GetCursorPos` + `GetAsyncKeyState` · Linux = X11 `QueryPointer`(XWayland
/// 포함 · `xdnd::pointer_state` · 10-10: 종전 `None`이라 외부 드롭이 폴더 행이 아니라 패널 폴더로 갔다) · macOS = CoreGraphics
/// `CGEventGetLocation` × 주 화면 배율 + `CGEventSourceFlagsState`(`macos::pointer_state` · 10-31 · 종전 `None` = Finder에서 끌어올 때
/// 자리·수식키가 마지막 값에 머물던 결함).
pub(crate) fn pointer_state() -> Option<PointerState> {
    #[cfg(windows)]
    {
        windows::pointer_state()
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        xdnd::pointer_state()
    }
    #[cfg(target_os = "macos")]
    {
        macos::pointer_state()
    }
}

/// 드래그 수식키 → **(복사 키, 이동 키)**(순수 · DR-29 "받는 쪽 OS 규칙" · T-153 10-31 사용자 추천안 채택): Windows/Linux = (Ctrl, Shift) ·
/// macOS = Finder 규칙 **(Option, Cmd)** — Shift는 무의미 · Option+Cmd(별칭)는 1차에서 복사로. `primary` = Windows/Linux Ctrl ·
/// macOS Cmd(앱의 `primary` 필드 규약). 종전 macOS는 Cmd = 복사 · Shift = 이동이라 Finder 습관(Option = 복사)이 **이동**이 됐다.
pub(crate) fn drag_mods(primary: bool, shift: bool, alt: bool) -> (bool, bool) {
    if cfg!(target_os = "macos") {
        (alt, primary)
    } else {
        (primary, shift)
    }
}

/// 시험 자동화용 XDND 주입(Linux X11 · `xdnd.drop` 기동 명령): 다른 연결이 **프로토콜만으로** 소스가 되어 우리 창에 놓는다.
#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) use xdnd::inject_drop as xdnd_inject_drop;

/// Linux X11 **비모달 XDND 발신 세션**(`xdnd::Session` · T-147 10-10): 창 안 드래그가 받는 포인터 사건 위에 XDND 메시지를 얹고 틱으로
/// 응답을 거둔다. 다른 OS = 빈 자리(늘 `None`).
/// 끄는 동안 포인터를 따라다니는 드래그 이미지(앱이 그린 0x00RRGGBB 픽셀 · 행 우선) — 10-10 사용자 "끄는 과정이 눈에 안 보임".
pub(crate) struct DragImage {
    pub w: u16,
    pub h: u16,
    pub pixels: Vec<u32>,
}

#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) type XdndSession = xdnd::Session;
#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) fn xdnd_start(
    paths: &[PathBuf],
    own: Option<u32>,
    image: Option<DragImage>,
    ask: bool,
) -> Option<XdndSession> {
    match xdnd::Session::start(paths, own, image, ask) {
        Ok(s) => Some(s),
        Err(e) => {
            eprintln!("nexa-dir: {e}");
            None
        }
    }
}
/// 세션이 살아 있는 동안 호스트 틱 간격(ms).
#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) const XDND_TICK_MS: u64 = xdnd::TICK_MS;
/// 시험 자동화 가짜 XDND 대상 창(기동 명령 `xdnd.target` · Linux X11).
#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) use xdnd::fake_target as xdnd_fake_target;

/// 주입 드롭(`xdnd.drop`)의 창 기준 좌표 — 합성 모드에서 이벤트 루프가 포인터 대신 쓴다(다른 OS = `None`).
pub(crate) fn xdnd_inject_local() -> Option<(i32, i32)> {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        xdnd::inject_local()
    }
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    {
        None
    }
}

/// 주입 드롭의 창 기준 좌표 적기/지우기(Linux X11 · 다른 OS = 무시).
pub(crate) fn xdnd_set_inject_local(at: Option<(i32, i32)>) {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        xdnd::set_inject_local(at);
    }
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    {
        let _ = at;
    }
}

/// 합성 포인터 모드(시나리오 러너 · `NDIR_NO_ACTIVATE`)인가 — 발신 세션의 좌표를 **창 기준**으로 맞춘다(WM이 창을 옮겨도 가짜 대상과
/// 어긋나지 않게 · 10-10 xdnd-send 흔들림). Linux X11만 뜻이 있다.
pub(crate) fn synthetic_pointer() -> bool {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        xdnd::synthetic()
    }
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    {
        false
    }
}

/// 왼쪽 버튼이 지금 눌려 있는가(끌기 중 뗌 사건을 못 받은 경우의 복구 · Linux X11만 · 다른 OS = `None`).
pub(crate) fn pointer_button_down(right: bool) -> Option<bool> {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        xdnd::button_down(right)
    }
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    {
        let _ = right;
        None
    }
}
/// macOS = `NSDraggingSession` 발신 세션(`macdrag` · 10-31) — 시작은 [`macdrag_start`](창 밖으로 나가는 포인터 사건 안에서) ·
/// `xdnd_start`는 macOS에서 `None`(창 안 드래그가 먼저).
#[cfg(target_os = "macos")]
pub(crate) type XdndSession = macdrag::Session;
/// macOS OS 드래그 발신 시작(메인 스레드 · 지금 처리 중인 사건이 mouseDragged일 때만 · 아니면 `None` = 창 안 드래그 유지).
#[cfg(target_os = "macos")]
pub(crate) fn macdrag_start(
    ns_view: *mut std::ffi::c_void,
    paths: &[PathBuf],
    image: Option<DragImage>,
    scale: f64,
) -> Option<XdndSession> {
    match macdrag::Session::start(ns_view, paths, image, scale) {
        Ok(s) => Some(s),
        Err(e) => {
            if std::env::var_os("NDIR_XDND_DEBUG").is_some() {
                eprintln!("[macdrag] not started: {e}");
            }
            None
        }
    }
}
#[cfg(not(unix))]
pub(crate) struct XdndSession;
#[cfg(not(unix))]
impl XdndSession {
    pub(crate) fn motion(&mut self, _x: i16, _y: i16, _ctrl: bool, _shift: bool) {}
    pub(crate) fn modifiers(&mut self, _ctrl: bool, _shift: bool) {}
    pub(crate) fn set_image(&mut self, _image: DragImage) {}
    pub(crate) fn external_action(&self) -> Option<DropChoice> {
        None
    }
    pub(crate) fn is_dropped(&self) -> bool {
        false
    }
    pub(crate) fn external_accepts(&self) -> bool {
        false
    }
    pub(crate) fn release(&mut self) -> bool {
        false
    }
    pub(crate) fn cancel(&mut self) {}
    pub(crate) fn tick(&mut self) -> Option<DragOutcome> {
        None
    }
    pub(crate) fn waiting(&self) -> bool {
        false
    }
}
#[cfg(not(all(unix, not(target_os = "macos"))))]
pub(crate) fn xdnd_start(
    _paths: &[PathBuf],
    _own: Option<u32>,
    _image: Option<DragImage>,
    _ask: bool,
) -> Option<XdndSession> {
    None
}
#[cfg(not(all(unix, not(target_os = "macos"))))]
pub(crate) const XDND_TICK_MS: u64 = 10;

/// 클러스터 올림(순수 · dir2 fileinfo.rs `round_up_cluster`): 클러스터 0(모름)이면 점유 바이트 그대로 · 0바이트 = 0.
/// 압축 파일은 점유가 논리 크기보다 작을 수 있다(그대로 둔다).
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn round_up_cluster(used: u64, cluster: u64) -> u64 {
    if cluster == 0 || used == 0 {
        return used;
    }
    used.div_ceil(cluster) * cluster
}

/// Unix의 디스크 할당 크기 = `st_blocks` × 512(POSIX 단위 · 이미 블록 단위로 올려진 값) — 파일만.
#[cfg(unix)]
pub(crate) fn unix_size_on_disk(path: &Path) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    let md = std::fs::symlink_metadata(path).ok()?;
    md.is_file().then(|| md.blocks() * 512)
}

/// Unix의 볼륨 구성 지문 = "내 PC" 항목 이름들의 해시(`ndir_vfs::drive_entries` — `/proc/self/mounts` · `/Volumes` 읽기).
#[cfg(unix)]
pub(crate) fn unix_volumes_stamp() -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for e in ndir_vfs::drive_entries() {
        e.name.hash(&mut h);
    }
    h.finish().max(1)
}

/// "새로 만들기 ▸" 템플릿 하나(SHELL-008 · dir2 ShellNew 전체 목록의 3-OS 대응): 라벨(OS 종류 이름 또는 파일 이름) · 확장자(점 없음) · 원천.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NewTemplate {
    pub label: String,
    pub ext: String,
    pub source: TemplateSource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TemplateSource {
    /// 빈 파일.
    Empty,
    /// 이 파일을 복사.
    Copy(PathBuf),
    /// 이 바이트를 쓴다.
    Data(Vec<u8>),
}

/// 템플릿 목록 포트 — Windows = 레지스트리 ShellNew + 사용자 폴더 · macOS/Linux = 사용자 폴더(`<설정>/templates` · Linux XDG `TEMPLATES`).
pub(crate) trait Templates {
    fn list(&self) -> Vec<NewTemplate>;
}

/// 사용자 템플릿 폴더들의 파일 = 템플릿(라벨 = 파일 이름 줄기 · 숨김 파일 제외 · 이름순).
pub(crate) struct UserTemplates {
    dirs: Vec<PathBuf>,
}

impl UserTemplates {
    pub(crate) fn new(dirs: Vec<PathBuf>) -> Self {
        UserTemplates { dirs }
    }
}

impl Templates for UserTemplates {
    fn list(&self) -> Vec<NewTemplate> {
        let mut out: Vec<NewTemplate> = Vec::new();
        for d in &self.dirs {
            let Ok(rd) = std::fs::read_dir(d) else {
                continue;
            };
            for e in rd.flatten() {
                let p = e.path();
                let name = e.file_name().to_string_lossy().into_owned();
                if !p.is_file() || name.starts_with('.') {
                    continue;
                }
                let label = p
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| name.clone());
                let ext = p
                    .extension()
                    .map(|s| s.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                if out.iter().any(|t| t.label == label && t.ext == ext) {
                    continue;
                }
                out.push(NewTemplate {
                    label,
                    ext,
                    source: TemplateSource::Copy(p),
                });
            }
        }
        out.sort_by_key(|t| t.label.to_lowercase());
        out
    }
}

/// `~/.config/user-dirs.dirs`의 `XDG_TEMPLATES_DIR="$HOME/Templates"` 해석(순수 함수 · 없으면 None).
pub(crate) fn xdg_templates_dir(user_dirs: &str, home: &Path) -> Option<PathBuf> {
    let line = user_dirs
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("XDG_TEMPLATES_DIR="))?;
    let v = line["XDG_TEMPLATES_DIR=".len()..].trim().trim_matches('"');
    let v = v
        .strip_prefix("$HOME/")
        .map_or_else(|| PathBuf::from(v), |rest| home.join(rest));
    (!v.as_os_str().is_empty()).then_some(v)
}

/// 이 OS의 템플릿 폴더들(존재 여부는 묻지 않는다 — 목록을 읽을 때 없으면 건너뜀).
pub(crate) fn os_template_dirs() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();
    if let Some(c) = ndir_settings::config_dir() {
        v.push(c.join("templates"));
    }
    if cfg!(all(unix, not(target_os = "macos"))) {
        if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
            let cfg = std::env::var_os("XDG_CONFIG_HOME")
                .map_or_else(|| home.join(".config"), PathBuf::from)
                .join("user-dirs.dirs");
            let dir = std::fs::read_to_string(&cfg)
                .ok()
                .and_then(|t| xdg_templates_dir(&t, &home))
                .unwrap_or_else(|| home.join("Templates"));
            v.push(dir);
        }
    }
    v
}

/// OS 모듈이 주는 포트 다섯(셸 · 열기 · 용량 · 휴지통 · 파일 클립보드).
type OsPorts = (
    Box<dyn Shell>,
    Box<dyn Opener>,
    Box<dyn Disk>,
    Rc<dyn Trash>,
    Box<dyn FileClipboard>,
);

/// 포트 묶음 — 호출부는 이 안의 trait 객체만 본다.
pub(crate) struct Platform {
    pub shell: Box<dyn Shell>,
    pub pty: Box<dyn Pty>,
    pub ctxmenu: Box<dyn ContextMenuProvider>,
    /// 휴지통 — `Rc`(히스토리 CopyBatchOp의 삭제 주입이 공유 · M6).
    pub trash: Rc<dyn Trash>,
    pub clipboard: Box<dyn FileClipboard>,
    /// 드래그 발신 — `Rc`(호출 동안 앱을 빌리지 않으려고 복제해 부른다: 드래그 중 드롭 수신부가 앱을 다시 부른다).
    pub drag: Rc<dyn DragSource>,
    pub watcher: Box<dyn Watcher>,
    pub opener: Box<dyn Opener>,
    pub disk: Box<dyn Disk>,
    /// "새로 만들기" 템플릿(SHELL-008).
    pub templates: Box<dyn Templates>,
    /// 가짜 플랫폼의 기록(시험) · 운영은 `None`.
    pub log: Option<Rc<RefCell<fake::FakeLog>>>,
}

impl std::fmt::Debug for Platform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Platform")
            .field("fake", &self.log.is_some())
            .finish()
    }
}

/// 아직 구현이 없는 포트(T-51~53까지의 자리) — 전부 `Unsupported`.
pub(crate) struct Unsupported;

impl Pty for Unsupported {
    fn spawn(
        &self,
        _shell: &ShellSpec,
        _cwd: &Path,
        _cols: u16,
        _rows: u16,
    ) -> Result<Box<dyn PtySession>, PlatformError> {
        Err(PlatformError::Unsupported("pty"))
    }
}

impl ContextMenuProvider for Unsupported {
    fn items(&self, _paths: &[PathBuf]) -> Result<Vec<ShellMenuItem>, PlatformError> {
        Err(PlatformError::Unsupported("shell context menu"))
    }
    fn invoke(&self, _id: &str, _paths: &[PathBuf]) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported("shell context menu"))
    }
}

impl Trash for Unsupported {
    fn trash(&self, _paths: &[PathBuf]) -> Result<usize, PlatformError> {
        Err(PlatformError::Unsupported("trash"))
    }
}

impl FileClipboard for Unsupported {
    fn read_files(&self) -> Option<(Vec<PathBuf>, bool)> {
        None
    }
    fn write_files(&self, _paths: &[PathBuf], _cut: bool) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported("file clipboard"))
    }
}

impl DragSource for Unsupported {
    fn begin_drag(
        &self,
        _paths: &[PathBuf],
        _image: Option<DragImage>,
        _right: bool,
    ) -> Result<DragOutcome, PlatformError> {
        Err(PlatformError::Unsupported("drag source"))
    }
    fn supports_os_drag(&self) -> bool {
        false
    }
}

impl Templates for Unsupported {
    fn list(&self) -> Vec<NewTemplate> {
        Vec::new()
    }
}

impl Disk for Unsupported {
    fn space(&self, _root: &Path) -> Option<(u64, u64)> {
        None
    }
}

/// 후보 가운데 **존재하는 첫 것**(순수 판정 — `exists`를 주입해 시험). 하나도 없으면 `None`.
pub(crate) fn pick_shell(
    candidates: &[ShellSpec],
    exists: &dyn Fn(&Path) -> bool,
) -> Option<ShellSpec> {
    candidates.iter().find(|c| exists(&c.program)).cloned()
}

/// PATH에서 실행 파일 찾기(Windows는 `PATHEXT` 없이 주어진 이름 그대로 + `.exe`).
pub(crate) fn find_in_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let cand = dir.join(name);
        if cand.is_file() {
            return Some(cand);
        }
        if cfg!(windows) && !name.to_ascii_lowercase().ends_with(".exe") {
            let exe = dir.join(format!("{name}.exe"));
            if exe.is_file() {
                return Some(exe);
            }
        }
    }
    None
}

/// 폴링 감시자(공용 폴백 — 3-OS 동일 · 외부 crate 0): 폴더의 수정 시각 + 항목 수 스냅숏을 비교한다. OS 통지(T-51~53)는 이 위에 덧댄다.
#[derive(Debug, Default)]
pub(crate) struct PollWatcher {
    dirs: Vec<PathBuf>,
    snap: HashMap<PathBuf, (Option<SystemTime>, usize)>,
    /// 워커(10-18 체감 점검): 스냅숏(`read_dir` 개수)은 네트워크·큰 폴더에서 수백 ms를 잡아먹는다 — 창이 있으면
    /// (`set_poll_async`) 스레드가 재고 UI는 결과만 수거한다(한 틱 늦게 보고 · 폴링 간격 1 s). 시험·헤드리스 = 동기.
    worker: Option<PollWorker>,
}

/// 폴링 워커 쪽 손잡이: 요청(감시 집합 · 재기) · 결과(바뀐 폴더) · 재는 중 표시(겹쳐 보내지 않는다).
#[derive(Debug)]
struct PollWorker {
    to: std::sync::mpsc::Sender<PollMsg>,
    from: std::sync::mpsc::Receiver<Vec<PathBuf>>,
    busy: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

enum PollMsg {
    Watch(Vec<PathBuf>),
    Scan,
}

static POLL_ASYNC: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// 폴링 감시자 워커 모드(창이 생기면 켠다 · 시험은 끔 = 동기) — 켜진 뒤 처음 `watch`/`poll`에서 스레드를 띄운다.
pub(crate) fn set_poll_async(on: bool) {
    POLL_ASYNC.store(on, std::sync::atomic::Ordering::Relaxed);
}

impl PollWatcher {
    fn snapshot(dir: &Path) -> (Option<SystemTime>, usize) {
        let mtime = std::fs::metadata(dir).and_then(|m| m.modified()).ok();
        let count = std::fs::read_dir(dir).map_or(0, |rd| rd.count());
        (mtime, count)
    }

    /// 집합이 바뀌면 스냅숏을 새로(같은 집합 재지정은 보존).
    fn rewatch(
        dirs: &mut Vec<PathBuf>,
        snap: &mut HashMap<PathBuf, (Option<SystemTime>, usize)>,
        new: &[PathBuf],
    ) {
        if dirs.as_slice() == new {
            return;
        }
        *dirs = new.to_vec();
        *snap = new.iter().map(|d| (d.clone(), Self::snapshot(d))).collect();
    }

    /// 스냅숏을 다시 재서 바뀐 폴더를 돌려준다.
    fn scan(
        dirs: &[PathBuf],
        snap: &mut HashMap<PathBuf, (Option<SystemTime>, usize)>,
    ) -> Vec<PathBuf> {
        let mut changed = Vec::new();
        for d in dirs {
            let now = Self::snapshot(d);
            if snap.get(d) != Some(&now) {
                snap.insert(d.clone(), now);
                changed.push(d.clone());
            }
        }
        changed
    }

    /// 워커 스레드를 띄운 감시자(시험·워커 모드 전환용) — 현재 집합을 넘겨 준다.
    pub(crate) fn with_worker() -> Self {
        let mut w = Self::default();
        w.spawn_worker();
        w
    }

    fn spawn_worker(&mut self) {
        let (to, req) = std::sync::mpsc::channel::<PollMsg>();
        let (res, from) = std::sync::mpsc::channel::<Vec<PathBuf>>();
        let busy = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = std::sync::Arc::clone(&busy);
        let mut dirs = std::mem::take(&mut self.dirs);
        let mut snap = std::mem::take(&mut self.snap);
        std::thread::Builder::new()
            .name("ndir-pollwatch".into())
            .spawn(move || {
                while let Ok(msg) = req.recv() {
                    match msg {
                        PollMsg::Watch(new) => Self::rewatch(&mut dirs, &mut snap, &new),
                        PollMsg::Scan => {
                            let changed = Self::scan(&dirs, &mut snap);
                            flag.store(false, std::sync::atomic::Ordering::Release);
                            if !changed.is_empty() && res.send(changed).is_err() {
                                break;
                            }
                        }
                    }
                }
            })
            .expect("spawn poll watcher");
        self.worker = Some(PollWorker { to, from, busy });
    }

    fn want_worker(&mut self) {
        if self.worker.is_none() && POLL_ASYNC.load(std::sync::atomic::Ordering::Relaxed) {
            self.spawn_worker();
        }
    }
}

impl Watcher for PollWatcher {
    fn watch(&mut self, dirs: &[PathBuf]) {
        self.want_worker();
        if let Some(w) = &self.worker {
            if self.dirs.as_slice() == dirs {
                return;
            }
            self.dirs = dirs.to_vec();
            if w.to.send(PollMsg::Watch(self.dirs.clone())).is_err() {
                self.worker = None; // 워커가 죽었다 — 동기로 돌아간다
                let dirs = std::mem::take(&mut self.dirs);
                Self::rewatch(&mut self.dirs, &mut self.snap, &dirs);
            }
            return;
        }
        let new = dirs.to_vec();
        Self::rewatch(&mut self.dirs, &mut self.snap, &new);
    }

    fn poll(&mut self) -> Vec<PathBuf> {
        self.want_worker();
        let Some(w) = &self.worker else {
            return Self::scan(&self.dirs, &mut self.snap);
        };
        let mut changed: Vec<PathBuf> = Vec::new();
        while let Ok(v) = w.from.try_recv() {
            for d in v {
                if !changed.contains(&d) {
                    changed.push(d);
                }
            }
        }
        // 재는 중이 아니면 다음 재기를 맡긴다(결과는 다음 틱에).
        if !w.busy.swap(true, std::sync::atomic::Ordering::AcqRel)
            && w.to.send(PollMsg::Scan).is_err()
        {
            self.worker = None;
            let dirs = std::mem::take(&mut self.dirs);
            Self::rewatch(&mut self.dirs, &mut self.snap, &dirs);
        }
        changed
    }
}

/// 공용 셸 후보(OS 모듈이 이름을 주면 PATH에서 찾는다).
fn shell_from_names(names: &[(&str, &[&str], &str)]) -> Vec<ShellSpec> {
    names
        .iter()
        .filter_map(|(name, args, label)| {
            let program = if Path::new(name).is_absolute() {
                Path::new(name).is_file().then(|| PathBuf::from(name))
            } else {
                find_in_path(name)
            }?;
            Some(ShellSpec {
                program,
                args: args.iter().map(|a| (*a).to_string()).collect(),
                label: (*label).to_string(),
            })
        })
        .collect()
}

/// 직접 실행 판정(순수 · DR-32 ② · 10-26 · 사용자 "ELF 바이너리만"): 실행 비트(`mode & 0o111`) **그리고** ELF 매직(`\x7fELF`). 스크립트(`#!`)는 아니다 —
/// 눈에 안 보이는 실행을 막는다(종전대로 xdg-open → 보통 편집기).
#[must_use]
pub(crate) fn is_elf_executable(mode: u32, head: &[u8]) -> bool {
    mode & 0o111 != 0 && head.len() >= 4 && head[..4] == [0x7f, b'E', b'L', b'F']
}

/// 이 파일을 직접 실행할 후보인가(Unix · 메타데이터 + 첫 4바이트). 다른 OS = false.
pub(crate) fn exec_direct_candidate(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::io::Read as _;
        use std::os::unix::fs::PermissionsExt as _;
        let Ok(md) = std::fs::metadata(path) else {
            return false;
        };
        if !md.is_file() {
            return false;
        }
        let mut head = [0u8; 4];
        let n = std::fs::File::open(path)
            .and_then(|mut f| f.read(&mut head))
            .unwrap_or(0);
        is_elf_executable(md.permissions().mode(), &head[..n])
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        false
    }
}

/// 실행 파일을 **그 폴더를 작업 폴더로** 떼어 실행(Unix · 설정 `open.exec_direct`). 다른 OS = `Unsupported`.
pub(crate) fn exec_direct(path: &Path) -> Result<(), PlatformError> {
    #[cfg(unix)]
    {
        let child = std::process::Command::new(path)
            .current_dir(path.parent().unwrap_or(Path::new(".")))
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|e| PlatformError::Failed(format!("{}: {e}", path.display())))?;
        reap_detached(child); // 사용자가 그 프로그램을 닫을 때 좀비(<defunct>)로 남지 않게(협업 검토 10-26)
        Ok(())
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Err(PlatformError::Unsupported("exec"))
    }
}

/// 명령 열기(`xdg-open` 등)의 **뒤늦은 실패**(DR-32 ② · 10-26): 핸들러가 없거나 거부하면 프로세스가 0이 아닌 코드로 끝난다 — spawn은 성공이라
/// 종전엔 아무 안내가 없었다. 감시 스레드가 최대 3초 기다려 코드를 적고 호스트가 틱에서 거둬 토스트로 알린다(UI 스레드는 막지 않는다).
static OPEN_FAILURES: std::sync::Mutex<Vec<(PathBuf, i32)>> = std::sync::Mutex::new(Vec::new());
static OPEN_WATCHERS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// 거둔 실패 목록(경로 · 종료 코드) — 호스트 틱.
pub(crate) fn take_open_failures() -> Vec<(PathBuf, i32)> {
    OPEN_FAILURES
        .lock()
        .map(|mut v| std::mem::take(&mut *v))
        .unwrap_or_default()
}

/// 감시 중인 열기 프로세스가 있는가(호스트가 틱을 이어 간다).
pub(crate) fn open_watch_active() -> bool {
    OPEN_WATCHERS.load(std::sync::atomic::Ordering::Relaxed) > 0
}

/// 떼어 실행한 자식을 3초까지 지켜본다(스레드) — 0이 아닌 코드로 끝나면 실패 목록에. 3초 뒤에도 살아 있으면(앱이 떴다 = 정상) 감시는 끝내되
/// 스레드는 **`wait()`로 끝까지 회수**한다 — Rust `Child`는 drop해도 reap하지 않아 늦게 끝나는 핸들러(gio 등)가 좀비로 남았다(협업 검토 10-26).
fn watch_open_child(mut child: std::process::Child, path: PathBuf) {
    use std::sync::atomic::Ordering;
    OPEN_WATCHERS.fetch_add(1, Ordering::Relaxed);
    std::thread::spawn(move || {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        loop {
            match child.try_wait() {
                Ok(Some(st)) => {
                    let code = st.code().unwrap_or(-1);
                    if code != 0 {
                        if let Ok(mut v) = OPEN_FAILURES.lock() {
                            v.push((path, code));
                        }
                    }
                    break;
                }
                Ok(None) if std::time::Instant::now() < deadline => {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                _ => break, // 3초 넘게 살아 있음 = 앱이 떴다(정상) · 오류 = 포기
            }
        }
        OPEN_WATCHERS.fetch_sub(1, Ordering::Relaxed); // 틱 유지는 여기까지
        let _ = child.wait(); // 좀비 회수(이미 끝났으면 즉시 · 아니면 끝날 때까지 이 스레드만 잠잔다)
    });
}

/// 떼어 실행한 자식을 끝날 때까지 회수하는 스레드(좀비 방지 · 결과는 보지 않는다 — 직접 실행한 프로그램).
fn reap_detached(mut child: std::process::Child) {
    std::thread::spawn(move || {
        let _ = child.wait();
    });
}

/// 프로세스 실행으로 "열기"/"보기"를 하는 공용 열기(각 OS가 명령 이름만 준다).
struct CommandOpener {
    open: Vec<String>,
    reveal: Vec<String>,
    /// Quick Look 명령 틀(`{paths}` = 전부 · `{path}` = 첫 항목 · 빈 틀 = 없음).
    quick_look: Vec<String>,
    /// OS 뷰어 명령 틀(macOS `open -a Preview {path}` · 빈 틀 = 없음).
    viewer: Vec<String>,
}

/// Quick Look argv(순수): 틀의 `{paths}`를 모든 경로로 · `{path}`를 첫 경로로 바꾼다 · 빈 틀/경로 없음 = None.
pub(crate) fn quick_look_argv(template: &[String], paths: &[PathBuf]) -> Option<Vec<String>> {
    let (first, _) = paths.split_first()?;
    if template.is_empty() {
        return None;
    }
    let mut out = Vec::new();
    for a in template {
        match a.as_str() {
            "{paths}" => out.extend(paths.iter().map(|p| p.to_string_lossy().into_owned())),
            "{path}" => out.push(first.to_string_lossy().into_owned()),
            _ => out.push(a.clone()),
        }
    }
    Some(out)
}

impl CommandOpener {
    fn run(argv: &[String], path: &Path) -> Result<(), PlatformError> {
        let Some((prog, rest)) = argv.split_first() else {
            return Err(PlatformError::Unsupported("opener"));
        };
        let mut cmd = quiet_command(prog); // 콘솔 창 없음(규칙 docs/15 §2-3 · Windows `explorer /select,`는 GUI라 무해하지만 통일)
        let mut has_path = false;
        for a in rest {
            if a == "{path}" {
                cmd.arg(path);
                has_path = true;
            } else {
                cmd.arg(a);
            }
        }
        if !has_path {
            cmd.arg(path);
        }
        cmd.stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        let child = cmd
            .spawn()
            .map_err(|e| PlatformError::Failed(format!("{prog}: {e}")))?;
        watch_open_child(child, path.to_path_buf()); // 뒤늦은 실패(종료 코드) 통지
        Ok(())
    }
}

impl Opener for CommandOpener {
    fn open(&self, path: &Path) -> Result<(), PlatformError> {
        Self::run(&self.open, path)
    }
    #[cfg(target_os = "macos")]
    fn open_with(&self, app: &Path, paths: &[PathBuf]) -> Result<(), PlatformError> {
        macmenu::open_with_app(app, paths)
    }
    #[cfg(target_os = "macos")]
    fn app_accepts(&self, app: &Path, paths: &[PathBuf]) -> Option<bool> {
        Some(macmenu::app_accepts(app, paths))
    }
    fn reveal(&self, path: &Path) -> Result<(), PlatformError> {
        Self::run(&self.reveal, path)
    }
    fn open_in_viewer(&self, path: &Path) -> Result<(), PlatformError> {
        if self.viewer.is_empty() {
            return Err(PlatformError::Unsupported("viewer"));
        }
        Self::run(&self.viewer, path)
    }
    fn viewer_available(&self) -> bool {
        !self.viewer.is_empty()
    }
    fn quick_look(&self, paths: &[PathBuf]) -> Result<std::process::Child, PlatformError> {
        let argv = quick_look_argv(&self.quick_look, paths)
            .ok_or(PlatformError::Unsupported("quick look"))?;
        let (prog, rest) = argv
            .split_first()
            .ok_or(PlatformError::Unsupported("quick look"))?;
        quiet_command(prog)
            .args(rest)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|e| PlatformError::Failed(format!("{prog}: {e}")))
    }
}

/// 환경 변수 `NDIR_FAKE_CLIPBOARD`(값이 있고 `0`이 아님) — 이 프로세스는 **OS 클립보드를 읽지도 쓰지도 않는다**(텍스트 + 파일 ·
/// 프로세스 안 메모리로 대신). 시나리오 시험(T4 `ndir-check`)과 캡처용 실행이 사용자의 클립보드를 덮어쓰지 않게 하는 스위치
/// (CLAUDE.md §5 · 10-03 발견: copy-paste.scn · ctx-menu.scn이 실제 CF_HDROP을 게시했다).
pub(crate) fn fake_clipboard() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| fake_clipboard_value(std::env::var_os("NDIR_FAKE_CLIPBOARD").as_deref()))
}

/// 스위치 값 해석(순수): 없음 · 빈 값 · `0` = 꺼짐 / 그 밖 = 켜짐.
fn fake_clipboard_value(v: Option<&std::ffi::OsStr>) -> bool {
    v.is_some_and(|v| !v.is_empty() && v != "0")
}

/// 프로세스 안 파일 클립보드([`fake_clipboard`]) — 같은 프로세스의 복사 → 붙여넣기는 그대로 이어진다.
#[derive(Default)]
struct MemoryFiles(std::cell::RefCell<Option<(Vec<PathBuf>, bool)>>);

impl FileClipboard for MemoryFiles {
    fn read_files(&self) -> Option<(Vec<PathBuf>, bool)> {
        self.0.borrow().clone()
    }
    fn write_files(&self, paths: &[PathBuf], cut: bool) -> Result<(), PlatformError> {
        *self.0.borrow_mut() = Some((paths.to_vec(), cut));
        Ok(())
    }
}

impl Platform {
    /// 운영 플랫폼(이 OS 모듈 + 공용 폴백).
    pub(crate) fn native() -> Platform {
        #[cfg(windows)]
        let (shell, opener, disk, trash, clipboard): OsPorts = (
            Box::new(windows::NativeShell),
            Box::new(windows::opener()),
            Box::new(windows::NativeDisk),
            Rc::new(windows::NativeTrash),
            Box::new(windows::NativeFileClipboard),
        );
        #[cfg(target_os = "macos")]
        let (shell, opener, disk, trash, clipboard): OsPorts = (
            Box::new(macos::NativeShell),
            Box::new(macos::opener()),
            Box::new(macos::NativeDisk),
            Rc::new(macos::SystemTrash::new()),
            Box::new(macclip::PasteboardFiles::new()),
        );
        #[cfg(all(unix, not(target_os = "macos")))]
        let (shell, opener, disk, trash, clipboard): OsPorts = (
            Box::new(linux::NativeShell),
            Box::new(linux::opener()),
            Box::new(linux::NativeDisk),
            Rc::new(linux::FreedesktopTrash::new()),
            Box::new(linux::X11Files),
        );
        #[cfg(windows)]
        let pty: Box<dyn Pty> = Box::new(winpty::ConPty);
        #[cfg(unix)]
        let pty: Box<dyn Pty> = Box::new(unixpty::ForkPty);
        #[cfg(windows)]
        let ctxmenu: Box<dyn ContextMenuProvider> = Box::new(winshell::NativeShellMenu::new());
        // Linux = 앱 연결(MimeApps)로 만든 항목(1차) · macOS = LaunchServices 앱 + Finder 항목(`macmenu` · 10-31 · 같은 `xdg.*` 어휘).
        #[cfg(all(unix, not(target_os = "macos")))]
        let ctxmenu: Box<dyn ContextMenuProvider> = Box::new(linux::XdgMenu::default());
        #[cfg(target_os = "macos")]
        let ctxmenu: Box<dyn ContextMenuProvider> = Box::new(macmenu::MacMenu::default());
        #[cfg(not(any(windows, unix)))]
        let ctxmenu: Box<dyn ContextMenuProvider> = Box::new(Unsupported);
        #[cfg(windows)]
        let watcher: Box<dyn Watcher> = Box::new(winwatch::NativeWatcher::new());
        #[cfg(target_os = "linux")]
        let watcher: Box<dyn Watcher> = Box::new(linuxwatch::InotifyWatcher::new());
        #[cfg(target_os = "macos")]
        let watcher: Box<dyn Watcher> = Box::new(macwatch::KqueueWatcher::new());
        #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
        let watcher: Box<dyn Watcher> = Box::new(PollWatcher::default());
        #[cfg(windows)]
        let templates: Box<dyn Templates> = Box::new(wintemplates::ShellNewTemplates::new());
        #[cfg(not(windows))]
        let templates: Box<dyn Templates> = Box::new(UserTemplates::new(os_template_dirs()));
        let clipboard: Box<dyn FileClipboard> = if fake_clipboard() {
            Box::new(MemoryFiles::default())
        } else {
            clipboard
        };
        Platform {
            shell,
            pty,
            ctxmenu,
            trash,
            clipboard,
            // 드래그 발신: Windows = OLE(`windrag` · 모달) · Linux = 창 안 드래그 + 비모달 XDND 세션(`xdnd::Session` — 포인터는 winit의
            // 암시적 잡기가 들고 있어 따로 잡을 수 없다 · 10-10) · macOS(NSDraggingSource)는 후속 — 모달 발신부는 미지원.
            #[cfg(windows)]
            drag: Rc::new(windrag::NativeDrag),
            #[cfg(not(windows))]
            drag: Rc::new(Unsupported),
            watcher,
            opener,
            disk,
            templates,
            log: None,
        }
    }

    /// 가짜 플랫폼(시험 · T3) — 모든 호출을 기록하고 주입한 값을 돌려준다.
    pub(crate) fn fake() -> Platform {
        fake::platform()
    }
}

/// "점 파일 표시" 토글이 따로 있는 OS인가 — Windows만(숨김 속성과 점 파일이 별개). Linux · macOS는 점으로 시작하면 숨김 파일이라
/// "숨김 파일 표시" 하나로 다룬다(`ndir_vfs::DOT_IS_HIDDEN` · 사용자 10-03) → 메뉴 · 툴바 · 순서 편집기에서 뺀다.
pub(crate) fn has_dotfile_toggle() -> bool {
    !ndir_vfs::DOT_IS_HIDDEN
}

/// 셸 컨텍스트 메뉴 항목이 **고정 집합**(freedesktop xdg · T-131 · macOS `macmenu` 10-31 — 같은 `xdg.*` 어휘)이라 순서/표시 편집
/// (`ctxmenu.layout` `xdg`·`xdgbg` 블록)이 뜻이 있는 OS인가 — Linux · macOS. Windows 셸 확장 항목은 동적이라 편집 대상이 아니다.
pub(crate) fn has_xdg_menu() -> bool {
    cfg!(any(target_os = "linux", target_os = "macos"))
}

/// 바로 가기 파일의 확장자를 이름에서 숨기는 OS인가(GAP-006) — Windows 탐색기는 `.lnk` · `.url` · `.appref-ms`를
/// "확장명 표시" 설정과 무관하게 늘 숨긴다. 다른 OS에서는 평범한 파일이라 그대로 보인다.
pub(crate) fn hides_shortcut_ext() -> bool {
    cfg!(windows)
}

/// 시스템 "휠 한 번에 스크롤할 줄 수"(Windows `SPI_GETWHEELSCROLLLINES` · 페이지 단위 = -1 → 호출자가 상한으로 해석) —
/// 다른 OS는 `None`(nexa-ctl 기본 3줄 유지 · dir2 `sync_wheel_lines` win.rs:6325).
pub(crate) fn wheel_lines() -> Option<i32> {
    #[cfg(windows)]
    {
        use ::windows::Win32::UI::WindowsAndMessaging::{
            SystemParametersInfoW, SPI_GETWHEELSCROLLLINES, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
        };
        let mut n: u32 = 3;
        // SAFETY: 출력 버퍼는 u32 하나(SPI 규약) · 플래그 0.
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETWHEELSCROLLLINES,
                0,
                Some(std::ptr::from_mut(&mut n).cast()),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
        };
        ok.is_ok().then(|| i32::try_from(n).unwrap_or(-1))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Windows Terminal 기본 프로필에서 터미널 도크가 따라갈 값(DR-21 · 사용자 10-03 "기본 터미널과 동일하게").
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct WtProfile {
    /// 글꼴 이름 목록(`font.face`의 쉼표 구분 순서 = 대체 글꼴 순서).
    pub faces: Vec<String>,
    /// 글꼴 크기(pt · Windows Terminal 기본 12). `None` = 크기는 따라가지 않는다(설정 `term.font_size` — Linux: 사용자 10-03
    /// "터미널 글꼴이 너무 크다 · 정보/미리보기와 맞춰" — 데스크톱 고정폭 글꼴 11 pt는 본문(12 em = 9 pt)보다 크다).
    pub size_pt: Option<f32>,
    /// 색 구성표 이름(없으면 Windows Terminal 기본 = Campbell).
    pub scheme: Option<String>,
    /// 시작 명령(`commandline` · 없으면 프로필 원천의 기본).
    pub commandline: Option<String>,
    /// 캐럿 모양(`cursorShape` · bar/vintage/underscore/filledBox/emptyBox/doubleUnderscore · T-101 · 10-26).
    pub cursor_shape: Option<String>,
    /// vintage 캐럿 높이(% · `cursorHeight`).
    pub cursor_height: Option<u8>,
    /// 격자 여백(DIP · 왼·위·오·아래 · `padding` = 수 하나 · "l, t, r, b" · "lr, tb").
    pub padding: Option<[f32; 4]>,
    /// 글꼴 크기의 **DIP 값**(px @1x) — OS 단위가 다를 때 포트가 환산해 둔다: Windows Terminal pt(96 dpi) = 비움(→ `size_pt`×96/72) ·
    /// macOS NSFont pointSize = 이미 DIP라 그대로(10-31 실기 · 14 pt가 18.7 DIP로 1.33배 커지던 결함). 표시는 `size_pt`("14 pt").
    pub size_px: Option<f32>,
}

impl WtProfile {
    /// 터미널 격자가 쓸 글꼴 크기(DIP · px @1x): `size_px`가 있으면 그것 · 없으면 `size_pt`를 96 dpi pt로 보고 ×96/72 · 둘 다 없으면 None
    /// (= 설정 `term.font_size`).
    pub(crate) fn size_dip(&self) -> Option<f32> {
        self.size_px
            .or_else(|| self.size_pt.map(|pt| pt * 96.0 / 72.0))
    }
}

/// Windows Terminal `padding` 값 → DIP 여백 [왼, 위, 오, 아래](순수 · T-101 · 10-26): 수 하나 = 넷 다 · "a, b" = 좌우 a · 상하 b ·
/// "a, b, c, d" = 그대로 · 그 밖(음수 · 글자) = None.
pub(crate) fn wt_padding(v: &ndir_settings::json::Json) -> Option<[f32; 4]> {
    use ndir_settings::json::Json;
    let nums: Vec<f32> = match v {
        Json::Num(n) => vec![*n as f32],
        Json::Str(s) => s
            .split(',')
            .map(|p| p.trim().parse::<f32>().ok())
            .collect::<Option<Vec<f32>>>()?,
        _ => return None,
    };
    if nums.iter().any(|n| !(0.0..=256.0).contains(n)) {
        return None;
    }
    match nums.as_slice() {
        [a] => Some([*a, *a, *a, *a]),
        [a, b] => Some([*a, *b, *a, *b]),
        [a, b, c, d] => Some([*a, *b, *c, *d]),
        _ => None,
    }
}

/// JSON 주석 제거(`// …` · `/* … */` — 문자열 안은 그대로). Windows Terminal의 settings.json은 주석을 허용한다.
fn strip_json_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut it = text.chars().peekable();
    let (mut in_str, mut esc) = (false, false);
    while let Some(c) = it.next() {
        if in_str {
            out.push(c);
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        match (c, it.peek()) {
            ('"', _) => {
                in_str = true;
                out.push(c);
            }
            ('/', Some('/')) => {
                for d in it.by_ref() {
                    if d == '\n' {
                        out.push('\n');
                        break;
                    }
                }
            }
            ('/', Some('*')) => {
                it.next();
                let mut prev = ' ';
                for d in it.by_ref() {
                    if prev == '*' && d == '/' {
                        break;
                    }
                    prev = d;
                }
            }
            _ => out.push(c),
        }
    }
    out
}

/// settings.json 본문 → 기본 프로필 값(순수 · 3-OS 시험 가능). 값 우선순위 = 기본 프로필 > `profiles.defaults` > 내장 기본.
/// 옛 형식(`fontFace`/`fontSize`)도 읽는다.
pub(crate) fn parse_wt_settings(text: &str) -> Option<WtProfile> {
    use ndir_settings::json::Json;
    fn get<'a>(v: &'a Json, key: &str) -> Option<&'a Json> {
        match v {
            Json::Obj(items) => items.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    fn text_of(v: Option<&Json>) -> Option<String> {
        match v {
            Some(Json::Str(s)) if !s.trim().is_empty() => Some(s.trim().to_string()),
            _ => None,
        }
    }
    fn num_of(v: Option<&Json>) -> Option<f32> {
        match v {
            Some(Json::Num(n)) => Some(*n as f32),
            _ => None,
        }
    }
    let root = ndir_settings::json::parse(&strip_json_comments(text)).ok()?;
    let profiles = get(&root, "profiles")?;
    let default_guid = text_of(get(&root, "defaultProfile"));
    let (defaults, list): (Option<&Json>, Option<&Json>) = match profiles {
        Json::Arr(_) => (None, Some(profiles)),
        _ => (get(profiles, "defaults"), get(profiles, "list")),
    };
    let profile = match list {
        Some(Json::Arr(items)) => default_guid
            .as_deref()
            .and_then(|g| {
                items.iter().find(|p| {
                    text_of(get(p, "guid")).is_some_and(|x| x.eq_ignore_ascii_case(g))
                        || text_of(get(p, "name")).is_some_and(|x| x == g)
                })
            })
            .or_else(|| items.first()),
        _ => None,
    };
    let pick = |f: &dyn Fn(&Json) -> Option<String>| -> Option<String> {
        profile.and_then(f).or_else(|| defaults.and_then(f))
    };
    let face = pick(&|p| {
        text_of(get(p, "font").and_then(|f| get(f, "face"))).or_else(|| text_of(get(p, "fontFace")))
    });
    let size = profile
        .and_then(|p| {
            num_of(get(p, "font").and_then(|f| get(f, "size")))
                .or_else(|| num_of(get(p, "fontSize")))
        })
        .or_else(|| {
            defaults.and_then(|p| {
                num_of(get(p, "font").and_then(|f| get(f, "size")))
                    .or_else(|| num_of(get(p, "fontSize")))
            })
        });
    Some(WtProfile {
        faces: face
            .map(|f| {
                f.split(',')
                    .map(|x| x.trim().to_string())
                    .filter(|x| !x.is_empty())
                    .collect()
            })
            .unwrap_or_default(),
        size_pt: Some(size.filter(|s| (4.0..=96.0).contains(s)).unwrap_or(12.0)),
        scheme: pick(&|p| text_of(get(p, "colorScheme"))),
        commandline: pick(&|p| text_of(get(p, "commandline"))),
        cursor_shape: pick(&|p| text_of(get(p, "cursorShape"))),
        cursor_height: profile
            .and_then(|p| num_of(get(p, "cursorHeight")))
            .or_else(|| defaults.and_then(|p| num_of(get(p, "cursorHeight"))))
            .map(|h| h.clamp(1.0, 100.0) as u8),
        padding: profile
            .and_then(|p| get(p, "padding"))
            .and_then(wt_padding)
            .or_else(|| {
                defaults
                    .and_then(|p| get(p, "padding"))
                    .and_then(wt_padding)
            }),
        size_px: None,
    })
}

/// 이 PC의 Windows Terminal 설정에서 기본 프로필을 읽는다(정식 → 프리뷰 → 비패키지 순 · 없으면 `None`). 다른 OS = `None`.
pub(crate) fn windows_terminal_profile() -> Option<WtProfile> {
    #[cfg(windows)]
    {
        let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
        [
            "Packages/Microsoft.WindowsTerminal_8wekyb3d8bbwe/LocalState/settings.json",
            "Packages/Microsoft.WindowsTerminalPreview_8wekyb3d8bbwe/LocalState/settings.json",
            "Microsoft/Windows Terminal/settings.json",
        ]
        .iter()
        .find_map(|rel| {
            let text = std::fs::read_to_string(local.join(rel)).ok()?;
            parse_wt_settings(text.trim_start_matches('\u{feff}'))
        })
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// 터미널 글꼴의 폴백(한글 등)을 주 글꼴과 **같은 em**으로 그릴까(nexa-gfx `set_fallback_em_match`). Linux·macOS = 켬
/// (터미널 관례 — 전각 글자가 두 칸을 채운다 · Linux 실기 10-03 "한글이 작고 벌어진다"). Windows = 종전 유지
/// (Windows Terminal 대조 캡처로 맞춘 화면을 실기 확인 없이 바꾸지 않는다 — 확인되면 켠다).
pub(crate) fn term_fallback_em_match() -> bool {
    cfg!(not(windows))
}

/// 글꼴 지정 문자열(GNOME `monospace-font-name` · Pango 표기 `"Ubuntu Sans Mono 11"` · `"DejaVu Sans Mono Bold 10.5"`) →
/// (글꼴 이름, 크기 pt)(순수). 끝의 숫자 = 크기 · 그 앞의 굵기/기울기 낱말은 떼어 낸다. 크기가 없거나 범위(4~96) 밖이면 `None`.
pub(crate) fn parse_font_spec(spec: &str) -> Option<(String, f32)> {
    const STYLES: [&str; 12] = [
        "regular",
        "bold",
        "italic",
        "oblique",
        "light",
        "medium",
        "semi-bold",
        "semibold",
        "thin",
        "book",
        "condensed",
        "heavy",
    ];
    let spec = spec.trim().trim_matches(['\'', '"']).trim();
    let (name, size) = spec.rsplit_once(' ')?;
    let size: f32 = size.trim().parse().ok()?;
    if !(4.0..=96.0).contains(&size) {
        return None;
    }
    let mut words: Vec<&str> = name.split_whitespace().collect();
    while words.len() > 1
        && words
            .last()
            .is_some_and(|w| STYLES.contains(&w.to_ascii_lowercase().as_str()))
    {
        words.pop();
    }
    (!words.is_empty()).then(|| (words.join(" "), size))
}

/// 이 OS의 **기본 터미널이 쓰는 글꼴**(터미널 도크가 따라갈 값 · DR-21 확장 — 사용자 10-03 Linux 실기 "시스템 기본(터미널과 동일한)
/// 폰트로"): Windows = Windows Terminal 기본 프로필(글꼴 + 크기) · Linux = 데스크톱의 고정폭 글꼴 **이름**(`gsettings
/// org.gnome.desktop.interface monospace-font-name` — GNOME 터미널 기본값이 이것을 쓴다) · macOS = Terminal.app 기본 프로필의
/// 글꼴 **이름 + 크기**([`macos_terminal_profile`] · T-114 ② · 10-31) · 그 밖/없음 = `None`(설정 값 사용).
/// 시험 빌드에서는 Linux · macOS도 `None`(프로세스를 띄우지 않고 · 화면이 PC 설정에 따라 달라지지 않게).
pub(crate) fn system_terminal_profile() -> Option<WtProfile> {
    #[cfg(windows)]
    {
        windows_terminal_profile()
    }
    #[cfg(all(target_os = "macos", not(test)))]
    {
        macos_terminal_profile()
    }
    #[cfg(all(target_os = "linux", not(test)))]
    {
        let out = std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "monospace-font-name"])
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .output()
            .ok()
            .filter(|o| o.status.success())?;
        // 글꼴 이름만 따라간다 — 크기는 설정 `term.font_size`(기본 12 = 정보/미리보기 본문과 같은 em).
        let (face, _) = parse_font_spec(&String::from_utf8_lossy(&out.stdout))?;
        Some(WtProfile {
            faces: vec![face],
            size_pt: None,
            scheme: None,
            commandline: None,
            cursor_shape: None,
            cursor_height: None,
            padding: None,
            size_px: None,
        })
    }
    #[cfg(not(any(
        windows,
        all(target_os = "linux", not(test)),
        all(target_os = "macos", not(test))
    )))]
    {
        None
    }
}

/// macOS Terminal.app **기본 프로필**의 글꼴(이름 + 크기 · WT 선례와 같이 둘 다 따라간다 — Terminal.app도 진짜 터미널 프로필이라
/// Linux의 데스크톱 글꼴과 다르다): `~/Library/Preferences/com.apple.Terminal.plist` ▸ `Default Window Settings`(프로필 이름) ▸
/// `Window Settings.<이름>.Font`(NSKeyedArchiver NSFont · [`bplist::parse_archived_font`]). 둘 다 `plutil -extract … raw`로 읽는다
/// (같은 파일 기준이라 일관 · cfprefsd 반영은 수 초 안). 키가 없으면(프로필을 안 바꾼 사용자 · Terminal 미실행) `None` = 설정 값.
/// PostScript 이름은 패밀리 어간만(`Menlo-Regular` → `Menlo` · [`bplist::postscript_family`]) — Terminal.app 번들 안의 비공개 글꼴
/// (SF Mono Terminal)은 nexa-font가 못 찾아 `term.font_face` 폴백으로 떨어진다. 색 구성표 · 커서 · 여백은 후속(NSColor 보관).
#[cfg(target_os = "macos")]
pub(crate) fn macos_terminal_profile() -> Option<WtProfile> {
    let plist = std::path::PathBuf::from(std::env::var_os("HOME")?)
        .join("Library/Preferences/com.apple.Terminal.plist");
    if !plist.is_file() {
        return None;
    }
    let extract = |key: &str| -> Option<String> {
        let out = std::process::Command::new("plutil")
            .args(["-extract", key, "raw", "-o", "-"])
            .arg(&plist)
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .output()
            .ok()
            .filter(|o| o.status.success())?;
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        (!s.is_empty()).then_some(s)
    };
    let profile = extract("Default Window Settings")?;
    // 프로필 이름에 `.`이 있으면 plutil 키 경로가 갈라진다 — 그런 이름은 포기(None = 설정 값).
    if profile.contains('.') {
        return None;
    }
    let b64 = extract(&format!("Window Settings.{profile}.Font"))?;
    let (ps_name, size) = bplist::parse_archived_font(&bplist::base64_decode(&b64)?)?;
    let face = bplist::postscript_family(&ps_name)?;
    Some(WtProfile {
        faces: vec![face],
        size_pt: Some(size),
        scheme: None,
        commandline: None,
        cursor_shape: None,
        cursor_height: None,
        padding: None,
        // NSFont pointSize = DIP(72 기준 논리 좌표) — WT pt처럼 ×96/72 하면 1.33배 커진다(협업 판정 10-31 §4).
        size_px: Some(size),
    })
}

#[cfg(test)]
mod tests {
    /// 명령 열기의 뒤늦은 실패 통지 + 좀비 회수(Unix · 협업 검토 10-26): `sh -c 'exit 3'` → 3초 안에 (경로, 3) · 감시 수 0 복귀 ·
    /// `sh -c 'sleep 4'`는 감시가 끝난 뒤에도 회수 스레드가 wait해 `/proc/<pid>/stat`가 Z(좀비)가 아니다.
    #[cfg(unix)]
    #[test]
    fn command_opener_reports_exit_code_and_reaps_children() {
        use std::sync::atomic::Ordering;
        let _ = take_open_failures();
        let p = Path::new("/tmp/ndir-open-test-file");
        CommandOpener::run(
            &["sh".to_string(), "-c".to_string(), "exit 3".to_string()],
            p,
        )
        .unwrap();
        let at = std::time::Instant::now();
        let mut got = Vec::new();
        while got.is_empty() && at.elapsed().as_secs() < 5 {
            std::thread::sleep(std::time::Duration::from_millis(30));
            got = take_open_failures();
        }
        assert_eq!(got, vec![(p.to_path_buf(), 3)]);
        // 늦게 끝나는 자식: 감시(3초)가 끝나도 회수된다 → 좀비 아님.
        let child = std::process::Command::new("sh")
            .args(["-c", "sleep 4"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let pid = child.id();
        watch_open_child(child, p.to_path_buf());
        std::thread::sleep(std::time::Duration::from_millis(5_500));
        assert_eq!(OPEN_WATCHERS.load(Ordering::Relaxed), 0, "감시 끝");
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
        assert!(!stat.contains(") Z "), "좀비로 남으면 안 된다: {stat}");
    }
    /// 디스크 할당 크기의 클러스터 올림(dir2 fileinfo.rs:431 시험 이식): 올림 · 딱 맞음 · 클러스터 모름 · 0바이트.
    #[test]
    fn cluster_round_up() {
        use super::round_up_cluster;
        assert_eq!(round_up_cluster(1, 4096), 4096);
        assert_eq!(round_up_cluster(4096, 4096), 4096);
        assert_eq!(round_up_cluster(4097, 4096), 8192);
        assert_eq!(round_up_cluster(123, 0), 123, "클러스터 모름 = 그대로");
        assert_eq!(round_up_cluster(0, 4096), 0, "0바이트 = 0");
    }

    /// 실제 파일의 디스크 할당 크기(이 OS 구현): 내용이 있는 파일 = 논리 크기 이상의 블록 배수 · 폴더 = 없음.
    #[test]
    fn native_size_on_disk_for_file_not_folder() {
        let dir = std::env::temp_dir().join(format!("ndir-ondisk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");
        let f = dir.join("data.bin");
        std::fs::write(&f, vec![7u8; 5000]).expect("write");
        let p = super::Platform::native();
        assert_eq!(p.disk.size_on_disk(&dir), None, "폴더 = 묻지 않는다");
        // 파일 시스템에 따라(압축 · 지연 할당) 값이 다를 수 있다 — 주면 512의 배수여야 한다.
        if let Some(used) = p.disk.size_on_disk(&f) {
            assert_eq!(used % 512, 0, "{used}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    use super::*;

    /// GAP-042 정적 가드(3-OS): winit 창을 만드는 줄(`el.create_window(`)마다 같은 파일에 `guard_taskbar_created(&win)` 호출이
    /// 하나씩 있어야 한다(주석 줄 제외 · 파일별 건수 대조). 새 창을 추가하면 생성 직후 호출도 함께 넣는다 — winit 0.30.13
    /// `TaskbarCreated` 교착을 창마다 막는 유일한 길이라서. winit을 0.31 이후로 올리면 이 시험과 호출을 함께 지운다.
    #[test]
    fn taskbar_guard_follows_every_window_creation() {
        fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
            for e in std::fs::read_dir(dir).expect("read_dir").flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push(p);
                }
            }
        }
        fn count(src: &str, needle: &str) -> usize {
            src.lines()
                .filter(|l| {
                    let t = l.trim_start();
                    !t.starts_with("//") && !t.starts_with("///") && t.contains(needle)
                })
                .count()
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        walk(&root, &mut files);
        let mut total = 0;
        let mut bad = Vec::new();
        for f in files {
            let rel = f
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let src = std::fs::read_to_string(&f).expect("read");
            // 찾는 글을 둘로 쪼개 이 줄 자신이 세어지지 않게.
            let created = count(&src, concat!("el.create_", "window("));
            let guarded = count(&src, concat!("guard_taskbar_", "created(&win)"));
            total += created;
            if created != guarded {
                bad.push(format!("{rel}: create_window {created} · guard {guarded}"));
            }
        }
        assert!(bad.is_empty(), "GAP-042 가드 누락/과잉: {bad:?}");
        assert!(
            total >= 19,
            "winit 창 생성 지점이 줄었다({total} · 기대 19) — 표를 확인"
        );
    }

    /// 콘솔 창 규칙(사용자 11-02 · docs/15 §2-3 ⑧ · CLAUDE.md §5): 앱이 띄우는 자식 프로세스는 [`quiet_command`](Windows
    /// `CREATE_NO_WINDOW`)로만 — `Command::new(` 직접 호출은 아래 표의 파일·건수뿐(주석 줄 제외). 새 호출은 `quiet_command`로 바꾸거나
    /// 표에 **사유와 함께** 등재한다(건수가 달라지면 이 시험이 막는다 — 자동 실행 경로(기동 · 셸 탐지 · 상태줄 git)도 같은 규칙).
    #[test]
    fn command_spawn_sites_are_allowlisted() {
        const ALLOW: &[(&str, usize, &str)] = &[
            (
                "bin/ndir.rs",
                1,
                "콘솔 보조 실행 파일(콘솔 서브시스템 · 표준 입출력 상속 · 창 안 생김)",
            ),
            (
                "clipboard.rs",
                1,
                "cfg(not(windows)) pbcopy/pbpaste/xclip/wl-*",
            ),
            (
                "launcher.rs",
                2,
                "런처 = 사용자가 고른 프로그램(cmd/pwsh 창이 의도) · macOS `open -a`",
            ),
            ("platform/linux.rs", 2, "Linux 전용(xdg 열기 · 터미널)"),
            ("platform/macmenu.rs", 1, "macOS 전용(다음으로 열기)"),
            (
                "platform/mod.rs",
                5,
                "quiet_command 자체 · exec_direct(unix) · gsettings/plutil(unix 전용) · 시험 sh",
            ),
            ("preview/quicklook.rs", 1, "macOS qlmanage"),
            ("selfcheck.rs", 1, "macOS qlmanage(--selfcheck = 콘솔 모드)"),
            ("theme.rs", 2, "macOS defaults · Linux gsettings"),
        ];
        fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
            for e in std::fs::read_dir(dir).expect("read_dir").flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push(p);
                }
            }
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        walk(&root, &mut files);
        let mut found = std::collections::BTreeMap::new();
        for f in files {
            let rel = f
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let n = std::fs::read_to_string(&f)
                .expect("read")
                .lines()
                .filter(|l| {
                    let t = l.trim_start();
                    // 찾는 글을 둘로 쪼개 이 줄 자신이 세어지지 않게.
                    !t.starts_with("//") && t.contains(concat!("Command::", "new("))
                })
                .count();
            if n > 0 {
                found.insert(rel, n);
            }
        }
        let expected: std::collections::BTreeMap<String, usize> = ALLOW
            .iter()
            .map(|(f, n, _)| ((*f).to_string(), *n))
            .collect();
        assert_eq!(
            found, expected,
            "Command::new 직접 호출이 표와 다르다 — quiet_command로 바꾸거나 ALLOW에 사유와 함께 등재(docs/15 §2-3 ⑧)"
        );
    }

    /// 글꼴 지정 문자열: 끝 숫자 = 크기 · 굵기 낱말 제거 · 따옴표/공백 · 크기 없음/범위 밖 = None.
    #[test]
    fn font_spec_splits_family_and_size() {
        assert_eq!(
            parse_font_spec("'Ubuntu Sans Mono 11'\n"),
            Some(("Ubuntu Sans Mono".into(), 11.0))
        );
        assert_eq!(
            parse_font_spec("DejaVu Sans Mono Bold 10.5"),
            Some(("DejaVu Sans Mono".into(), 10.5))
        );
        assert_eq!(
            parse_font_spec("Monospace Semi-Bold Italic 12"),
            Some(("Monospace".into(), 12.0))
        );
        assert_eq!(parse_font_spec("Bold 9"), Some(("Bold".into(), 9.0)));
        assert_eq!(parse_font_spec("Ubuntu Mono"), None);
        assert_eq!(parse_font_spec("Mono 200"), None);
        assert_eq!(parse_font_spec("''"), None);
        // 시험 빌드의 Linux · macOS는 프로세스를 띄우지 않는다.
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        assert_eq!(system_terminal_profile(), None);
    }

    /// macOS Terminal.app 프로필 읽기(실제 plutil · 이 PC 값에 따라 Some/None — 죽지 않고 · Some이면 이름 비지 않음 · 크기 4~200).
    #[cfg(target_os = "macos")]
    #[test]
    fn macos_terminal_profile_reads_or_is_none() {
        let p = macos_terminal_profile();
        eprintln!("macos_terminal_profile = {p:?}");
        if let Some(p) = p {
            assert_eq!(p.faces.len(), 1);
            assert!(!p.faces[0].is_empty() && !p.faces[0].contains('-'), "{p:?}");
            assert!(
                p.size_pt.is_some_and(|s| (4.0..=200.0).contains(&s)),
                "{p:?}"
            );
            assert_eq!(p.size_dip(), p.size_pt, "macOS = pointSize가 곧 DIP");
        }
    }

    /// 드래그 수식키 매핑(순수 · MC/DC): Windows/Linux = (Ctrl, Shift) · alt 무관 / macOS = (Option, Cmd) · shift 무관.
    #[test]
    fn drag_mods_follow_os_rules() {
        for (primary, shift, alt) in [
            (false, false, false),
            (true, false, false),
            (false, true, false),
            (false, false, true),
            (true, true, true),
        ] {
            let got = drag_mods(primary, shift, alt);
            let want = if cfg!(target_os = "macos") {
                (alt, primary)
            } else {
                (primary, shift)
            };
            assert_eq!(got, want, "primary={primary} shift={shift} alt={alt}");
        }
    }

    /// macOS 포인터 조회(실제 CG · 헤드리스 CI에서도 Some · 좌표는 음수가 아니거나 다중 화면이면 음수 가능 → 죽지 않음만).
    #[cfg(target_os = "macos")]
    #[test]
    fn macos_pointer_state_is_available() {
        let p = pointer_state();
        assert!(p.is_some(), "{p:?}");
    }

    /// 글꼴 크기 단위(순수): WT pt 12 → 16 DIP · macOS pointSize 14(= size_px) → 14 DIP · 둘 다 없음 → None.
    #[test]
    fn wt_profile_size_dip_units() {
        let base = WtProfile {
            faces: vec![],
            size_pt: None,
            scheme: None,
            commandline: None,
            cursor_shape: None,
            cursor_height: None,
            padding: None,
            size_px: None,
        };
        assert_eq!(base.size_dip(), None);
        let wt = WtProfile {
            size_pt: Some(12.0),
            ..base.clone()
        };
        assert_eq!(wt.size_dip(), Some(16.0));
        let mac = WtProfile {
            size_pt: Some(14.0),
            size_px: Some(14.0),
            ..base
        };
        assert_eq!(mac.size_dip(), Some(14.0));
    }

    fn spec(p: &str) -> ShellSpec {
        ShellSpec {
            program: PathBuf::from(p),
            args: vec![],
            label: p.to_string(),
        }
    }

    /// XDG 템플릿 폴더 해석 · 사용자 템플릿 폴더 목록(숨김 제외 · 이름순 · 라벨/확장자).
    #[test]
    fn xdg_templates_and_user_templates() {
        let home = Path::new("/home/u");
        assert_eq!(
            xdg_templates_dir(
                "XDG_DESKTOP_DIR=\"$HOME/Desktop\"\nXDG_TEMPLATES_DIR=\"$HOME/Templates\"\n",
                home
            ),
            Some(PathBuf::from("/home/u/Templates"))
        );
        assert_eq!(
            xdg_templates_dir("XDG_TEMPLATES_DIR=\"/srv/tpl\"", home),
            Some(PathBuf::from("/srv/tpl"))
        );
        assert_eq!(xdg_templates_dir("# nothing", home), None);
        let d = std::env::temp_dir().join(format!("ndir-tpl-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("Letter.docx"), b"x").unwrap();
        std::fs::write(d.join(".hidden.txt"), b"x").unwrap();
        std::fs::write(d.join("a-note.md"), b"x").unwrap();
        let t = UserTemplates::new(vec![d.clone(), d.join("missing")]).list();
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].label.as_str(), t[0].ext.as_str()), ("a-note", "md"));
        assert_eq!(t[1].label, "Letter");
        assert!(matches!(&t[1].source, TemplateSource::Copy(p) if p == &d.join("Letter.docx")));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// 순수 판정: 존재하는 첫 후보 · 전부 없으면 None · 순서 보존.
    #[test]
    fn pick_shell_prefers_first_existing() {
        let c = [spec("pwsh"), spec("powershell"), spec("cmd")];
        let only_cmd = |p: &Path| p == Path::new("cmd");
        assert_eq!(
            pick_shell(&c, &only_cmd).map(|s| s.label),
            Some("cmd".into())
        );
        let all = |_: &Path| true;
        assert_eq!(pick_shell(&c, &all).map(|s| s.label), Some("pwsh".into()));
        let none = |_: &Path| false;
        assert!(pick_shell(&c, &none).is_none());
    }

    /// 폴링 감시자: 파일이 생기면 그 폴더만 보고 · 같은 집합 재지정은 스냅숏을 보존 · 집합이 바뀌면 다시.
    #[test]
    fn poll_watcher_reports_changed_dirs_only() {
        let base = std::env::temp_dir().join(format!("ndir-watch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (a, b) = (base.join("a"), base.join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let mut w = PollWatcher::default();
        w.watch(&[a.clone(), b.clone()]);
        assert!(w.poll().is_empty(), "변화 없음");
        std::fs::write(a.join("x.txt"), b"1").unwrap();
        assert_eq!(w.poll(), vec![a.clone()]);
        assert!(w.poll().is_empty(), "한 번 보고하면 끝");
        w.watch(&[a, b.clone()]);
        std::fs::write(b.join("y.txt"), b"1").unwrap();
        assert_eq!(w.poll(), vec![b]);
        let _ = std::fs::remove_dir_all(&base);
    }

    /// 폴링 감시자 워커(10-18): 스냅숏은 스레드가 재고 `poll`은 결과만 수거한다 — 변화는 한 틱 뒤에 보고 · 같은 집합
    /// 재지정은 스냅숏 보존 · 집합이 바뀌면 다시(동기판과 같은 규약).
    #[test]
    fn poll_watcher_worker_reports_changes_without_blocking() {
        let base = std::env::temp_dir().join(format!("ndir-watchw-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (a, b) = (base.join("a"), base.join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let mut w = PollWatcher::with_worker();
        assert!(w.worker.is_some());
        w.watch(&[a.clone(), b.clone()]);
        // 보고가 올 때까지 폴링(5 s 한도) → 그 뒤 **조용해질 때까지**(연속 3회 빈 보고) 더 수거해 돌려준다. 쓰기와 재기가 겹치면
        // (mtime은 옛것 · 개수는 새것) 같은 폴더가 한 번 더 보고될 수 있다(동기판엔 없던 겹침 · 재열람 1회 — 해롭지 않다).
        let collect = |w: &mut PollWatcher| {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
            let mut got: Vec<PathBuf> = Vec::new();
            let mut quiet = 0;
            while std::time::Instant::now() < deadline {
                let v = w.poll();
                if v.is_empty() {
                    quiet += 1;
                    if !got.is_empty() && quiet >= 3 {
                        break;
                    }
                } else {
                    quiet = 0;
                    got.extend(v);
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            got.dedup();
            got
        };
        // 첫 재기 뒤에도 변화 없음.
        let _ = w.poll();
        std::thread::sleep(std::time::Duration::from_millis(100));
        assert!(w.poll().is_empty(), "변화 없음");
        std::fs::write(a.join("x.txt"), b"1").unwrap();
        assert_eq!(
            collect(&mut w),
            vec![a.clone()],
            "a만 · b는 보고되지 않는다"
        );
        std::thread::sleep(std::time::Duration::from_millis(100));
        assert!(w.poll().is_empty(), "조용해진 뒤엔 더 보고하지 않는다");
        w.watch(&[a, b.clone()]);
        std::fs::write(b.join("y.txt"), b"1").unwrap();
        assert_eq!(collect(&mut w), vec![b], "같은 집합 재지정은 스냅숏 보존");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// 운영 플랫폼: 이 OS의 기본 셸이 **있고 존재하는 파일**이다 · 미구현 포트는 Unsupported(패닉 아님).
    #[test]
    fn native_has_a_shell_and_unsupported_ports_say_so() {
        let p = Platform::native();
        let sh = p.shell.default_shell().expect("default shell");
        assert!(sh.program.is_file(), "{:?}", sh.program);
        assert_eq!(
            p.trash.trash(&[]),
            Ok(0),
            "빈 목록 = 0(3-OS 휴지통 구현 존재)"
        );
        // Windows = 셸 메뉴 · Linux = 앱 연결 메뉴 · macOS = LaunchServices 메뉴(10-31)(빈 입력 = 빈 목록) · 그 밖 = Unsupported.
        if cfg!(any(windows, unix)) {
            assert_eq!(
                p.ctxmenu.items(&[]).map(|v| v.len()),
                Ok(0),
                "메뉴 포트 있음(빈 입력 = 빈 목록)"
            );
        } else {
            assert!(matches!(
                p.ctxmenu.items(&[]),
                Err(PlatformError::Unsupported(_))
            ));
        }
        assert!(p.log.is_none());
        let cwd = std::env::current_dir().unwrap();
        let (total, free) = p.disk.space(&cwd).expect("drive space (3-OS)");
        assert!(total >= free && total > 0);
    }

    /// Windows Terminal settings.json 해석: 주석 허용 · 기본 프로필 > defaults > 내장 기본(12pt) · 글꼴 목록은 쉼표 순서 · 옛 키.
    #[test]
    fn wt_settings_parse_default_profile() {
        let text = r#"{
            // 주석 한 줄
            "defaultProfile": "{574e775e-4f2a-5b96-ac1e-a2962a402336}",
            "profiles": {
                "defaults": { "font": { "face": "D2Coding, JetBrainsMono Nerd Font" }, "opacity": 80 },
                "list": [
                    { "guid": "{0caa0dad-35be-5f56-a8ff-afceeeaa6101}", "name": "cmd", "font": { "size": 9 } },
                    /* 기본 프로필 */
                    { "guid": "{574E775E-4F2A-5B96-AC1E-A2962A402336}", "name": "PowerShell", "colorScheme": "One Half Dark" }
                ]
            },
            "url": "https://example.com/a//b"
        }"#;
        let p = parse_wt_settings(text).expect("profile");
        assert_eq!(p.faces, ["D2Coding", "JetBrainsMono Nerd Font"]);
        assert_eq!(
            p.size_pt,
            Some(12.0),
            "지정 없음 = Windows Terminal 기본 12pt"
        );
        assert_eq!(p.scheme.as_deref(), Some("One Half Dark"));
        assert_eq!(p.commandline, None);
        // 프로필 값이 defaults보다 우선 · 옛 키.
        let old = r#"{"defaultProfile":"x","profiles":[{"name":"x","fontFace":"Consolas","fontSize":10,"commandline":"cmd.exe /k"}]}"#;
        let p = parse_wt_settings(old).expect("old format");
        assert_eq!(
            (p.faces.as_slice(), p.size_pt),
            (&["Consolas".to_string()][..], Some(10.0))
        );
        assert_eq!(p.commandline.as_deref(), Some("cmd.exe /k"));
        assert!(parse_wt_settings("not json").is_none());
        assert!(parse_wt_settings("{}").is_none(), "profiles 없음");
    }

    /// `NDIR_FAKE_CLIPBOARD` 값 해석(없음 · 빈 값 · 0 = 꺼짐) + 프로세스 안 파일 클립보드는 쓴 것을 그대로 돌려준다.
    #[test]
    fn fake_clipboard_switch_and_memory_files() {
        use std::ffi::OsStr;
        assert!(!fake_clipboard_value(None));
        assert!(!fake_clipboard_value(Some(OsStr::new(""))));
        assert!(!fake_clipboard_value(Some(OsStr::new("0"))));
        assert!(fake_clipboard_value(Some(OsStr::new("1"))));
        let m = MemoryFiles::default();
        assert_eq!(m.read_files(), None);
        m.write_files(&[PathBuf::from("a.txt")], true).unwrap();
        assert_eq!(m.read_files(), Some((vec![PathBuf::from("a.txt")], true)));
    }

    /// 휴지통 판정(T-135 MC/DC): 결과 경로가 있으면 그대로 · 없거나 오류여도 원본이 사라졌으면 옮겨진 것 · 원본이 남았을 때만 폴백.
    #[test]
    fn trash_outcome_decides_by_original_presence() {
        let t = PathBuf::from("/x/.Trash/a");
        assert_eq!(
            trash_outcome(Ok(Some(t.clone())), false),
            TrashOutcome::Trashed(Some(t.clone()))
        );
        assert_eq!(
            trash_outcome(Ok(Some(t.clone())), true),
            TrashOutcome::Trashed(Some(t))
        );
        assert_eq!(trash_outcome(Ok(None), false), TrashOutcome::Trashed(None));
        assert_eq!(trash_outcome(Err(()), false), TrashOutcome::Trashed(None));
        assert_eq!(trash_outcome(Ok(None), true), TrashOutcome::Fallback);
        assert_eq!(trash_outcome(Err(()), true), TrashOutcome::Fallback);
    }
}

/// PTY 환경 차단(T-107 · MC/DC): NO_COLOR · CLAUDECODE · CLAUDE_* 는 막고 · PATH · CLAUDE(접두 아님) · NO_COLORS(다른 이름)는 둔다 ·
/// `pty_env`는 지금 환경에서 그것들만 뺀다.
#[cfg(test)]
mod pty_env_tests {
    use super::*;

    #[test]
    fn blocklist_rules_and_env_filter() {
        assert!(pty_env_blocked("NO_COLOR"));
        assert!(pty_env_blocked("CLAUDECODE"));
        assert!(pty_env_blocked("CLAUDE_CODE_SESSION_ID"));
        assert!(!pty_env_blocked("PATH"));
        assert!(!pty_env_blocked("CLAUDE"));
        assert!(!pty_env_blocked("NO_COLORS"));
        assert!(!pty_env_blocked("no_color"));
        std::env::set_var("NDIR_PTY_ENV_PROBE", "1");
        let env = pty_env();
        assert!(env.iter().any(|(k, _)| k == "NDIR_PTY_ENV_PROBE"));
        assert!(!env
            .iter()
            .any(|(k, _)| k.to_str().is_some_and(pty_env_blocked)));
        std::env::remove_var("NDIR_PTY_ENV_PROBE");
    }
}

// ───────────────────────── 창 투명도(T-102 · NEW-013 · DR-22)

/// 지금 적용할 투명도(%) — 새로 만드는 창도 이 값을 쓴다(호스트가 설정 유효값으로 갱신 · 성능 향상 모드 = 0).
static OPACITY_PCT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// 투명도 상한(%) — 그 이상은 창이 거의 안 보여 다시 끌 수 없게 된다(DR-22 0~90).
pub(crate) const OPACITY_MAX_PCT: i64 = 90;

/// 투명도(%) → 불투명도 0~255(순수 · 0 % = 255 · 90 % = 25 · 범위 밖은 클램프).
pub(crate) fn opacity_alpha(pct: i64) -> u8 {
    let p = pct.clamp(0, OPACITY_MAX_PCT);
    (255 - (255 * p + 50) / 100) as u8
}

/// 투명도(%)를 기억한다 — 이후 [`apply_window_opacity`]가 쓴다.
pub(crate) fn set_opacity_pct(pct: i64) {
    let p = pct.clamp(0, OPACITY_MAX_PCT) as u8;
    OPACITY_PCT.store(p, std::sync::atomic::Ordering::Relaxed);
}

/// 기억된 투명도(%).
pub(crate) fn opacity_pct() -> u8 {
    OPACITY_PCT.load(std::sync::atomic::Ordering::Relaxed)
}

/// 창에 기억된 투명도를 적용한다(창 전체 OS 합성) — Windows = 레이어드 창 알파(`WS_EX_LAYERED` + `SetLayeredWindowAttributes`) ·
/// macOS = 창 틀 뷰 알파(창 알파는 1.0 유지 = 캡처 도구가 창으로 인식 · 12-22) · X11(XWayland 포함) = `_NET_WM_WINDOW_OPACITY`(합성 WM이 반영) · Wayland 네이티브 =
/// `Err(Unsupported)`(호출부는 조용히 넘긴다 — 앱은 기본 X11 창).
pub(crate) fn apply_window_opacity(w: &winit::window::Window) -> Result<(), PlatformError> {
    apply_window_opacity_pct(w, i64::from(opacity_pct()))
}

/// GAP-042: 창을 만든 직후 `TaskbarCreated` 교착 우회 서브클래스를 단다(Windows · [`wintaskbar`]) — winit 0.30.13이 이 메시지를
/// 창 상태 잠금을 쥔 채 처리하다 테마 변경 재진입으로 영구 대기하는 결함을 앱 쪽에서 막는다(사용자 11-04 ⓑ · 포크 없음). winit 창을
/// 만드는 **모든** 곳(`el.create_window`)이 바로 뒤에 부른다(정적 가드 `taskbar_guard_follows_every_window_creation`). 다른 OS =
/// `Err(Unsupported)`(호출부는 조용히 넘긴다). 제거 조건 = winit #4563이 든 판(0.31 이후)으로 올릴 때.
pub(crate) fn guard_taskbar_created(w: &winit::window::Window) -> Result<(), PlatformError> {
    #[cfg(windows)]
    {
        let Some(h) = crate::winfocus::hwnd(w) else {
            return Err(PlatformError::Unsupported("taskbar guard"));
        };
        if wintaskbar::install(h) {
            Ok(())
        } else {
            Err(PlatformError::Failed("SetWindowSubclass".into()))
        }
    }
    #[cfg(not(windows))]
    {
        let _ = w;
        Err(PlatformError::Unsupported("taskbar guard"))
    }
}

/// 창에 **지정한** 투명도(%)를 적용한다 — 메인 창의 포커스별 값(T-199 · `window.transparency` / `window.transparency_blur`).
pub(crate) fn apply_window_opacity_pct(
    w: &winit::window::Window,
    pct: i64,
) -> Result<(), PlatformError> {
    let alpha = opacity_alpha(pct);
    #[cfg(windows)]
    {
        use ::windows::Win32::Foundation::{COLORREF, HWND};
        use ::windows::Win32::UI::WindowsAndMessaging::{
            GetWindowLongPtrW, SetLayeredWindowAttributes, SetWindowLongPtrW, GWL_EXSTYLE,
            LWA_ALPHA, WS_EX_LAYERED,
        };
        let Some(h) = crate::winfocus::hwnd(w) else {
            return Err(PlatformError::Unsupported("window opacity"));
        };
        let hwnd = HWND(h as *mut core::ffi::c_void);
        // SAFETY: 살아 있는 winit 창의 HWND · 확장 스타일 읽고 쓰기 · 레이어드 속성은 알파만.
        unsafe {
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let layered = WS_EX_LAYERED.0 as isize;
            if alpha == 255 {
                // 불투명 = 레이어드를 떼어 종전 그대로(합성 비용 0).
                if ex & layered != 0 {
                    SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex & !layered);
                }
                return Ok(());
            }
            if ex & layered == 0 {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | layered);
            }
            SetLayeredWindowAttributes(hwnd, COLORREF(0), alpha, LWA_ALPHA)
                .map_err(|e| PlatformError::Failed(e.to_string()))
        }
    }
    #[cfg(target_os = "macos")]
    {
        crate::winfocus::set_alpha(w, f64::from(alpha) / 255.0)
            .then_some(())
            .ok_or(PlatformError::Unsupported("window opacity"))
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let Some(id) = crate::winfocus::x11_window_id(w) else {
            return Err(PlatformError::Unsupported("window opacity (Wayland)"));
        };
        x11_set_opacity(id, alpha).map_err(|e| PlatformError::Failed(e.to_string()))
    }
}

/// X11 `_NET_WM_WINDOW_OPACITY`(CARDINAL · 0xFFFFFFFF = 불투명 · 불투명이면 속성을 지운다) — **지속 연결 + 동기 확인**(`check()` 왕복).
/// 11-01 Linux 실기(GNOME 50.1 · XWayland)로 확정한 결함: 종전엔 매번 새 연결을 열어 쓰고 flush 직후 닫았는데, 연결 종료가 버퍼의 요청 처리와
/// 경합해 쓰기가 가끔 **버려졌다**(상태는 맞는데 투명도만 틀린 채 유지 · Alt+Tab처럼 빠른 전환에서 잦음). 같은 연결에서 응답을 기다린 뒤에는
/// 36/36 반영(계측 빌드 실측) → 연결을 하나 열어 두고 요청마다 `check()`로 처리를 확인한다.
#[cfg(all(unix, not(target_os = "macos")))]
fn x11_set_opacity(win: u32, alpha: u8) -> Result<(), Box<dyn std::error::Error>> {
    x11_link::set_opacity(win, alpha)
}

/// X11 보조 연결(투명도 속성 쓰기 · T-199): 프로세스에 하나 · 처음 쓸 때 연다 · 요청이 실패하면(X 재시작 · 끊김) 버리고 다음에 다시 연다 ·
/// 열 수 없으면(X 없음 · Wayland 네이티브) 오류. root 이벤트 구독 없음(소비하지 않는 이벤트가 큐에 쌓이지 않게 · 협업 지적 11-01).
#[cfg(all(unix, not(target_os = "macos")))]
mod x11_link {
    use std::sync::Mutex;
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, PropMode};
    use x11rb::rust_connection::RustConnection;
    use x11rb::wrapper::ConnectionExt as _;

    struct Link {
        conn: RustConnection,
        opacity: u32,
    }

    static LINK: Mutex<Option<Link>> = Mutex::new(None);

    fn open() -> Result<Link, Box<dyn std::error::Error>> {
        let (conn, _) = x11rb::connect(None)?;
        let opacity = conn
            .intern_atom(false, b"_NET_WM_WINDOW_OPACITY")?
            .reply()?
            .atom;
        Ok(Link { conn, opacity })
    }

    fn write(l: &Link, win: u32, alpha: u8) -> Result<(), Box<dyn std::error::Error>> {
        if alpha == 255 {
            l.conn.delete_property(win, l.opacity)?.check()?;
        } else {
            let v = u32::from(alpha) * 0x0101_0101;
            l.conn
                .change_property32(PropMode::REPLACE, win, l.opacity, AtomEnum::CARDINAL, &[v])?
                .check()?;
        }
        // 진단(`NDIR_TRACE_IME=1`): 되읽어 확인 — 11-01 원인 판정에 쓴 줄 · 유지.
        if crate::input::trace_ime() {
            let back = l
                .conn
                .get_property(false, win, l.opacity, AtomEnum::CARDINAL, 0, 1)?
                .reply()?
                .value32()
                .and_then(|mut v| v.next());
            eprintln!("[focus] x11 opacity write alpha={alpha} readback={back:?}");
        }
        Ok(())
    }

    pub(super) fn set_opacity(win: u32, alpha: u8) -> Result<(), Box<dyn std::error::Error>> {
        let mut guard = LINK.lock().map_err(|_| "X11 link poisoned")?;
        if guard.is_none() {
            *guard = Some(open()?);
        }
        let Some(l) = guard.as_ref() else {
            return Err("no X11 connection".into());
        };
        match write(l, win, alpha) {
            Ok(()) => Ok(()),
            Err(e) => {
                // 끊긴 연결은 버린다 — 다음 호출이 다시 연다(X 재시작 · 소켓 오류).
                *guard = None;
                Err(e)
            }
        }
    }
}

// ───────────────────────── 클립보드 가상 파일 붙여넣기(T-147 ② · Windows `winvirtual` · 다른 OS = 없음)

/// 붙여넣기 계획(UI 스레드에서 만든다 · 워커가 소비). 다른 OS에는 가상 파일 클립보드가 없다.
pub(crate) struct VPastePlan {
    #[cfg(windows)]
    inner: winvirtual::VPastePlan,
    /// 생성될 최상위 경로(완료 뒤 실행 취소 기록 · 재열람).
    pub(crate) roots: Vec<PathBuf>,
    /// 항목 수(폴더 포함 · 진행 "n/m").
    pub(crate) items: usize,
}

/// OS 클립보드에 가상 파일(FileGroupDescriptorW)이 있으면 `dest_dir` 기준 계획 — 없거나 Windows가 아니면 `None`. 실 클립보드를 읽으므로
/// 가짜 클립보드 모드(`NDIR_FAKE_CLIPBOARD` · 시험)에서는 부르지 않는다(호출부가 거른다).
pub(crate) fn vpaste_plan(dest_dir: &Path) -> Option<VPastePlan> {
    #[cfg(windows)]
    {
        let inner = winvirtual::plan_clipboard_paste(dest_dir)?;
        let roots = inner.roots.clone();
        let items = inner.ops.len();
        Some(VPastePlan {
            inner,
            roots,
            items,
        })
    }
    #[cfg(not(windows))]
    {
        let _ = dest_dir;
        None
    }
}

/// 계획 실행(워커 스레드): 항목마다 `(index, ok)` · 끝 = 채널 닫힘 · `cancel` = 남은 항목 건너뜀.
pub(crate) fn vpaste_run(
    plan: VPastePlan,
    tx: std::sync::mpsc::Sender<(usize, bool)>,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
) {
    #[cfg(windows)]
    {
        let _ = winvirtual::run_virtual_paste(plan.inner, tx, cancel);
    }
    #[cfg(not(windows))]
    {
        let _ = (plan, tx, cancel);
    }
}
