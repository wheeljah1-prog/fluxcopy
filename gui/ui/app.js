'use strict';

// ---------- Text (Korean / English) ----------
const STR = {
  ko: {
    tagline: '빠르고, 검증되고, 중단돼도 이어지는 복사',
    help: '도움말',
    close: '닫기',
    helpSearch: '도움말 검색 (예: 검증, 이어서, 제외)',
    helpEmpty: (q) => `"${q}"에 대한 도움말이 없습니다.`,
    quickMany: (first, rest) => `${first} 외 ${rest}개`,
    errSamePlace: (src, dest) => `${src}은(는) 이미 ${dest} 폴더에 있습니다. 다른 대상 폴더를 고르세요.`,
    errInside: (dest, src) => `대상 ${dest}이(가) 원본 ${src} 안에 있어 복사할 수 없습니다.`,
    errSource: (src) => `원본을 읽을 수 없습니다: ${src}`,
    errSameName: (a, b) => `${a}와(과) ${b}의 이름이 같아 같은 곳에 겹쳐 쓰게 됩니다. 따로 나눠 복사하세요.`,
    errDriveRoot: (src) => `드라이브 전체(${src}) 복사는 아직 지원하지 않습니다. 안의 폴더를 골라 주세요.`,
    queued: (n) => `다음 복사 ${n}개가 기다리고 있습니다.`,
    runQueued: (n) => `기다리는 복사 ${n}개 시작`,
    cutNote: '잘라내기(이동)는 아직 지원하지 않아 복사만 합니다. 원본은 그대로 남습니다.',
    clipboardEmpty: '클립보드에 복사한 파일이 없습니다. 탐색기에서 파일을 복사(Ctrl+C)한 뒤 다시 「FluxCopy로 붙여넣기」를 고르세요.',
    sources: '원본',
    addFiles: '파일 추가',
    addFolders: '폴더 추가',
    clearAll: '모두 지우기',
    dropTitle: '파일이나 폴더를 여기에 끌어 놓으세요',
    dropSub: '또는 위 버튼으로 추가합니다',
    dest: '대상 폴더',
    destPlaceholder: '복사할 위치를 고르세요',
    browse: '찾아보기',
    options: '옵션',
    conflict: '같은 이름의 파일이 있으면',
    conflictSkip: '건너뛰기',
    conflictOverwrite: '덮어쓰기',
    conflictNewer: '원본이 더 새것일 때만 덮어쓰기',
    verify: '복사 후 검증',
    verifyAuto: '자동 (권장)',
    verifyNone: '안 함',
    exclude: '제외할 항목',
    excludeHint: '쉼표로 구분, 예: *.tmp, node_modules',
    start: '복사 시작',
    needSources: '복사할 파일이나 폴더를 먼저 추가하세요.',
    needDest: '대상 폴더를 고르세요.',
    scanning: '파일 목록을 만드는 중…',
    copying: '복사 중',
    cancel: '취소',
    cancelling: '취소하는 중…',
    remaining: '남은 시간',
    doneTitle: '복사를 마쳤습니다',
    partialTitle: '일부 파일을 복사하지 못했습니다',
    cancelTitle: '복사를 취소했습니다',
    cancelSub: '같은 원본과 대상으로 다시 시작하면 멈춘 곳부터 이어서 복사합니다.',
    errorTitle: '복사를 시작하지 못했습니다',
    newJob: '새 작업',
    copied: '복사',
    skipped: '건너뜀',
    failed: '실패',
    excluded: '제외',
    failuresTitle: (n) => `실패한 파일 ${n}개`,
    items: (n) => `${n}개 항목`,
    folders: (n) => `폴더 ${n}개`,
    files: (n) => `파일 ${n}개`,
    countOf: (a, b) => `${a} / ${b}개`,
    remove: '목록에서 빼기',
    missing: '찾을 수 없음',
    storage: { ssd: 'SSD', hdd: '하드디스크', removable: '이동식 드라이브', network: '네트워크 드라이브', unknown: '종류를 알 수 없는 드라이브' },
    destHint: (kind, on) => on ? `${kind} · 자동 검증이 켜집니다` : `${kind} · 자동 검증은 꺼집니다 (같은 PC의 SSD)`,
    verified: (a, auto) => `${a} 검증${auto ? ' (자동)' : ''}`,
    notVerified: (auto) => `검증 안 함${auto ? ' (자동)' : ''}`,
    duration: (s) => s < 60 ? `${Math.max(1, Math.round(s))}초` : `${Math.floor(s / 60)}분 ${Math.round(s % 60)}초`,
  },
  en: {
    tagline: 'Fast, verified copying that picks up where it stopped',
    help: 'Help',
    close: 'Close',
    helpSearch: 'Search help (e.g. verify, resume, exclude)',
    helpEmpty: (q) => `No help found for "${q}".`,
    quickMany: (first, rest) => `${first} and ${rest} more`,
    errSamePlace: (src, dest) => `${src} is already in ${dest}. Choose another destination folder.`,
    errInside: (dest, src) => `The destination ${dest} is inside the source ${src}.`,
    errSource: (src) => `Cannot read the source: ${src}`,
    errSameName: (a, b) => `${a} and ${b} have the same name and would overwrite each other. Copy them separately.`,
    errDriveRoot: (src) => `Copying a whole drive (${src}) is not supported yet. Choose folders inside it.`,
    queued: (n) => `${n} more cop${n === 1 ? 'y is' : 'ies are'} waiting.`,
    runQueued: (n) => `Start ${n} waiting cop${n === 1 ? 'y' : 'ies'}`,
    cutNote: 'Cut (move) is not supported yet, so the files are copied. The originals stay where they are.',
    clipboardEmpty: 'No copied files on the clipboard. Copy files in File Explorer (Ctrl+C), then choose "Paste with FluxCopy" again.',
    sources: 'Sources',
    addFiles: 'Add files',
    addFolders: 'Add folders',
    clearAll: 'Clear all',
    dropTitle: 'Drop files or folders here',
    dropSub: 'or add them with the buttons above',
    dest: 'Destination folder',
    destPlaceholder: 'Choose where to copy to',
    browse: 'Browse',
    options: 'Options',
    conflict: 'If a file already exists',
    conflictSkip: 'Skip it',
    conflictOverwrite: 'Overwrite it',
    conflictNewer: 'Overwrite only if the source is newer',
    verify: 'Verify after copying',
    verifyAuto: 'Automatic (recommended)',
    verifyNone: 'Off',
    exclude: 'Exclude',
    excludeHint: 'Comma separated, e.g. *.tmp, node_modules',
    start: 'Start copying',
    needSources: 'Add files or folders to copy first.',
    needDest: 'Choose a destination folder.',
    scanning: 'Listing files…',
    copying: 'Copying',
    cancel: 'Cancel',
    cancelling: 'Cancelling…',
    remaining: 'left',
    doneTitle: 'Copy finished',
    partialTitle: 'Some files could not be copied',
    cancelTitle: 'Copy cancelled',
    cancelSub: 'Start again with the same sources and destination to continue where it stopped.',
    errorTitle: 'The copy could not start',
    newJob: 'New copy',
    copied: 'Copied',
    skipped: 'Skipped',
    failed: 'Failed',
    excluded: 'Excluded',
    failuresTitle: (n) => `${n} failed file${n === 1 ? '' : 's'}`,
    items: (n) => `${n} item${n === 1 ? '' : 's'}`,
    folders: (n) => `${n} folder${n === 1 ? '' : 's'}`,
    files: (n) => `${n} file${n === 1 ? '' : 's'}`,
    countOf: (a, b) => `${a} / ${b} files`,
    remove: 'Remove from list',
    missing: 'not found',
    storage: { ssd: 'SSD', hdd: 'Hard disk', removable: 'Removable drive', network: 'Network drive', unknown: 'Unknown drive' },
    destHint: (kind, on) => on ? `${kind} · automatic verification is on` : `${kind} · automatic verification is off (local SSD)`,
    verified: (a, auto) => `Verified with ${a}${auto ? ' (auto)' : ''}`,
    notVerified: (auto) => `Not verified${auto ? ' (auto)' : ''}`,
    duration: (s) => s < 60 ? `${Math.max(1, Math.round(s))}s` : `${Math.floor(s / 60)}m ${Math.round(s % 60)}s`,
  },
};
// Chosen in the app > chosen in the installer > Windows language.
const LANG_KEY = 'fluxcopy.lang';
const systemLang = () => ((navigator.language || 'en').toLowerCase().startsWith('ko') ? 'ko' : 'en');
let L = STR[localStorage.getItem(LANG_KEY)] ?? STR[systemLang()];

const $ = (sel) => document.querySelector(sel);
const ALGO_NAMES = { xxh3: 'xxHash3', blake3: 'BLAKE3', sha256: 'SHA-256' };

function applyText() {
  document.documentElement.lang = L === STR.ko ? 'ko' : 'en';
  $('#lang').value = document.documentElement.lang;
  document.querySelectorAll('[data-t]').forEach((el) => { el.textContent = L[el.dataset.t]; });
  document.querySelectorAll('[data-tp]').forEach((el) => { el.placeholder = L[el.dataset.tp]; });
  document.querySelectorAll('[data-ta]').forEach((el) => {
    el.title = L[el.dataset.ta];
    el.setAttribute('aria-label', L[el.dataset.ta]);
  });
  if ($('#help').open) renderHelp();
}

function fmtBytes(n) {
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  let i = 0;
  while (n >= 1024 && i < units.length - 1) { n /= 1024; i++; }
  return `${n >= 100 || i === 0 ? Math.round(n) : n.toFixed(1)} ${units[i]}`;
}
const fmtNum = (n) => Number(n).toLocaleString();

// ---------- Backend: Tauri, or a mock for previewing in a browser ----------
function tauriApi() {
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;
  const { open } = window.__TAURI__.dialog;
  const list = (r) => (r == null ? [] : Array.isArray(r) ? r : [r]);
  return {
    pickFiles: async () => list(await open({ multiple: true })),
    pickFolders: async () => list(await open({ multiple: true, directory: true })),
    pickDest: async () => list(await open({ directory: true }))[0] ?? null,
    describe: (paths) => invoke('describe', { paths }),
    destInfo: (path) => invoke('dest_info', { path }),
    installerLanguage: () => invoke('installer_language'),
    takeLaunches: () => invoke('take_launches'),
    onLaunch: (cb) => listen('launch-args', cb),
    start: (req) => invoke('start_copy', { req }),
    cancel: () => invoke('cancel_copy'),
    onProgress: (cb) => listen('progress', (e) => cb(e.payload)),
    onDrop: (cb) => window.__TAURI__.webview.getCurrentWebview().onDragDropEvent((e) => cb(e.payload)),
  };
}

let mockPasted = 0;
function mockApi() {
  let progressCb = () => {};
  let cancelled = false;
  const sample = ['D:\\Photos\\2026', 'D:\\Work\\report-final.pdf', 'D:\\Music'];
  let n = 0;
  return {
    pickFiles: async () => [`D:\\Documents\\file-${++n}.docx`],
    pickFolders: async () => [sample[n++ % sample.length]],
    pickDest: async () => 'E:\\Backup',
    describe: async (paths) => paths.map((p) => ({ path: p, name: p.split('\\').pop(), isDir: !/\.\w+$/.test(p), exists: true })),
    destInfo: async (p) => (p.startsWith('E:') ? { storage: 'removable', autoVerify: 'xxh3' } : { storage: 'ssd', autoVerify: 'none' }),
    installerLanguage: async () => null,
    // Preview: ?paste simulates "Paste with FluxCopy" from Explorer.
    takeLaunches: async () => (location.search.includes('paste') && !mockPasted++
      ? [{ kind: 'paste', dest: 'E:\\Backup', sources: ['D:\\Photos\\2026', 'D:\\Work\\report-final.pdf'], wasCut: location.search.includes('cut') }]
      : []),
    onLaunch: async () => {},
    cancel: async () => { cancelled = true; },
    onProgress: async (cb) => { progressCb = cb; },
    onDrop: async () => {},
    start: (req) => new Promise((resolve) => {
      cancelled = false;
      const total = 20000, bytes = 1310720000;
      progressCb({ phase: 'scanning' });
      let t = 0;
      const tick = setInterval(() => {
        t += 0.15;
        const f = Math.min(1, t / 4);
        const done = f >= 1 || cancelled;
        progressCb({ phase: done ? 'done' : 'copying', filesDone: Math.round(total * f), filesTotal: total, bytesDone: bytes * f, bytesTotal: bytes, mibPerS: 320, etaSecs: (1 - f) * 4 });
        if (!done) return;
        clearInterval(tick);
        resolve({
          files_total: total, files_copied: Math.round(total * f) - 2, files_skipped: 0, files_failed: cancelled ? 0 : 2,
          files_excluded: 3, bytes_copied: bytes * f, seconds: t, mib_per_s: 320, verify: req.verify === 'auto' ? 'xxh3' : req.verify,
          verify_auto: req.verify === 'auto', cancelled,
          failures: cancelled ? [] : [
            { path: 'D:\\Photos\\2026\\locked.psd', error: 'The process cannot access the file because it is being used by another process. (os error 32)' },
            { path: 'D:\\Photos\\2026\\broken.raw', error: 'verification failed' },
          ],
        });
      }, 150);
    }),
  };
}

const api = window.__TAURI__ ? tauriApi() : mockApi();

// ---------- State ----------
const state = {
  sources: [], dest: '', view: 'idle', cancelling: false, lastResult: null,
  quick: null, // { wasCut } while a right-click job is shown in the compact view
  queue: [], // right-click jobs waiting for the running one: { sources, dest, wasCut }
};

const ICON_DIR = '<svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" fill="currentColor"/></svg>';
const ICON_FILE = '<svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true"><path d="M7 3h7l5 5v11a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z M14 3v5h5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/></svg>';

function renderSources() {
  const list = $('#source-list');
  list.replaceChildren(...state.sources.map((s, i) => {
    const li = document.createElement('li');
    li.innerHTML = `<span class="icon ${s.isDir ? 'dir' : ''}">${s.isDir ? ICON_DIR : ICON_FILE}</span>
      <div style="min-width:0"><div class="name"></div><div class="path"></div></div>
      <button class="remove" type="button">×</button>`;
    li.querySelector('.name').textContent = s.name;
    const pathEl = li.querySelector('.path');
    pathEl.textContent = s.exists ? s.path : `${s.path} · ${L.missing}`;
    if (!s.exists) pathEl.classList.add('missing');
    const rm = li.querySelector('.remove');
    rm.title = L.remove;
    rm.setAttribute('aria-label', `${L.remove}: ${s.name}`);
    rm.disabled = state.view === 'running';
    rm.addEventListener('click', () => { state.sources.splice(i, 1); renderSources(); });
    return li;
  }));
  const has = state.sources.length > 0;
  $('#drop-empty').hidden = has;
  $('#drop').classList.toggle('filled', has);
  const dirs = state.sources.filter((s) => s.isDir).length;
  const files = state.sources.length - dirs;
  $('#source-summary').textContent = has
    ? [dirs && L.folders(dirs), files && L.files(files)].filter(Boolean).join(' · ')
    : '';
  $('#clear').disabled = !has || state.view === 'running';
}

async function addSources(paths) {
  if (!paths.length || state.view === 'running') return;
  const known = new Set(state.sources.map((s) => s.path.toLowerCase()));
  const fresh = paths.filter((p) => !known.has(p.toLowerCase()));
  if (!fresh.length) return;
  state.sources.push(...(await api.describe(fresh)));
  setNotice('');
  renderSources();
}

async function setDest(path) {
  if (!path) return;
  state.dest = path;
  $('#dest').value = path;
  setNotice('');
  const hint = $('#dest-hint');
  try {
    const info = await api.destInfo(path);
    const on = info.autoVerify !== 'none';
    hint.textContent = L.destHint(L.storage[info.storage] ?? info.storage, on);
    hint.className = `hint ${on ? 'on' : 'off'}`;
  } catch {
    hint.textContent = '';
  }
}

function renderOptionsSummary() {
  const c = $('#conflict'), v = $('#verify');
  const parts = [c.options[c.selectedIndex].text, `${L.verify}: ${v.options[v.selectedIndex].text}`];
  const ex = $('#exclude').value.trim();
  if (ex) parts.push(`${L.exclude}: ${ex}`);
  $('#options-summary').textContent = parts.join(' · ');
}

function setNotice(text) { $('#notice').textContent = text; }

function setView(view) {
  state.view = view;
  $('#view-idle').hidden = view !== 'idle';
  $('#view-running').hidden = view !== 'running';
  $('#view-result').hidden = view !== 'result';
  const busy = view === 'running';
  for (const id of ['#add-files', '#add-folders', '#pick-dest', '#conflict', '#verify', '#exclude']) $(id).disabled = busy;
  renderSources();
  renderQueue();
}

// ---------- Copy ----------
function showProgress(p) {
  if (state.view !== 'running') return;
  const bar = $('#bar');
  if (p.phase === 'scanning') {
    bar.classList.add('indeterminate');
    $('#progress-title').textContent = L.scanning;
    $('#progress-count').textContent = '';
    $('#progress-stats').textContent = '';
    return;
  }
  bar.classList.remove('indeterminate');
  const pct = p.bytesTotal > 0 ? (p.bytesDone / p.bytesTotal) * 100 : (p.filesTotal ? (p.filesDone / p.filesTotal) * 100 : 100);
  $('#bar-fill').style.width = `${pct.toFixed(1)}%`;
  bar.setAttribute('aria-valuenow', pct.toFixed(0));
  $('#progress-title').textContent = state.cancelling ? L.cancelling : `${L.copying} ${Math.floor(pct)}%`;
  $('#progress-count').textContent = L.countOf(fmtNum(p.filesDone), fmtNum(p.filesTotal));
  const stats = [`${fmtBytes(p.bytesDone)} / ${fmtBytes(p.bytesTotal)}`];
  if (p.mibPerS > 0) stats.push(`${fmtBytes(p.mibPerS * 1048576)}/s`);
  if (p.etaSecs != null && !state.cancelling) stats.push(`${L.remaining} ${L.duration(p.etaSecs)}`);
  $('#progress-stats').textContent = stats.join(' · ');
}

// `job` comes from the right-click menu; without it, copy what the window shows.
async function start(job) {
  if (!job) {
    if (state.busy) return;
    if (!state.sources.length) return setNotice(L.needSources);
    if (!state.dest) return setNotice(L.needDest);
    job = { sources: state.sources.map((s) => s.path), dest: state.dest };
    state.busy = true;
  }
  state.cancelling = false;
  $('#cancel').disabled = false;
  $('#bar-fill').style.width = '0';
  setView('running');
  showProgress({ phase: 'scanning' });
  try {
    const report = await api.start({
      sources: job.sources,
      dest: job.dest,
      verify: $('#verify').value,
      conflict: $('#conflict').value,
      excludes: $('#exclude').value.split(',').map((s) => s.trim()).filter(Boolean),
    });
    showResult(report);
  } catch (err) {
    showError(String(err));
  } finally {
    state.busy = false;
  }
  runNextQueued();
}

// ---------- Right-click menu jobs ----------
function setQuick(quick) {
  state.quick = quick;
  document.body.classList.toggle('quick', !!quick);
  renderQuickLine();
}

function renderQuickLine() {
  const line = $('#quick-line');
  line.hidden = !state.quick;
  if (!state.quick) return;
  const names = state.sources.map((s) => s.name);
  const what = names.length <= 2 ? names.join(', ') : L.quickMany(names[0], names.length - 1);
  line.textContent = `${what} → ${state.dest}`;
  $('#quick-cut').hidden = !state.quick.wasCut;
}

// Copy right away in the compact view, or wait for the copy that is running.
async function runQuick(job) {
  // Claimed before any await, so two launches arriving together cannot both
  // start (or mix one's files with the other's destination).
  if (state.busy) {
    state.queue.push(job);
    renderQueue();
    return;
  }
  state.busy = true;
  try {
    state.sources = await api.describe(job.sources);
    await setDest(job.dest);
    setQuick({ wasCut: job.wasCut });
  } catch (err) {
    state.busy = false;
    return showError(String(err));
  }
  await start(job);
}

function renderQueue() {
  const n = state.queue.length;
  $('#queue-note').textContent = n ? L.queued(n) : '';
  $('#run-queued').hidden = !n || state.view !== 'idle';
  $('#run-queued').textContent = n ? L.runQueued(n) : '';
}

// Next right-click job: on its own only while the window still shows a
// right-click job's result; never over sources the user is putting together.
function runNextQueued() {
  renderQueue();
  if (!state.queue.length) return;
  setTimeout(() => {
    if (state.busy || !state.queue.length) return;
    if (state.view === 'result' && state.quick) runQuick(state.queue.shift());
    else renderQueue(); // offer the "start waiting copies" button instead
  }, 1200); // let the result show briefly
}

// Explorer starts one process per selected item for "Copy with FluxCopy…";
// gather them for a moment, then ask for the destination once.
let copyToItems = [];
let copyToTimer = null;
function collectCopyTo(sources) {
  copyToItems.push(...sources);
  clearTimeout(copyToTimer);
  copyToTimer = setTimeout(async () => {
    const items = [...new Set(copyToItems)];
    copyToItems = [];
    const dest = await api.pickDest();
    if (dest) return runQuick({ sources: items, dest, wasCut: false });
    // Picker cancelled: keep the items in the window for later.
    if (state.view === 'idle') await addSources(items);
  }, 400);
}

async function handleLaunches() {
  for (const l of await api.takeLaunches()) {
    if (l.kind === 'paste') {
      if (l.sources.length) await runQuick({ sources: l.sources, dest: l.dest, wasCut: l.wasCut });
      else if (state.view !== 'running') {
        setView('idle');
        await setDest(l.dest);
        setNotice(L.clipboardEmpty);
      }
    } else if (l.kind === 'copyTo') collectCopyTo(l.sources);
    else await addSources(l.sources);
  }
}

function chip(label, value, bad) {
  const el = document.createElement('span');
  el.className = `chip${bad ? ' bad' : ''}`;
  const b = document.createElement('b');
  b.textContent = value;
  el.append(`${label} `, b);
  return el;
}

function showResult(r) {
  state.lastResult = { report: r };
  setView('result');
  const badge = $('#result-badge');
  if (r.cancelled) {
    badge.className = 'badge muted'; badge.textContent = '‖';
    $('#result-title').textContent = L.cancelTitle;
  } else if (r.files_failed > 0) {
    badge.className = 'badge warn'; badge.textContent = '!';
    $('#result-title').textContent = L.partialTitle;
  } else {
    badge.className = 'badge good'; badge.textContent = '✓';
    $('#result-title').textContent = L.doneTitle;
  }
  const verify = r.verify === 'none' ? L.notVerified(r.verify_auto) : L.verified(ALGO_NAMES[r.verify] ?? r.verify, r.verify_auto);
  const timing = `${L.duration(r.seconds)} · ${fmtBytes(r.mib_per_s * 1048576)}/s · ${verify}`;
  $('#result-sub').textContent = r.cancelled ? `${L.cancelSub} ${timing}` : timing;

  const chips = [chip(L.copied, `${fmtNum(r.files_copied)} (${fmtBytes(r.bytes_copied)})`)];
  if (r.files_skipped) chips.push(chip(L.skipped, fmtNum(r.files_skipped)));
  if (r.files_excluded) chips.push(chip(L.excluded, fmtNum(r.files_excluded)));
  if (r.files_failed) chips.push(chip(L.failed, fmtNum(r.files_failed), true));
  $('#result-chips').replaceChildren(...chips);

  const failures = $('#failures');
  failures.hidden = !r.failures.length;
  $('#failures-title').textContent = L.failuresTitle(r.failures.length);
  $('#failure-list').replaceChildren(...r.failures.slice(0, 500).map((f) => {
    const li = document.createElement('li');
    li.textContent = `${f.path} `;
    const why = document.createElement('span');
    why.textContent = `— ${f.error}`;
    li.append(why);
    return li;
  }));
}

// The engine reports in English; show the common cases in the user's language.
function explainError(message) {
  const rules = [
    [/^(.+) is already in (.+): choose another destination/, (m) => L.errSamePlace(m[1], m[2])],
    [/^destination (.+) is inside source (.+)$/, (m) => L.errInside(m[1], m[2])],
    [/^cannot read source (.+?)(:|$)/, (m) => L.errSource(m[1])],
    [/^copying a drive root is not supported yet: (.+)/, (m) => L.errDriveRoot(m[1])],
    [/^(.+) and (.+) would both be copied to (.+): copy them separately/, (m) => L.errSameName(m[1], m[2])],
  ];
  for (const [re, text] of rules) {
    const m = message.match(re);
    if (m) return text(m);
  }
  return message;
}

function showError(message) {
  state.lastResult = { error: message };
  setView('result');
  const badge = $('#result-badge');
  badge.className = 'badge bad'; badge.textContent = '×';
  $('#result-title').textContent = L.errorTitle;
  $('#result-sub').textContent = explainError(message);
  $('#result-chips').replaceChildren();
  $('#failures').hidden = true;
}

// ---------- Help ----------
function renderHelp() {
  const topics = window.HELP[document.documentElement.lang] ?? window.HELP.en;
  const query = $('#help-search').value.trim();
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  const box = $('#help-list');
  box.replaceChildren();
  // Topics line up by index across languages, so a search typed in any
  // language finds the topic, shown in the current language.
  const text = (topic) => {
    const div = document.createElement('div');
    div.innerHTML = topic.b;
    return `${topic.t} ${topic.k} ${div.textContent}`.toLowerCase();
  };
  topics.forEach((topic, i) => {
    const haystack = Object.values(window.HELP).map((list) => (list[i] ? text(list[i]) : '')).join(' ');
    if (!words.every((w) => haystack.includes(w))) return;
    const el = document.createElement('details');
    el.innerHTML = `<summary></summary><div>${topic.b}</div>`;
    el.querySelector('summary').textContent = topic.t;
    if (words.length) { el.open = true; highlight(el, words); }
    box.append(el);
  });
  const empty = !box.children.length;
  $('#help-empty').hidden = !empty;
  $('#help-empty').textContent = empty ? L.helpEmpty(query) : '';
  if (!words.length && box.firstElementChild) box.firstElementChild.open = true;
}

// Wrap each match of the search words in <mark>, text nodes only.
function highlight(root, words) {
  const re = new RegExp(`(${words.map((w) => w.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('|')})`, 'gi');
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  const nodes = [];
  while (walker.nextNode()) nodes.push(walker.currentNode);
  for (const node of nodes) {
    const parts = node.nodeValue.split(re);
    if (parts.length < 2) continue;
    const frag = document.createDocumentFragment();
    parts.forEach((part, i) => {
      if (i % 2) { const m = document.createElement('mark'); m.textContent = part; frag.append(m); }
      else if (part) frag.append(part);
    });
    node.replaceWith(frag);
  }
}

function openHelp() {
  const dlg = $('#help');
  if (!dlg.open) dlg.showModal();
  renderHelp();
  $('#help-search').focus();
}

// ---------- Language ----------
function setLanguage(code) {
  L = STR[code] ?? STR.en;
  applyText();
  renderSources();
  renderOptionsSummary();
  if (state.dest) setDest(state.dest);
  if (state.view === 'result' && state.lastResult) {
    const { report, error } = state.lastResult;
    report ? showResult(report) : showError(error);
  }
  if (state.view === 'running') $('#cancel').textContent = L.cancel;
  renderQuickLine();
  renderQueue();
}

// ---------- Wiring ----------
async function init() {
  applyText();
  renderSources();
  renderOptionsSummary();

  $('#help-open').addEventListener('click', openHelp);
  $('#help-close').addEventListener('click', () => $('#help').close());
  $('#help-search').addEventListener('input', renderHelp);
  $('#help').addEventListener('click', (e) => {
    // Close on a click on the dimmed backdrop, i.e. outside the dialog box.
    const r = e.currentTarget.getBoundingClientRect();
    const outside = e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
    if (outside) e.currentTarget.close();
  });
  document.addEventListener('keydown', (e) => {
    if (e.key === 'F1') { e.preventDefault(); openHelp(); }
  });

  $('#lang').addEventListener('change', (e) => {
    localStorage.setItem(LANG_KEY, e.target.value);
    setLanguage(e.target.value);
  });
  // First launch after installing: use the language picked in the installer.
  if (!localStorage.getItem(LANG_KEY)) {
    try {
      const fromInstaller = await api.installerLanguage();
      if (fromInstaller && STR[fromInstaller]) setLanguage(fromInstaller);
    } catch { /* not installed (dev build): keep the Windows language */ }
  }

  $('#add-files').addEventListener('click', async () => addSources(await api.pickFiles()));
  $('#add-folders').addEventListener('click', async () => addSources(await api.pickFolders()));
  $('#clear').addEventListener('click', () => { state.sources = []; renderSources(); });
  const pickDest = async () => { if (state.view !== 'running') setDest(await api.pickDest()); };
  $('#pick-dest').addEventListener('click', pickDest);
  $('#dest').addEventListener('click', pickDest);
  for (const id of ['#conflict', '#verify']) $(id).addEventListener('change', renderOptionsSummary);
  $('#exclude').addEventListener('input', renderOptionsSummary);
  $('#start').addEventListener('click', start);
  $('#cancel').addEventListener('click', () => {
    state.cancelling = true;
    $('#cancel').disabled = true;
    $('#progress-title').textContent = L.cancelling;
    api.cancel();
  });
  $('#new-job').addEventListener('click', () => { setQuick(null); setView('idle'); });
  $('#run-queued').addEventListener('click', () => {
    if (!state.busy && state.queue.length) runQuick(state.queue.shift());
  });

  api.onLaunch(handleLaunches);
  handleLaunches();

  api.onProgress(showProgress);
  api.onDrop((e) => {
    const zone = $('#drop');
    if (e.type === 'enter' || e.type === 'over') zone.classList.toggle('over', state.view !== 'running');
    else zone.classList.remove('over');
    if (e.type === 'drop') addSources(e.paths ?? []);
  });
}

init();
