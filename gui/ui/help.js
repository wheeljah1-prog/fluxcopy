'use strict';
// Help topics shown in the Help window (F1). Bodies are static HTML written here.
window.HELP = {
  ko: [
    { t: '처음 사용하기', k: '시작 방법 순서 사용법', b: `
      <ul><li><b>원본</b>에 복사할 파일이나 폴더를 넣습니다. 버튼으로 고르거나 창에 끌어 놓으면 됩니다.</li>
      <li><b>대상 폴더</b>에서 복사할 위치를 고릅니다.</li>
      <li><b>복사 시작</b>을 누릅니다. 폴더는 대상 폴더 안에 같은 이름으로 통째로 복사됩니다.</li></ul>` },
    { t: '파일 끌어 놓기', k: '드래그 드롭 탐색기 추가', b: `
      <p>탐색기에서 파일이나 폴더를 FluxCopy 창 아무 곳에 끌어 놓으면 원본 목록에 추가됩니다. 목록에서 빼려면 항목 오른쪽의 ×를 누릅니다.</p>` },
    { t: '같은 이름의 파일이 이미 있을 때', k: '충돌 덮어쓰기 건너뛰기 새것 중복', b: `
      <ul><li><b>건너뛰기</b>(기본): 대상에 있는 파일은 그대로 둡니다.</li>
      <li><b>덮어쓰기</b>: 원본으로 바꿉니다.</li>
      <li><b>원본이 더 새것일 때만</b>: 원본의 수정 시간이 더 최근일 때만 바꿉니다. 백업을 갱신할 때 좋습니다.</li></ul>` },
    { t: '복사 후 검증이란?', k: '검증 해시 xxhash blake3 sha256 무결성 자동 확인', b: `
      <p>복사한 파일을 메모리가 아닌 드라이브에서 직접 다시 읽어 원본과 똑같은지 비교합니다. 그래서 USB 등에 실제로 잘못 기록된 경우도 잡아냅니다.</p>
      <ul><li><b>자동</b>(권장): USB·외장 하드·네트워크 드라이브로 복사할 때만 검증합니다. 같은 PC의 SSD끼리는 건너뛰어 빠르게 끝냅니다.</li>
      <li>꼭 확인해야 하는 중요한 자료라면 xxHash3(빠름), BLAKE3, SHA-256(가장 널리 쓰임) 중 하나를 고르세요.</li>
      <li>검증을 켜면 작은 파일이 많을 때 시간이 더 걸립니다.</li></ul>` },
    { t: '제외할 항목 쓰는 법', k: '제외 패턴 필터 와일드카드 무시', b: `
      <p>쉼표로 구분해 적습니다. 파일 이름이나 폴더 경로에 맞으면 복사하지 않습니다.</p>
      <ul><li><code>*.tmp</code> — 확장자가 .tmp인 파일</li>
      <li><code>node_modules</code> — 이 이름의 폴더 전체</li>
      <li><code>Thumbs.db, *.bak</code> — 여러 개를 함께</li></ul>` },
    { t: '취소하고 나중에 이어서 복사하기', k: '취소 중단 이어하기 재개 resume 끊김', b: `
      <p>복사 중에 <b>취소</b>를 누르거나 PC가 꺼져도, <b>같은 원본과 대상</b>으로 다시 시작하면 멈춘 곳부터 이어서 복사합니다. 이미 끝난 파일은 건너뛰고, 큰 파일은 받던 부분부터 이어 씁니다.</p>
      <p>복사 중인 큰 파일은 <code>.fluxpart</code>라는 임시 이름으로 보이다가 끝나면 원래 이름으로 바뀝니다.</p>` },
    { t: '일부 파일이 실패했을 때', k: '실패 오류 에러 사용 중 잠김 권한', b: `
      <p>결과 화면의 <b>실패한 파일</b>을 펼치면 파일과 이유가 나옵니다.</p>
      <ul><li><b>다른 프로세스가 사용 중</b>: 그 파일을 연 프로그램을 닫고 다시 시작하세요. 잠깐 잠긴 파일은 자동으로 3번까지 다시 시도합니다.</li>
      <li><b>액세스 거부</b>: 권한이 없는 위치입니다. 다른 대상 폴더를 고르세요.</li>
      <li>다시 시작하면 성공한 파일은 건너뛰고 실패한 것만 다시 복사합니다.</li></ul>` },
    { t: '더 빠르게 복사하려면', k: '속도 느림 빠르게 성능 백신 디펜더', b: `
      <ul><li>FluxCopy는 드라이브 종류(SSD·하드디스크·USB·네트워크)를 알아내 동시에 복사할 개수를 자동으로 맞춥니다.</li>
      <li>작은 파일이 아주 많으면 Windows 보안(백신)이 파일마다 검사해서 느려질 수 있습니다.</li>
      <li>같은 하드디스크 안에서 복사하면 읽기와 쓰기가 겹쳐 느립니다. 가능하면 다른 드라이브로 복사하세요.</li></ul>` },
    { t: '언어 바꾸기', k: '언어 language english 한국어 영어', b: `
      <p>오른쪽 위 지구본 메뉴에서 고릅니다. 고른 언어는 기억되어 다음에도 그대로 뜹니다.</p>` },
    { t: '명령줄에서 쓰기', k: '명령줄 cli 터미널 스크립트 자동화 배치', b: `
      <p>같은 엔진을 명령줄 도구 <code>fluxcopy</code>로도 쓸 수 있습니다.</p>
      <ul><li><code>fluxcopy copy D:\\사진 E:\\백업</code></li>
      <li><code>fluxcopy copy D:\\작업 E:\\백업 --on-conflict newer -x *.tmp</code></li>
      <li><code>fluxcopy hash 파일.zip</code> — 파일의 해시 값 출력</li></ul>` },
  ],
  en: [
    { t: 'Getting started', k: 'start how to steps use', b: `
      <ul><li>Put the files or folders to copy in <b>Sources</b>: use the buttons or drop them on the window.</li>
      <li>Choose where to copy to in <b>Destination folder</b>.</li>
      <li>Press <b>Start copying</b>. A folder is copied whole, under its own name, into the destination.</li></ul>` },
    { t: 'Drag and drop', k: 'drag drop explorer add', b: `
      <p>Drop files or folders from File Explorer anywhere on the FluxCopy window to add them. Press × next to an item to remove it.</p>` },
    { t: 'When a file already exists', k: 'conflict overwrite skip newer duplicate', b: `
      <ul><li><b>Skip it</b> (default): the file in the destination is left alone.</li>
      <li><b>Overwrite it</b>: it is replaced with the source.</li>
      <li><b>Only if the source is newer</b>: replaced only when the source was modified more recently. Handy for updating a backup.</li></ul>` },
    { t: 'What is verification?', k: 'verify hash xxhash blake3 sha256 integrity automatic check', b: `
      <p>Each copied file is read back from the drive itself, not from memory, and compared with the source, so data that reached a USB stick damaged is caught too.</p>
      <ul><li><b>Automatic</b> (recommended): verifies only when copying to USB, external or network drives. Local SSD to SSD skips it to finish fast.</li>
      <li>For data you must be sure of, pick xxHash3 (fast), BLAKE3 or SHA-256 (most widely used).</li>
      <li>Verification takes longer when there are many small files.</li></ul>` },
    { t: 'Excluding files', k: 'exclude pattern filter wildcard ignore', b: `
      <p>Separate patterns with commas. Anything whose name or folder path matches is not copied.</p>
      <ul><li><code>*.tmp</code> — files ending in .tmp</li>
      <li><code>node_modules</code> — that whole folder</li>
      <li><code>Thumbs.db, *.bak</code> — several at once</li></ul>` },
    { t: 'Cancel now, continue later', k: 'cancel stop resume continue interrupted', b: `
      <p>If you press <b>Cancel</b> or the PC shuts down, start again with the <b>same sources and destination</b> and the copy continues where it stopped. Finished files are skipped and large files carry on from where they were.</p>
      <p>A large file being copied shows as <code>.fluxpart</code> and gets its real name when done.</p>` },
    { t: 'Some files failed', k: 'failed error in use locked access denied permission', b: `
      <p>Open <b>failed files</b> in the result to see each file and why.</p>
      <ul><li><b>Used by another process</b>: close the program that has it open and start again. Briefly locked files are retried up to 3 times automatically.</li>
      <li><b>Access denied</b>: you lack permission there; choose another destination.</li>
      <li>Starting again skips what succeeded and copies only what failed.</li></ul>` },
    { t: 'Copying faster', k: 'speed slow fast performance antivirus defender', b: `
      <ul><li>FluxCopy detects the drive type (SSD, hard disk, USB, network) and sets how many files to copy at once.</li>
      <li>With very many small files, Windows Security scans each one, which can slow things down.</li>
      <li>Copying within one hard disk is slow because reads and writes compete; use another drive when you can.</li></ul>` },
    { t: 'Changing the language', k: 'language english korean 한국어', b: `
      <p>Use the globe menu at the top right. Your choice is remembered.</p>` },
    { t: 'Using the command line', k: 'command line cli terminal script automation batch', b: `
      <p>The same engine is available as the <code>fluxcopy</code> command.</p>
      <ul><li><code>fluxcopy copy D:\\Photos E:\\Backup</code></li>
      <li><code>fluxcopy copy D:\\Work E:\\Backup --on-conflict newer -x *.tmp</code></li>
      <li><code>fluxcopy hash file.zip</code> — print a file's hash</li></ul>` },
  ],
};
