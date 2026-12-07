import { palette, currencies, accountTypes, intervals, uid, today, asDate, monthKey, moveMonth, cycleKey, inCycle, minor, emptyLedger, demoLedger, accountBalance as legacyBalance, categoryParts, summarize as legacySummary, addDays, billOccurrences, validLedger, entryCurrencyOptions, enteredAmount, exchangeRate, convertAmount, hasLedgerAmounts, upgradeLedger } from './model.js';
import {lockKey,createLock,verifyLock} from './app-lock.js';
import { readBackup, isEncryptedBackup, encryptBackup, decryptBackup } from './backup.js';

import {emptyExtras, workspace} from './workspace.js';
import {openLedgerDatabase, readLedgerDatabase, writeLedgerDatabase} from './v1-storage.js';
if (window.top !== window.self) {
  document.body.textContent = 'Open Mizan directly to use your ledger.';
  throw new Error('Mizan cannot open inside a frame.');
}

const glyphs = {
  brand:'M4 7h16M12 7v12M8 19h8M6 7l-3 7h6l-3-7m12 0-3 7h6l-3-7', home:'M3 10l9-7 9 7v10H3z M9 20v-6h6v6',
  activity:'M4 5h16M4 12h16M4 19h16 M7 5h.01M7 12h.01M7 19h.01',
  plan:'M5 4h14v17H5z M8 2v5M16 2v5M5 9h14 M8 13h3M8 17h6',
  insights:'M4 19V5m0 14h16M8 15v-3m4 3V8m4 7V5', wallet:'M3 6h17v14H3a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1Zm15 4h4v6h-4a3 3 0 0 1 0-6Z M2 7l15-4v3',
  settings:'M10 3h4l.5 3 2 .9 2.6-1.7 2 3.4-2.4 2v2.2l2.4 2-2 3.4-2.7-1.1-2 .9-.4 3h-4l-.5-3-2-.9-2.7 1.1-2-3.4 2.4-2v-2.2l-2.4-2 2-3.4L7.5 7l2-.9z M15 12a3 3 0 1 0-6 0 3 3 0 1 0 6 0',
  plus:'M12 5v14M5 12h14', close:'m6 6 12 12M18 6 6 18', left:'m15 18-6-6 6-6', right:'m9 18 6-6-6-6',
  search:'M21 21l-5-5M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 0 1 15 0Z',
  lock:'M7 10V7a5 5 0 0 1 10 0v3M5 10h14v11H5z M12 14v3',
  eye:'M2 12s3.5-6 10-6 10 6 10 6-3.5 6-10 6S2 12 2 12Zm10 3a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z',
  'eye-off':'M3 3l18 18 M7 7c-3 2-5 5-5 5s3.5 6 10 6c2 0 3.7-.5 5-1.2M10 6.3c.6-.2 1.3-.3 2-.3 6.5 0 10 6 10 6s-.8 1.3-2.2 2.7',
  up:'M12 19V5m-5 5 5-5 5 5', down:'M12 5v14m-5-5 5 5 5-5',
  house:'M3 10l9-7 9 7v10H3z M9 20v-6h6v6', basket:'M3 10h18l-2 9H5z M8 10l3-7m5 7-3-7M9 13l1 3m5-3-1 3',
  coffee:'M4 7h12v6a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5z M16 8h2a3 3 0 0 1 0 6h-2 M3 21h17',
  train:'M7 3h10a3 3 0 0 1 3 3v9a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3V6a3 3 0 0 1 3-3ZM4 11h16m-5 7 3 3m-9-3-3 3m2-6h.01m8 0h.01',
  bag:'M5 8h14l1 13H4z M9 9V6a3 3 0 0 1 6 0v3', bolt:'m13 2-9 12h7l-1 8 10-12h-7l1-8Z',
  ticket:'M3 7h18v3a2 2 0 0 0 0 4v3H3v-3a2 2 0 0 0 0-4z M14 7v2m0 2v2m0 2v2',
  plane:'M22 3 9 16m13-13-4 18-3-7-7-3 14-8ZM9 16l-5 4 1-5-3-3 6-1',
  grid:'M4 4h6v6H4z M14 4h6v6h-6z M4 14h6v6H4z M14 14h6v6h-6z',
  briefcase:'M3 7h18v13H3z M8 7V4h8v3M3 12h18m-10 0v2h2v-2', card:'M3 5h18v14H3z M3 10h18m-14 5h4',
  transfer:'M3 8h17m-4-4 4 4-4 4M21 16H4m4-4-4 4 4 4', refund:'M9 6 4 11l5 5m-5-5h10a5 5 0 0 1 5 5v3',
  clock:'M21 12a9 9 0 1 0-18 0 9 9 0 0 0 18 0ZM12 7v5l3 2', info:'M21 12a9 9 0 1 0-18 0 9 9 0 0 0 18 0ZM12 11v5m0-8h.01',
  check:'m5 12 5 5L20 7', edit:'m4 20 1-5L15 5l4 4L9 19z m9-13 4 4', download:'M12 3v12m-4-4 4 4 4-4M4 16v5h16v-5',
};
Object.assign(glyphs, {
  reports:'M4 19V5m0 14h16M8 15l4-5 4 2 4-6', filter:'M3 5h18l-7 8v5l-4 2v-7z',
  link:'M10 13l4-4m-6 6-2 2a3 3 0 0 1-4-4l4-4a3 3 0 0 1 4 0m4 0 2-2a3 3 0 0 1 4 4l-4 4a3 3 0 0 1-4 0',
  bookmark:'M6 4h12v16l-6-4-6 4z', upload:'M12 16V4m-4 4 4-4 4 4M4 16v5h16v-5',
  merge:'M5 5v3a5 5 0 0 0 5 5h9m-4-4 4 4-4 4M5 19v-1a5 5 0 0 1 5-5',
  back:'M20 12H4m6-6-6 6 6 6', copy:'M8 8h12v12H8zM16 8V4H4v12h4',
  trash:'M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5m4-5v5',
});
function icon(name, size = 18) {
  const path = Object.hasOwn(glyphs, name) ? glyphs[name] : glyphs.grid;
  return `<svg aria-hidden="true" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"><path d="${path}"/></svg>`;
}
const e = value => String(value ?? '').replace(/[&<>"']/g, char => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[char]));
const app = document.querySelector('#app');
const dialog = document.querySelector('#dialog');
const toast = document.querySelector('#toast');
const storageKey = 'mizan-ledger-v1';
const modeKey = 'mizan-mode-v1';
let readError = false;
function readStorage(key) {
  try { return localStorage.getItem(key); } catch { readError = true; return null; }
}
let lockRecord = readStorage(lockKey);
let appLocked = lockRecord !== null;
let lockError = '';
let undoEntry;
let highlightedEntry;
let storedSnapshot = readStorage(storageKey);
let database;
let changes;
let engine;
let workbook;
if (globalThis.indexedDB) {
  try {
    const module = await import('./engine/mizan_core.js');
    await module.default();
    const opened = await openLedgerDatabase(storedSnapshot);
    database = opened.db;
    engine = module.calculate;
    workbook = module.statement_workbook;
    storedSnapshot = opened.raw;
    if (globalThis.BroadcastChannel) changes = new BroadcastChannel('mizan-ledger-changes');
  } catch (error) {
    console.warn('Mizan desktop-compatible features could not start.',error);
  }
}
function calc(query, source = ledger) {
  if (!engine) throw new Error('Mizan’s reporting engine is not loaded.');
  return JSON.parse(engine(JSON.stringify(source),JSON.stringify(query)));
}
function accountBalance(source,account) {
  return engine ? calc({op:'balance',account:account.id},source) : legacyBalance(source,account);
}
function summarize(source,entries) {
  return engine ? calc({op:'summary-ids',ids:entries.map(entry=>entry.id)},source) : legacySummary(source,entries);
}
let selectedEntryIds;
let reportDetail;
let activityOrder = 'date';
const activityColumns = new Set(['category','account']);
function loadPersonal(raw) {
  if (raw === null) return emptyLedger();
  try {
    const parsed = JSON.parse(raw);
    if (engine) return emptyExtras(upgradeLedger(calc({op:'validate'},parsed)));
    if (validLedger(parsed)) return upgradeLedger(parsed);
  } catch { /* Preserve unreadable data until the owner explicitly replaces it. */ }
  readError = true;
  return emptyLedger();
}

let personal = emptyExtras(loadPersonal(storedSnapshot));
let demo = emptyExtras(demoLedger());
let mode = readStorage(modeKey) === 'personal' || storedSnapshot ? 'personal' : 'demo';
let ledger = mode === 'demo' ? demo : personal;
const views = ['home','activity','accounts','plan','insights','settings',...(engine ? ['reports','finance'] : [])];
const titles = { home:'Overview',activity:'Activity',accounts:'Accounts',plan:'Plan',insights:'Insights',settings:'Settings',reports:'Reports',finance:'Planning workspace' };
let view = views.includes(location.hash.slice(1)) ? location.hash.slice(1) : 'home';
const planTabs = { bills:'Bills & subscriptions', budgets:'Budgets', goals:'Savings goals', projects:'Trips & projects' };
let plan = 'bills';
let period = cycleKey(today(), ledger.settings.startDay);
const defaultFilters = () => ({ q:'', type:'', category:'', account:'', project:'', range:'all', from:'', until:'' });
let filters = defaultFilters();
let toastTimer;
function notify(message) {
  clearTimeout(toastTimer);
  toast.textContent = message;
  toastTimer = setTimeout(() => { toast.textContent = ''; }, 3200);
}
async function save(next, message, replaceUnreadable = false, expected = storedSnapshot) {
  if (engine) next = emptyExtras(calc({op:'validate'},next));
  else if (!validLedger(next)) throw new Error('The change conflicts with an existing entry. Check the amount, date, or linked records.');
  if (mode === 'personal' || replaceUnreadable) {
    if (readError && !replaceUnreadable) throw new Error('Mizan could not read local storage. Restore a backup to replace it, or check browser storage permissions.');
    const serialized = JSON.stringify(next);
    const commit = () => {
      let current;
      try { current = localStorage.getItem(storageKey); }
      catch { throw new Error('Mizan could not read storage before saving.'); }
      if (current !== expected) throw new Error('The ledger changed in another tab. Copy any unfinished edits, then reopen the entry and try again.');
      try { localStorage.setItem(storageKey, serialized); }
      catch { throw new Error('Mizan could not save to this browser. Check storage permissions or available space.'); }
      storedSnapshot = serialized;
    };
    if (database) {
      await writeLedgerDatabase(database,expected,serialized);
      storedSnapshot = serialized;
      changes?.postMessage('saved');
    } else {
      const locks = globalThis.navigator?.locks;
      if (locks) await locks.request(storageKey,commit);
      else commit();
    }
    personal = next;
    mode = 'personal';
    readError = false;
  } else demo = next;
  ledger = next;
  undoEntry=undefined;
  highlightedEntry=undefined;
  render();
  if (message) notify(message);
}
function changeMode(next) {
  undoEntry=undefined;
  highlightedEntry=undefined;
  if (next === 'personal') {
    try { localStorage.setItem(modeKey, 'personal'); } catch { readError = true; }
  }
  mode = next;
  ledger = mode === 'demo' ? demo : personal;
  financeWorkspace.setView({report:'Cash flow'});
  reportDetail=undefined;
  filters = defaultFilters();
  period = cycleKey(today(), ledger.settings.startDay);
  go('home');
}
async function syncPersonalLedger() {
  try {
    const raw = database ? await readLedgerDatabase(database) : localStorage.getItem(storageKey);
    if (raw === storedSnapshot) return;
    const updated = raw === null ? null : JSON.parse(raw);
    if (!updated || (!engine && !validLedger(updated))) return;
    const normalized = engine ? calc({op:'validate'},updated) : updated;
    if (mode === 'personal' && (dialog.open || document.querySelector('[data-update-dirty]'))) {
      notify('The ledger changed in another tab. Copy any unfinished edits before reopening this form.');
      return;
    }
    storedSnapshot = raw;
    personal = emptyExtras(upgradeLedger(normalized));
    readError = false;
    if (mode === 'personal') {
      ledger = personal;
      render();
      notify('Ledger updated in another tab.');
    }
  } catch { /* Preserve the local ledger if the incoming data cannot be read. */ }
}
window.addEventListener('storage', event => {
  if (!database && event.key === storageKey) void syncPersonalLedger();
});
changes?.addEventListener('message',() => { void syncPersonalLedger(); });
function go(next, route = next, state = null, restore = false) {
  if (view !== next) window.scrollTo(0, 0);
  if (next !== 'activity') {selectedEntryIds=undefined;reportDetail=undefined;}
  view = next;
  if (!restore && location.hash !== `#${route}`) history.pushState(state, '', `#${route}`);
  render();
  syncPersonalLedger();
}
window.addEventListener('hashchange', restoreRoute);

const formatters = new Map();
function money(value, currency = ledger.settings.currency) {
  if (ledger.settings.hide) return '••••';
  if (!formatters.has(currency)) formatters.set(currency,new Intl.NumberFormat(undefined,{style:'currency',currency}));
  return formatters.get(currency).format(value / 100);
}
const amt = (value, extra = '') => `<span class="sign ${extra}">${e(money(value))}</span>`;
const formAmount = value => Number.isSafeInteger(value) ? (value / 100).toFixed(2) : '';
function dateText(value, style = ledger.settings.dateStyle) {
  if (style === 'iso') return value;
  return asDate(value).toLocaleDateString(undefined, {month:style === 'long' ? 'long' : 'short', day:'numeric', ...(style === 'long' ? {year:'numeric'} : {})});
}
const monthText = (key, long = true) => asDate(`${key}-01`).toLocaleDateString(undefined, { month:long ? 'long' : 'short', year:'numeric' });
function cycleLabel(key) {
  const day = String(ledger.settings.startDay).padStart(2,'0');
  return ledger.settings.startDay === 1 ? monthText(key) : `${dateText(`${key}-${day}`, 'short')} – ${dateText(addDays(`${moveMonth(key,1)}-${day}`,-1), 'short')}`;
}
const sortEntries = entries => [...entries].sort((a,b) => b.date.localeCompare(a.date) || (b.created || 0) - (a.created || 0));
const periodEntries = (key = period) => ledger.transactions.filter(entry => inCycle(entry.date, key, ledger.settings.startDay));
const cat = id => ledger.categories.find(item => item.id === id);
const acc = id => ledger.accounts.find(item => item.id === id);
const txn = id => ledger.transactions.find(item => item.id === id);
const getProject = entry => entry.type === 'refund' ? txn(entry.original)?.project : entry.project;
const categoryIds = entry => entry.type === 'refund' ? categoryParts(txn(entry.original) || entry).map(part => part.category) : entry.type === 'transfer' ? [] : categoryParts(entry).map(part => part.category);
function entryCategory(entry) {
  if (entry.type === 'transfer') return 'Transfer';
  if (entry.type === 'refund') return 'Refund';
  return entry.parts ? 'Split expense' : cat(entry.category)?.name || 'Uncategorized';
}
const rowIcon = name => `<span class="row-icon">${icon(name)}</span>`;
const actionIcons = {'new-entry':'plus','edit-account':'wallet','edit-bill':'plan','edit-budget':'plan','edit-goal':'bookmark','edit-project':'briefcase','account-transfer':'transfer','confirm-bill':'check','quick-category':'grid','toggle-split':'merge','refund-entry':'refund','duplicate-entry':'copy','save-existing-favorite':'bookmark','favorite-entry':'bookmark','clear-filters':'filter','csv':'download','backup':'download','restore':'upload','check-update':'clock','personal':'wallet','demo':'plan','copy-entry-link':'link','back-to-report':'back'};
const button = (label, action, type = 'secondary', symbol = '', attrs = '') => {
  const glyph=symbol || actionIcons[action] || (action.startsWith('edit-') ? 'edit' : action.startsWith('remove-') || action.startsWith('delete-') ? 'trash' : '');
  return `<button type="button" class="${type}" data-action="${action}" ${attrs}>${glyph ? icon(glyph,17) : ''}${e(label)}</button>`;
};
const iconButton = (label, action, symbol, attrs = '') => `<button type="button" class="icon-btn" data-action="${action}" aria-label="${e(label)}" title="${e(label)}" ${attrs}>${icon(symbol,17)}</button>`;
const empty = message => `<p class="empty">${e(message)}</p>`;
const attrId = id => `data-id="${e(id)}"`;
const dataView = key => `data-view="${key}"`;
const idButton = (label, action, id, type, symbol) => button(label,action,type,symbol,attrId(id));
const navs = [['home','Home','home'],['activity','Activity','activity'],['accounts','Accounts','wallet'],['plan','Plan','plan'],['insights','Insights','insights']];
const nav = ([key,label,symbol]) => `<button type="button" class="nav-button" data-action="go" ${dataView(key)} ${view === key ? 'aria-current="page"' : ''}>${icon(symbol,18)}<span>${label}</span></button>`;
const brand = () => `<button type="button" class="brand" data-action="go" data-view="home" aria-label="Mizan home"><span class="brand-mark">${icon('brand',22)}</span><span><span class="brand-name">Mizan</span><span class="brand-sub">Personal ledger</span></span></button>`;
function periodControl() {
  return `<div class="period"><button aria-label="Previous period" data-action="period" data-step="-1">${icon('left',16)}</button><span aria-live="polite">${e(cycleLabel(period))}</span><button aria-label="Next period" data-action="period" data-step="1">${icon('right',16)}</button></div>`;
}
function heading(title, tools = '') {
  return `<header class="page-header"><h1>${e(title)}</h1>${tools ? `<div class="page-tools">${tools}</div>` : ''}</header>`;
}
function panel(title, content, action = '', sub = '') {
  return `<section class="panel"><div class="panel-head"><div><h2>${e(title)}</h2>${sub ? `<p>${e(sub)}</p>` : ''}</div>${action}</div>${content}</section>`;
}

const serviceWorker = globalThis.navigator?.serviceWorker;
let registrationReady;
let updatePending = false;
let updateReady = false;
let updateReloadTimer;
let updateStatus = serviceWorker ? '' : 'Update checks are unavailable in this browser.';

function showUpdateStatus(message) {
  updateStatus = message;
  const status = document.querySelector('#update-status');
  const check = document.querySelector('[data-action="check-update"]');
  const reload = document.querySelector('#settings-update-reload');
  const notice = document.querySelector('#update-notice');
  if (status) status.textContent = message;
  if (check) check.disabled = !serviceWorker || updatePending || updateReady;
  if (reload) reload.hidden = !updateReady;
  if (notice) notice.hidden = !updateReady;
}

function reloadWhenReady() {
  if (!updateReady) return;
  clearTimeout(updateReloadTimer);
  updateReloadTimer = setTimeout(() => {
    if (document.visibilityState === 'hidden' || dialog.open) return;
    if (document.querySelector('[data-update-dirty]')) return;
    location.reload();
  }, 250);
}

function markUpdateReady() {
  updateReady = true;
  showUpdateStatus('Mizan will update automatically when you finish editing.');
  reloadWhenReady();
}

function waitForActivation(worker) {
  return new Promise((resolve,reject) => {
    function inspect() {
      if (worker.state !== 'activated' && worker.state !== 'redundant') return;
      worker.removeEventListener('statechange',inspect);
      if (worker.state === 'activated') resolve();
      else reject(new Error('The app update did not install.'));
    }
    worker.addEventListener('statechange',inspect);
    inspect();
  });
}

async function checkForUpdate(manual = false) {
  if (updateReady) { reloadWhenReady(); return; }
  if (!serviceWorker || updatePending) return;
  if (navigator.onLine === false) {
    if (manual) showUpdateStatus('You’re offline. Connect to the internet to check for updates.');
    return;
  }
  updatePending = true;
  showUpdateStatus(manual ? 'Checking for updates…' : updateStatus);
  try {
    const registration = await registrationReady;
    if (!registration) throw new Error('Offline setup failed.');
    const previous = registration.active;
    await registration.update();
    if (registration.installing) await waitForActivation(registration.installing);
    if (previous && registration.active && previous !== registration.active) markUpdateReady();
    if (manual && !updateReady) showUpdateStatus('Mizan is up to date.');
  } catch {
    if (manual && !updateReady) showUpdateStatus('Couldn’t check for updates. Try again when you’re online.');
  } finally {
    updatePending = false;
    showUpdateStatus(updateStatus);
  }
}

function startUpdateChecks() {
  if (!serviceWorker) return;
  let controller = serviceWorker.controller;
  serviceWorker.addEventListener('controllerchange', () => {
    const current = serviceWorker.controller;
    if (controller && current && controller !== current) markUpdateReady();
    controller = current;
  });
  registrationReady = serviceWorker.register('./sw.js',{updateViaCache:'none'}).catch(error => {
    console.warn('Mizan offline setup failed.',error);
    return null;
  });
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') void checkForUpdate();
  });
  window.addEventListener('online', () => { void checkForUpdate(); });
  window.addEventListener('pageshow', event => {
    if (event.persisted) void checkForUpdate();
  });
  void checkForUpdate();
}

function render() {
  reloadWhenReady();
  document.documentElement.dataset.theme = ledger.settings.theme;
  if (appLocked) {
    document.title = 'Mizan is locked';
    app.innerHTML = `<div class="lock-screen"><section class="lock-card" aria-labelledby="lock-title">
      <img src="./app-lock.svg" width="54" height="54" alt=""><h1 id="lock-title">Mizan is locked</h1>
      <p>Enter your password to open your ledger.</p><form id="unlock-app">
      ${label('Password',textInput('password','','type="password" maxlength="512" autocomplete="current-password" required'))}
      <p class="lock-error" role="alert">${e(lockError)}</p><button type="submit" class="primary">Unlock</button></form></section></div>`;
    document.querySelector('#unlock-app input')?.focus();
    return;
  }
  document.title = `Mizan — ${titles[view]}`;
  const screens = {home:homePage,activity:activityPage,accounts:accountsPage,plan:planPage,insights:insightsPage,settings:settingsPage,reports:financeWorkspace.reportsPage,finance:financeWorkspace.planning};
  const sharedNotice = readError && mode === 'personal' ? `<div class="demo"><p>${icon('info',16)}Local data could not be read.</p>${button('Data settings','go','link-btn','',dataView('settings'))}</div>` : '';
  const demoNotice = mode === 'demo' ? `<div class="demo"><p>${icon('info',15)}Sample ledger · changes are temporary</p>${button('Open my ledger','personal','link-btn')}</div>` : '';
  app.innerHTML = `<div class="layout"><aside class="sidebar">${brand()}<p class="rail-ledger">${mode==='demo'?'Sample ledger':'Local ledger'}</p><nav class="nav" aria-label="Main navigation">${navs.map(nav).join('')}${engine ? nav(['reports','Reports','insights'])+nav(['finance','Planning workspace','plan']) : ''}</nav><div class="sidebar-bottom">${nav(['settings','Settings','settings'])}<p class="local-note">${icon('lock',14)} Stored on this device</p></div></aside>
    <header class="mobile-header">${brand()}<div class="inline-actions">${engine ? iconButton('Open Reports','go','reports',dataView('reports')) : ''}${iconButton('Settings','go','settings',dataView('settings'))}</div></header>
    <div class="desktop-workspace"><div class="workspace-header"><span>Personal ledger</span><div class="inline-actions">
      ${lockRecord?button('Lock now','lock-now','secondary','lock'):''}
      ${button(view==='activity'?'Find an entry':'Find an entry  ·  Ctrl+F','global-find','secondary','search')}${button('New entry','new-entry','primary','plus')}
      </div></div><main id="main">${demoNotice}${sharedNotice}
      ${undoEntry ? `<div class="undo-banner" role="status"><strong>${e(undoEntry.message)}</strong>${button('Undo','undo-entry','secondary','back')}</div>` : ''}
      ${screens[view]()}</main></div>
    <nav class="mobile-nav" aria-label="Main navigation">${nav(navs[0])}${nav(navs[1])}${button('','new-entry','primary','plus','aria-label="New entry"')}${nav(navs[3])}${nav(navs[4])}</nav></div>`;
}

function spark(entries) {
  const start = `${period}-${String(ledger.settings.startDay).padStart(2,'0')}`;
  const end = `${moveMonth(period,1)}-${String(ledger.settings.startDay).padStart(2,'0')}`;
  const daily = new Map();
  for (const entry of entries) {
    if (entry.type === 'transfer') continue;
    daily.set(entry.date, (daily.get(entry.date) || 0) + (entry.type === 'expense' ? -entry.amount : entry.amount));
  }
  const totals = [0];
  const bounds = entries.reduce((last, entry) => entry.date > last ? entry.date : last,today());
  for (let date = start; date < end && date <= bounds; date = addDays(date,1)) {
    totals.push(totals.at(-1) + (daily.get(date) || 0));
  }
  const hidden = ledger.settings.hide;
  const min = Math.min(...totals);
  const delta = Math.max(1, Math.max(...totals) - min);
  const points = totals.map((total,i) => `${i * 340 / Math.max(1,totals.length - 1)},${(delta === 1 ? 51 : 83 - 73 * (total - min) / delta).toFixed(1)}`);
  const chartEnd = bounds < end ? (bounds < start ? start : bounds) : addDays(end,-1);
  const path = points.length <= 1 || hidden ? '0,51 340,51' : points.join(' ');
  return `<div class="hero-chart"><p class="hero-label">Cumulative cash flow</p><svg class="spark" viewBox="0 0 340 92" preserveAspectRatio="none" role="img" aria-label="${hidden ? 'Amounts hidden' : 'Cash flow over the selected period'}"><defs><linearGradient id="chart-fill" x2="0" y2="1"><stop stop-color="var(--accent)" stop-opacity=".22"/><stop offset="1" stop-color="var(--accent)" stop-opacity="0"/></linearGradient></defs><path d="M0 24h340M0 53h340M0 83h340" fill="none" stroke="var(--border)" vector-effect="non-scaling-stroke"/><polygon points="0,92 ${path} 340,92" fill="url(#chart-fill)"/><polyline points="${path}" stroke="var(--accent)" stroke-width="2" vector-effect="non-scaling-stroke" fill="none" stroke-linejoin="round" stroke-linecap="round"/></svg><div class="chart-axis"><span>${e(dateText(start,'short'))}<br>${amt(0)}</span><span>${e(dateText(chartEnd,'short'))}<br>${amt(totals.at(-1))}</span></div></div>`;
}
function cashHero(entries, totals) {
  return `<section class="hero"><span class="hero-orbit" aria-hidden="true"></span><div><p class="hero-label">Net cash flow</p><button class="hero-amount" data-action="drill" data-kind="cashflow" title="View cash flow entries">${e(money(totals.net))}</button><div class="hero-stats"><button data-action="drill" data-kind="income"><span>${icon('down',14)} Income</span><strong class="sign">${e(money(totals.income))}</strong></button><button data-action="drill" data-kind="spending"><span>${icon('up',14)} Expenses</span><strong class="sign">${e(money(totals.expense))}</strong></button></div></div>${spark(entries)}</section>`;
}
function breakdown(totals) {
  const sorted = Object.entries(totals.categories).filter(([,value]) => value !== 0).sort((a,b) => b[1] - a[1]);
  if (!sorted.length) return empty('No net spending by category for this period.');
  const hasRing=!ledger.settings.hide && sorted.every(([,value])=>value>0);
  let position = 0;
  const stops = hasRing ? sorted.map(([key,value]) => {
    const start = position;
    position += 100 * value / totals.expense;
    return `${palette[cat(key)?.color || 0]} ${start.toFixed(3)}% ${Math.min(100,position).toFixed(3)}%`;
  }) : [];
  const rows = sorted.map(([key,value]) => `<button class="legend-row" data-action="drill" data-kind="spending" ${attrId(key)}><span class="dot" style="--dot:${hasRing ? palette[cat(key)?.color || 0] : 'var(--border)'}"></span><span class="label">${e(cat(key)?.name || 'Uncategorized')}</span>${amt(value)}</button>`).join('');
  const ring=hasRing ? `<div class="donut" style="--stops:${stops.join(',')}"><span class="donut-total"><small>Total</small>${amt(totals.expense)}</span></div>` : '';
  return `<div class="${hasRing ? 'pie-layout' : 'chart-breakdown'}">${ring}<div class="legend">${rows}</div></div>`;
}
function activityRow(entry) {
  const category = entryCategory(entry);
  const account = entry.type === 'transfer' ? `${acc(entry.account)?.name} → ${acc(entry.to)?.name}` : acc(entry.account)?.name;
  const glyph = entry.type === 'transfer' || entry.type === 'refund' ? entry.type : cat(entry.category)?.icon;
  const signal = { income:'+', refund:'+', expense:'−', transfer:'' }[entry.type];
  return `<button type="button" class="item-row activity-row ${highlightedEntry===entry.id?'entry-highlight':''}" data-action="edit-entry" ${attrId(entry.id)}>${rowIcon(glyph)}
    <span><strong>${e(entry.name)}</strong><small class="desktop-label">${e(dateText(entry.date))}</small><small class="compact-label">${e(category)} · ${e(dateText(entry.date))}</small></span>
    <span class="row-cell">${e(category)}</span><span class="row-cell">${e(account)}</span>
    <span class="sign ${['income','refund'].includes(entry.type) ? 'positive' : ''}">${ledger.settings.hide ? '••••' : e(signal + money(enteredAmount(entry),entry.foreign?.currency))}
    ${entry.foreign && !ledger.settings.hide ? `<small>${e(money(entry.amount))}</small>` : ''}</span></button>`;
}
const tableHead = '<div class="table-head"><span></span><span>Entry</span><span>Category</span><span>Account</span><span>Amount</span></div>';
function balanceRows() {
  return ledger.accounts.slice(0,4).map(account => `<button type="button" class="item-row" data-action="drill" data-kind="account" ${attrId(account.id)}>${rowIcon(account.type === 'card' ? 'card' : 'wallet')}<span><strong>${e(account.name)}</strong><small>${e(accountTypes[account.type])}</small></span>${amt(accountBalance(ledger,account))}</button>`).join('');
}
function billCaption(due, kind) {
  return `${due < today() ? 'Overdue' : due === today() ? 'Due today' : kind === 'paycheck' ? 'Expected' : 'Due'}${due === today() ? '' : ` · ${dateText(due)}`}`;
}
function upcomingRows() {
  const items = billOccurrences(ledger,addDays(today(),14)).filter(item => !item.entry);
  if (!items.length) return empty('Nothing due in the next two weeks.');
  return items.slice(0,3).map(({bill,due}) => `<button type="button" class="item-row" data-action="confirm-bill" ${attrId(bill.id)} data-date="${e(due)}">${rowIcon(bill.kind === 'paycheck' ? 'wallet' : 'clock')}<span><strong>${e(bill.name)}</strong><small>${e(billCaption(due,bill.kind))}</small></span>${amt(bill.amount)}</button>`).join('');
}
function homePage() {
  const entries = periodEntries();
  const totals = summarize(ledger,entries);
  const recent = sortEntries(entries).slice(0,5);
  const tools = periodControl() + iconButton(ledger.settings.hide ? 'Show amounts' : 'Hide amounts','toggle-hide',ledger.settings.hide ? 'eye-off' : 'eye');
  return heading('Overview',tools) + cashHero(entries,totals)
    + `<div class="overview-grid">${panel('Spending by category',breakdown(totals),button('Insights','go','link-btn','',dataView('insights')))}${panel('Accounts',balanceRows(),button('All accounts','go','link-btn','',dataView('accounts')))}</div>`
    + `<div class="page-stack"><section class="recent-ledger"><div class="panel-head"><h2>Recent activity</h2>${button('All activity','go','link-btn','activity',dataView('activity'))}</div>${recent.length ? tableHead + recent.map(activityRow).join('') : empty('No entries for this period.')}</section>
    <div class="split-grid">${panel('Coming up',upcomingRows(),button('Bills','open-plan','link-btn','','data-plan="bills"'))}${panel('Budget watch',budgetWatch(totals),button('Budgets','open-plan','link-btn','','data-plan="budgets"'))}</div></div>`;
}

const option = (value,label,selected) => `<option value="${e(value)}" ${value === selected ? 'selected' : ''}>${e(label)}</option>`;
function select(name, values, selected, attrs = '') {
  return `<select name="${e(name)}" ${attrs}>${values.map(([value,label]) => option(value,label,selected)).join('')}</select>`;
}
const label = (caption, input, extra = '') => `<label class="field ${extra}"><span>${e(caption)}</span>${input}</label>`;
const textInput = (name,value = '',attrs = '') => `<input name="${name}" value="${e(value)}" ${attrs}>`;
const dateInput = (name,value = '',required = true,attrs = '') => textInput(name,value,`type="date" min="1000-01-01" max="9999-12-31" ${required ? 'required' : ''} ${attrs}`);
const amountInput = (name,value = '',required = true) => textInput(name,formAmount(value),`inputmode="decimal" placeholder="0.00" maxlength="16" ${required ? 'required' : ''}`);
const textArea = (name,value) => `<textarea name="${name}" maxlength="2000">${e(value)}</textarea>`;
const accountOptions = () => ledger.accounts.map(a => [a.id,a.name]);
const projectOptions = () => ledger.projects.map(p => [p.id,p.name]);
function categoryPicker(name, selected, {first = 'expense', attrs = 'required', overall = false, used = [], search = ''} = {}) {
  const other = first === 'expense' ? 'income' : 'expense';
  const groups = [first,other].map(type => {
    const choices = ledger.categories.filter(c => c.type === type && (!c.archived || selected === c.id) && (selected === c.id || c.name.toLowerCase().includes(search.toLowerCase())));
    const options = choices.map(c => {
      const inUse = used.includes(c.id);
      const suffix = c.archived ? ' (archived)' : inUse ? ' (budget exists)' : '';
      return `<option value="${e(c.id)}" ${c.id === selected ? 'selected' : ''} ${inUse ? 'disabled' : ''}>${e(c.name + suffix)}</option>`;
    });
    const title = type === 'expense' ? 'Expense categories' : 'Income categories';
    return options.length ? `<optgroup label="${title}">${options.join('')}</optgroup>` : '';
  });
  return `<select name="${e(name)}" ${attrs}>${overall ? option('','Overall spending',selected) : ''}${groups.join('')}</select>`;
}
function filteredActivity() {
  const scope = selectedEntryIds ? ledger.transactions.filter(entry=>selectedEntryIds.has(entry.id)) : filters.range === 'period' ? periodEntries() : ledger.transactions;
  const query = filters.q.trim().toLowerCase();
  const rows = sortEntries(scope.filter(entry => {
    const terms = [entry.name,entry.note,entryCategory(entry),acc(entry.account)?.name,acc(entry.to)?.name].join(' ').toLowerCase();
    const inRange = filters.range !== 'custom' || ((!filters.from || entry.date >= filters.from) && (!filters.until || entry.date <= filters.until));
    return inRange && (!query || terms.includes(query)) && (!filters.type || entry.type === filters.type || (filters.type === 'spending' && ['expense','refund'].includes(entry.type)) || (filters.type === 'cashflow' && entry.type !== 'transfer'))
      && (!filters.category || categoryIds(entry).includes(filters.category))
      && (!filters.account || entry.account === filters.account || entry.to === filters.account)
      && (!filters.project || getProject(entry) === filters.project);
  }));
  if (activityOrder === 'amount') rows.sort((a,b)=>b.amount-a.amount);
  if (activityOrder === 'name') rows.sort((a,b)=>a.name.localeCompare(b.name));
  return rows;
}
function activityResults() {
  const entries = filteredActivity();
  if (!entries.length) return empty('No entries match these filters.');
  let previousDate;
  return `<div data-columns="${[...activityColumns].join(' ')}">` + tableHead + entries.map(entry => {
    const group = activityOrder === 'date' && entry.date !== previousDate ? `<h3 class="group-label">${e(dateText(entry.date))}</h3>` : '';
    previousDate = entry.date;
    return group + activityRow(entry);
  }).join('') + '</div>';
}
function activityPage() {
  const drillSummary=reportDetail ? `<div class="report-detail">${button('Back to report','back-to-report','ghost')}<span>${e(reportDetail.title)} · ${e(reportDetail.percentage && !ledger.settings.hide ? (reportDetail.amount/100).toFixed(2)+'%' : money(reportDetail.amount))} in the selected result</span></div>` : '';
  return heading('Activity',button('New entry','new-entry','primary','plus')) + `<div class="page-stack">${drillSummary}${panel('Transactions',`<form class="filter" id="filters" role="search">
    ${label('Search',textInput('q',filters.q,'type="search" placeholder="Search this table · Ctrl+F"'))}
    ${label('Type',select('type',[['','All types'],['expense','Expense'],['income','Income'],['transfer','Transfer'],['refund','Refund'],['spending','Expenses and refunds'],['cashflow','Cash flow']],filters.type))}
    ${label('Category',select('category',[['','All categories'],...ledger.categories.map(c => [c.id,c.name])],filters.category))}
    ${label('Account',select('account',[['','All accounts'],...accountOptions()],filters.account))}
    ${label('Project',select('project',[['','All projects'],...projectOptions()],filters.project))}
    </form><div class="inline-actions">${select('range',[['all','All dates'],['period','Selected period'],['custom','Custom dates']],filters.range,'id="activity-range" aria-label="Date range"')}${filters.range === 'period' ? periodControl() : ''}${button('Clear filters','clear-filters','link-btn')}${engine ? select('sort',[['date','Newest'],['amount','Largest amount'],['name','Description']],activityOrder,'id="activity-sort" aria-label="Sort transactions"')+
    `<label class="check"><input type="checkbox" data-activity-column="category" ${activityColumns.has('category')?'checked':''}> Category column</label><label class="check"><input type="checkbox" data-activity-column="account" ${activityColumns.has('account')?'checked':''}> Account column</label>` : ''}</div>${filters.range === 'custom' ? `<div class="custom-dates">${label('From',dateInput('from',filters.from,false,'form="filters"'))}${label('Through',dateInput('until',filters.until,false,'form="filters"'))}</div>` : ''}<div id="activity-results">${activityResults()}</div>`)}</div>`;
}

function accountsPage() {
  const balances = ledger.accounts.map(account => [account,accountBalance(ledger,account)]);
  const assets = balances.filter(([a]) => a.type !== 'card').reduce((sum,[,value]) => sum + value,0);
  const cardBalance = balances.filter(([a]) => a.type === 'card').reduce((sum,[,value]) => sum + value,0);
  return heading('Accounts',button('Add account','edit-account','primary','plus'))
    + `<div class="page-stack"><div class="utility-grid">${metric('Cash & bank',assets)}${metric('Cards owed',-cardBalance)}${metric('Net balance',assets + cardBalance)}</div>
    <div class="record-grid">${balances.map(([account,balance]) => `<section class="panel">
    <div class="panel-title-row"><div><h2>${e(account.name)}</h2><p class="small muted">${e(accountTypes[account.type])}</p></div>${rowIcon(account.type === 'card' ? 'card' : 'wallet')}</div>
    <div class="account-amount">${amt(account.type === 'card' ? -balance : balance)}</div>
    ${account.type === 'card' ? '<p class="small muted">Amount owed</p>' : ''}
    <div class="inline-actions">${button('Entries','drill','secondary','','data-kind="account" ' + attrId(account.id))}${idButton('Edit','edit-account',account.id,'ghost')}${ledger.accounts.length > 1 ? idButton(account.type === 'card' ? 'Pay card' : 'Transfer','account-transfer',account.id,'ghost') : ''}</div></section>`).join('')}</div></div>`;
}
function metric(title, value) {
  return `<div class="metric-card"><span>${e(title)}</span><strong>${e(money(value))}</strong></div>`;
}
function progress(value, max, over = true) {
  const pct = Math.min(100,Math.max(0,100 * value / (max || 1)));
  return `<div class="progress ${over && value > max && !ledger.settings.hide ? 'over' : ''}" aria-hidden="true"><div style="width:${ledger.settings.hide ? 0 : pct}%"></div></div>`;
}
function budgetWatch(totals) {
  if (!ledger.budgets.length) return empty('Set a limit to track what you have left.');
  const rows = ledger.budgets.map(budget => {
    const used = budget.category ? totals.categories[budget.category] || 0 : totals.expense;
    return { budget, used };
  }).sort((a,b) => b.used / b.budget.amount - a.used / a.budget.amount).slice(0,3);
  return rows.map(({budget,used}) => {
    const left = budget.amount - used;
    return `<div class="summary-row"><span>${e(budget.category ? cat(budget.category)?.name : 'Overall')}</span><span class="sign ${left < 0 && !ledger.settings.hide ? 'negative' : ''}">${e(money(Math.abs(left)))}${ledger.settings.hide ? '' : left < 0 ? ' over' : ' left'}</span></div>`;
  }).join('');
}
function planPage() {
  const tabs = Object.entries(planTabs).map(([key,title]) => `<button id="tab-${key}" type="button" data-action="open-plan" data-plan="${key}" role="tab" aria-controls="plan-content" aria-selected="${key === plan}" tabindex="${key === plan ? 0 : -1}">${e(title)}</button>`).join('');
  const pages = {bills:billsContent,budgets:budgetsContent,goals:goalsContent,projects:projectsContent};
  return heading('Plan',engine ? button('Planning workspace','go','secondary','','data-view="finance"') : '') + `<div class="page-stack"><div class="plan-tabs" role="tablist" aria-label="Planning sections">${tabs}</div><div class="page-stack" id="plan-content" role="tabpanel" aria-labelledby="tab-${plan}">${pages[plan]()}</div></div>`;
}
function billLine({bill,due,entry}) {
  return `<div class="bill-row"><div class="item-row">${rowIcon(entry ? 'check' : bill.kind === 'paycheck' ? 'wallet' : 'clock')}
    <span><strong>${e(bill.name)}</strong><small>${e(entry ? `Recorded ${dateText(entry.date)}` : billCaption(due,bill.kind))}${bill.interval ? ' · ' + e(intervals[bill.interval]) : ''}</small></span>${amt(entry?.amount ?? bill.amount)}</div>
    ${entry ? idButton('View','edit-entry',entry.id,'ghost') : button('Confirm','confirm-bill','secondary','',`${attrId(bill.id)} data-date="${e(due)}"`)}</div>`;
}
function billsContent() {
  const horizon = addDays(today(),31);
  const occurrences = billOccurrences(ledger,horizon);
  const overdue = occurrences.filter(({due,entry}) => !entry && due < today());
  const upcoming = occurrences.filter(({due,entry}) => !entry && due >= today());
  // History is based on posted entries so it survives schedule edits and removals.
  const posted = sortEntries(ledger.transactions.filter(t => t.billId));
  const schedules = ledger.bills.map(bill => `<button type="button" class="item-row" data-action="edit-bill" ${attrId(bill.id)}>${rowIcon(bill.kind === 'paycheck' ? 'wallet' : 'plan')}<span><strong>${e(bill.name)}</strong><small>${e({bill:'Bill',subscription:'Subscription',paycheck:'Paycheck'}[bill.kind])} · ${e(intervals[bill.interval])}</small></span>${amt(bill.amount)}</button>`).join('');
  const annualFactors = {weekly:52,biweekly:26,monthly:12,quarterly:4,yearly:1};
  const subAnnual = ledger.bills.filter(bill => bill.kind === 'subscription').reduce((sum,bill) => sum + bill.amount * annualFactors[bill.interval],0);
  const add = button('Add schedule','edit-bill','primary','plus');
  return `<div class="split-grid">${panel('Due in the next 31 days',upcoming.length ? upcoming.map(billLine).join('') : empty('No upcoming occurrences.'),add)}
    ${panel('Recurring schedules',schedules || empty('Add a bill, subscription, or expected paycheck.'))}</div>
    ${overdue.length ? panel('Overdue',overdue.map(billLine).join('')) : ''}
    <div class="split-grid">${panel('Subscription costs',`<div class="summary-row"><span>Monthly average</span>${amt(Math.round(subAnnual / 12))}</div><div class="summary-row"><span>Annual estimate</span>${amt(subAnnual)}</div>`)}
    ${panel('Recently confirmed',posted.length ? posted.slice(0,5).map(entry => billLine({bill:{name:entry.name,interval:ledger.bills.find(b => b.id === entry.billId)?.interval},due:entry.due,entry})).join('') : empty('Confirmed bills and paychecks will appear here.'))}</div>`;
}
function budgetsContent() {
  const totals = summarize(ledger,periodEntries());
  const cards = ledger.budgets.map(budget => {
    const word = budget.category ? cat(budget.category)?.name : 'Overall budget';
    const used = budget.category ? totals.categories[budget.category] || 0 : totals.expense;
    const remaining = budget.amount - used;
    return `<section class="panel"><h2>${e(word)}</h2><div class="account-amount">${amt(Math.abs(remaining),remaining < 0 && !ledger.settings.hide ? 'negative' : '')}</div>
      <p class="small muted">${ledger.settings.hide ? 'Amount hidden' : remaining < 0 ? 'Over budget' : 'Left to spend'}</p>
      ${progress(used,budget.amount)}<div class="progress-info"><span>${amt(used)} spent</span><span>${amt(budget.amount)} limit</span></div>
      <div class="inline-actions">${button('Entries','drill','secondary','',`data-kind="spending" ${attrId(budget.category)}`)}${idButton('Edit','edit-budget',budget.id,'ghost')}</div></section>`;
  });
  return `<div class="inline-actions section-tools">${periodControl()}${button('Add budget','edit-budget','primary','plus')}</div>${cards.length ? `<div class="record-grid">${cards.join('')}</div>` : panel('Budgets',empty('Create an overall spending limit or give one category its own budget.'))}`;
}
function goalsContent() {
  const cards = ledger.goals.map(goal => {
    const progressValue = goal.contributions.reduce((sum, item) => sum + item.amount,0);
    const left = Math.max(0,goal.target - progressValue);
    const months = goal.date ? Math.max(1,Math.ceil((asDate(goal.date) - asDate(today())) / (86400000 * 30.4375))) : 0;
    const estimate = goal.date && goal.date > today() && left > 0 ? `${money(Math.ceil(left / months))} per month to reach your goal` : '';
    return `<section class="panel"><h2>${e(goal.name)}</h2><div class="account-amount">${amt(progressValue)}</div>
      <p class="small muted">of ${amt(goal.target)}${goal.date ? ` · By ${e(dateText(goal.date,'long'))}` : ''}</p>
      ${progress(progressValue,goal.target,false)}${estimate ? `<p class="small muted">${e(estimate)}</p>` : ''}
      <div class="inline-actions">${idButton('Contribute','edit-contribution',goal.id,'primary','plus')}${idButton('History','goal-history',goal.id,'secondary')}${idButton('Edit','edit-goal',goal.id,'ghost')}</div></section>`;
  });
  return `<div class="inline-actions section-tools">${button('Add savings goal','edit-goal','primary','plus')}</div>${cards.length ? `<div class="record-grid">${cards.join('')}</div>` : panel('Savings goals',empty('Set a target amount and record money you set aside.'))}`;
}
function projectsContent() {
  const cards = ledger.projects.map(project => {
    const entries = ledger.transactions.filter(entry => getProject(entry) === project.id);
    const totals = summarize(ledger,entries);
    return `<section class="panel"><h2>${e(project.name)}</h2><div class="account-amount">${amt(totals.expense)}</div>
      <p class="small muted">Spent${project.budget ? ` of ${amt(project.budget)} budget` : ''} · ${entries.length} ${entries.length === 1 ? 'entry' : 'entries'}</p>
      ${project.budget ? progress(totals.expense,project.budget) : ''}${project.note ? `<p class="project-note small muted">${e(project.note)}</p>` : ''}
      <div class="inline-actions">${button('Entries','drill','secondary','','data-kind="project" ' + attrId(project.id))}${idButton('Add entry','project-entry',project.id,'ghost','plus')}${idButton('Edit','edit-project',project.id,'ghost')}</div></section>`;
  });
  return `<div class="inline-actions section-tools">${button('Add trip or project','edit-project','primary','plus')}</div>${cards.length ? `<div class="record-grid">${cards.join('')}</div>` : panel('Trips & projects',empty('Group the expenses for a trip, a move, or a project across months.'))}`;
}
function insightsPage() {
  const entries = periodEntries();
  const previousKey = moveMonth(period,-1);
  const current = summarize(ledger,entries);
  const previous = summarize(ledger,periodEntries(previousKey));
  const signed = amount => ledger.settings.hide ? '••••' : `${amount > 0 ? '+' : ''}${money(amount)}`;
  const changeRows = ['income','expense','net'].map(key => `<div class="summary-row"><span>${{income:'Income',expense:'Expenses',net:'Net cash flow'}[key]}</span><span class="sign">${e(signed(current[key]-previous[key]))}</span></div>`).join('');
  const categoryKeys = [...new Set([...Object.keys(current.categories),...Object.keys(previous.categories)])];
  const shifts = categoryKeys.map(key => [key,(current.categories[key] || 0) - (previous.categories[key] || 0)]).filter(([,change]) => change !== 0).sort((a,b) => Math.abs(b[1]) - Math.abs(a[1]));
  const shiftRows = shifts.length ? shifts.slice(0,5).map(([key,change]) => `<button type="button" class="item-row" data-action="drill" data-kind="spending" ${attrId(key)}>${rowIcon(cat(key)?.icon)}<span><strong>${e(cat(key)?.name)}</strong></span><span class="sign">${e(signed(change))}</span></button>`).join('') : empty('No category changes for these periods.');
  const sources = Object.entries(current.sources).sort((a,b) => b[1] - a[1]).map(([key,amount]) => `<button class="item-row" data-action="drill" data-kind="income" ${attrId(key)}>${rowIcon(cat(key)?.icon)}<span><strong>${e(cat(key)?.name)}</strong></span>${amt(amount)}</button>`).join('');
  const trend = Array.from({length:6},(_,index) => moveMonth(period,index-5)).map(key => [key,summarize(ledger,periodEntries(key))]);
  const max = Math.max(1,...trend.flatMap(([,totals]) => [totals.income,Math.abs(totals.expense)]));
  const bars = trend.map(([key,totals]) => `<div class="trend-month"><div class="trend-bars" aria-hidden="true"><i style="height:${ledger.settings.hide ? 0 : 100 * totals.income / max}%"></i><i style="height:${ledger.settings.hide ? 0 : 100 * Math.abs(totals.expense) / max}%"></i></div>${button(monthText(key,false).split(' ')[0],'set-period','link-btn','',`data-date="${key}" aria-label="${e(`${monthText(key)}, income ${money(totals.income)}, expenses ${money(totals.expense)}`)}"`)}</div>`).join('');
  const trendValues=`<div class="report-scroll"><table class="report-table"><thead><tr><th scope="col">Period</th><th scope="col">Income</th><th scope="col">Expenses</th></tr></thead><tbody>${trend.map(([key,totals])=>`<tr><th scope="row">${e(cycleLabel(key))}</th><td>${amt(totals.income)}</td><td>${amt(totals.expense)}</td></tr>`).join('')}</tbody></table></div>`;
  return heading('Insights',periodControl()+(engine ? button('Reports','go','secondary','','data-view="reports"') : '')) + `<div class="page-stack">${cashHero(entries,current)}
    ${panel('Six-period trend',`<div class="trend-legend"><span><i></i>Income</span><span><i></i>Expenses</span></div><div class="trend">${bars}</div>${trendValues}`)}
    <div class="split-grid">${panel('Spending by category',breakdown(current))}${panel('Income sources',sources || empty('No income recorded for this period.'))}</div>
    <div class="split-grid">${panel('Period comparison',changeRows,'',`Versus ${cycleLabel(previousKey)}`)}${panel('Biggest category changes',shiftRows)}</div>
    ${panel('Period review',`<form id="review-form" class="page-stack">${label('Review note',textArea('note',ledger.notes[period] || ''))}<div>${button('Save note','save-note','primary')}</div></form>`,'','Keep a note about anything unusual this period.')}</div>`;
}

function settingsPage() {
  const s = ledger.settings;
  const currencyLocked = hasLedgerAmounts(ledger);
  const prefs = `<form id="preferences"><div class="settings-fields">
    ${label('Ledger currency',select('currency',currencies.map(c => [c,c]),s.currency,currencyLocked ? 'disabled' : ''))}
    ${label('Date format',select('dateStyle',[['short','Short'],['long','Long'],['iso','Year-month-day']],s.dateStyle))}
    ${label('Appearance',select('theme',[['system','Match device'],['light','Light'],['dark','Dark']],s.theme))}
    ${label('Cycle start day',select('startDay',Array.from({length:28},(_,i) => [String(i+1),`Day ${i+1}`]),String(s.startDay)))}
    <label class="check"><input type="checkbox" name="hide" ${s.hide ? 'checked' : ''}> Hide amounts</label>
    </div><div class="inline-actions"><button type="submit" class="primary">Save preferences</button></div></form>`;
  const rows = ledger.categories.map(category => `<button type="button" class="item-row" data-action="edit-category" ${attrId(category.id)}>${rowIcon(category.icon)}<span><strong>${e(category.name)}</strong><small>${category.type === 'income' ? 'Income' : 'Expense'}${category.archived ? ' · Archived' : ''}</small></span>${icon('edit',16)}</button>`).join('');
  const favorites = ledger.favorites.map(item => `<div class="summary-row"><span>${e(item.name)} · ${amt(item.amount)}</span><div class="inline-actions">${idButton('Use','favorite-entry',item.id,'secondary')}${idButton('Remove','remove-favorite',item.id,'ghost')}</div></div>`).join('');
  const data = `<div class="page-stack"><p class="small muted">A full backup includes all ledger data and settings. You can protect the file with a password. CSV exports are readable by anyone with the file.</p><div class="inline-actions">
    ${button('Download backup','backup','secondary','download')}${button('Restore backup','restore','secondary')}${button('Export CSV','csv','secondary','download')}${engine ? financeWorkspace.settings() : ''}</div></div>`;
  const updates = `<div class="inline-actions">
    ${button('Check for updates','check-update','secondary','',!serviceWorker || updatePending || updateReady ? 'disabled' : '')}
    ${button('Reload to update','reload-update','primary','',`id="settings-update-reload" ${updateReady ? '' : 'hidden'}`)}
    </div><p id="update-status" class="small muted update-status" role="status">${e(updateStatus)}</p>`;
  const install = `<p class="small muted">On iPhone, open Mizan in Safari and choose <strong>Share → Add to Home Screen</strong>. On Android, open it in Chrome and choose <strong>Install app</strong> or <strong>Add to Home screen</strong> from the menu.</p>`;
  const about = '<p class="small muted">Published by CipherVaults. Credits to Mohamed Sayed.</p>';
  return heading('Settings') + `<div class="page-stack"><div class="split-grid">
    <div class="page-stack">${panel('App lock',appLockSettings())}${panel('Preferences',prefs,'',currencyLocked ? 'The ledger currency stays fixed once amounts are recorded. Choose EGP or USD on individual entries.' : 'The ledger currency is used for balances, budgets, and reports.')}${panel('Data & backups',data)}${panel('Favorites',favorites || empty('Save an entry as a favorite to reuse it from the entry form.'))}${panel('App updates',updates)}${panel('Home screen',install,mode === 'personal' ? button('Open sample ledger','demo','link-btn') : '')}${panel('About Mizan',about)}</div>
    ${panel('Categories',rows,button('Add category','edit-category','secondary','plus'),'Rename, reorder, or archive categories.')}</div></div>`;
}

let modalSubmit;
function showDialog(title, content, onSubmit, options = {}) {
  const { submit = 'Save', actions = '', focus = 'input:not([type=checkbox]), select, textarea', drawer=false } = options;
  dialog.dataset.layout=drawer?'drawer':'dialog';
  modalSubmit = onSubmit;
  dialog.innerHTML = `<div class="modal-inner"><header class="modal-head"><h2 id="dialog-title">${e(title)}</h2>${iconButton('Close','close','close')}</header>
    <form id="dialog-form" class="modal-body">${content}<p class="form-error" role="alert" hidden></p><footer class="modal-foot">${actions}${onSubmit ? `<button type="submit" class="primary">${icon('check',17)}${e(submit)}</button>` : ''}</footer></form></div>`;
  if (!dialog.open) dialog.showModal();
  if (focus) dialog.querySelector(focus)?.focus({preventScroll:true});
}
function formError(message) {
  const field = dialog.querySelector('.form-error');
  if (!field) { notify(message); return; }
  field.textContent = message;
  field.hidden = false;
}
async function update(mutator, message, entryToUndo) {
  const previous=ledger;
  const next = structuredClone(ledger);
  mutator(next);
  if (engine) {
    for (const key of ['accounts','categories','transactions','bills','budgets','goals','projects','favorites','assets','debtPlans','rules','reconciliations','scenarios','reports','measures','importProfiles','monthCloses']) {
      const ids = new Set(next[key].map(item=>item.id));
      const deleted = ledger[key].filter(item=>!ids.has(item.id)).map(item=>item.id);
      const known = next.tombstones[key] ?? [];
      if (deleted.length || known.length) next.tombstones[key] = [...new Set([...known,...deleted])].filter(id=>!ids.has(id));
    }
  }
  await save(next,message);
  if (entryToUndo) {
    undoEntry={previous,id:entryToUndo,current:ledger,message};
    highlightedEntry=entryToUndo;
    render();
  }
}
function put(list, item) {
  const index = list.findIndex(row => row.id === item.id);
  if (index < 0) list.push(item);
  else list[index] = item;
}
function drop(list, id) {
  const index = list.findIndex(row => row.id === id);
  if (index >= 0) list.splice(index,1);
}
function positiveAmount(raw) {
  const value = minor(raw);
  if (!(value > 0)) throw new Error('Enter a positive amount with up to two decimal places.');
  return value;
}
function named(raw) {
  if (!raw?.trim()) throw new Error('Enter a name.');
  return raw.trim();
}
function confirmAction(title, message, apply, submit = 'Delete') {
  showDialog(title,`<p>${e(message)}</p>`,apply,{submit,focus:'.modal-foot .primary'});
}
const confirmDelete = (record, message) => idButton('Delete','delete-record',record,'ghost danger',message);
function linkedRefunds(entry) {
  return ledger.transactions.filter(t => t.original === entry?.id && t.type === 'refund');
}
let entryContext;
function showEntry(configuration = {}) {
  entryContext = configuration;
  drawEntry();
}
function splitRow(part = {}) {
  return `<div class="split-part">${categoryPicker('partCategory',part.category,{attrs:'aria-label="Split category" required'})}
    ${textInput('partAmount',formAmount(part.amount),'aria-label="Split amount" inputmode="decimal" placeholder="0.00" maxlength="16" required')}
    ${iconButton('Remove split row','remove-split-row','close')}</div>`;
}
function drawEntry(keepFocus = false) {
  const { existing, draft = {}, source, due, original, isDuplicate = false } = entryContext;
  const values = { ...existing, ...draft };
  const type = original || existing?.type === 'refund' ? 'refund' : values.type || 'expense';
  const entered = values.foreign;
  const partList = values.parts?.map((part,index) => ({...part,amount:entered?.parts?.[index] ?? part.amount}));
  const recentCategories = type === 'expense' || type === 'income' ? [...new Set(sortEntries(ledger.transactions).filter(item => item.type === type).map(item => item.category))]
    .filter(id => id && !cat(id)?.archived).slice(0,3) : [];
  const category = values.category || recentCategories[0];
  const refundOriginal = original || txn(existing?.original);
  const base = ledger.settings.currency;
  const locked = Boolean(refundOriginal || linkedRefunds(existing).length);
  const currency = draft.entryCurrency ?? (refundOriginal || values).foreign?.currency ?? base;
  const lastRate = engine ? sortEntries(ledger.transactions).find(entry=>entry.foreign?.currency===currency)?.foreign?.rate : undefined;
  const rate = (Object.hasOwn(draft,'rate') ? draft.rate : (refundOriginal || values).foreign?.rate) ?? lastRate;
  const currencyField = locked
    ? `<div class="field"><span>Currency</span><strong>${e(currency)}</strong></div>`
    : label('Currency',select('entryCurrency',entryCurrencyOptions(base).map(c => [c,c]),currency,'aria-label="Currency"'));
  const rateField = currency === base ? '' : locked
    ? `<p class="small muted">1 ${e(currency)} = ${e(rate)} ${e(base)}</p>`
    : label(`Exchange rate (1 ${currency} in ${base})`,textInput('exchangeRate',rate || '', 'inputmode="decimal" maxlength="18" required'));
  const favorites = !existing && !source && !refundOriginal && ledger.favorites.length ? `<div class="inline-actions"><span class="small muted">Favorites</span>${ledger.favorites.slice(0,5).map(f => idButton(f.name,'favorite-entry',f.id,'ghost')).join('')}${ledger.favorites.length > 5 ? button('All favorites','entry-settings','link-btn') : ''}</div>` : '';
  const choices = source || refundOriginal ? '' : `<div class="entry-type" role="group" aria-label="Entry type">${[['expense','Expense','up'],['income','Income','down'],['transfer','Transfer','transfer']].map(([key,title,glyph]) => `<button type="button" data-action="entry-type" data-kind="${key}" aria-pressed="${key === type}" ${key === 'transfer' && ledger.accounts.length < 2 ? 'disabled title="Add another account to make a transfer"' : ''} ${(linkedRefunds(existing).length || existing?.billId) && key !== existing?.type ? 'disabled' : ''}>${icon(glyph,15)}${title}</button>`).join('')}</div>`;
  const accounts = accountOptions();
  const recentAccount = engine ? sortEntries(ledger.transactions)[0]?.account : undefined;
  const sourceAccount = values.account || recentAccount || accounts[0]?.[0];
  const categoryField = type === 'transfer' ? label('To account',select('to',accounts.filter(([id]) => id !== sourceAccount),values.to,'required'))
    : type === 'refund' ? `<div class="field"><span>Original expense</span><strong>${e(refundOriginal?.name)}</strong></div>`
    : partList ? '' : label('Category',categoryPicker('category',category,{first:type,attrs:'aria-label="Category" required'}));
  const categoryExtras = type !== 'expense' && type !== 'income' ? '' : `
    ${engine && !partList ? `<div class="inline-actions">${label('Find a category',textInput('categorySearch','','type="search" placeholder="Search the list"'))}${button('New category','entry-category','secondary','plus')}</div>` : ''}

    ${!partList && recentCategories.length ? `<div class="inline-actions"><span class="small muted">Recent</span>${recentCategories.map(id => idButton(cat(id).name,'quick-category',id,'ghost')).join('')}</div>` : ''}
    ${type === 'expense' ? (partList ? `<div><p class="small muted">Split across categories</p><div id="split-rows">${partList.map(splitRow).join('')}</div><div class="inline-actions">${button('Add category row','add-split-row','secondary','plus')}${button('Use one category','toggle-split','ghost')}</div></div>` : button('Split expense','toggle-split','ghost')) : ''}`;
  const editingTools = existing ? [
    button('Copy entry link','copy-entry-link','ghost','link',attrId(existing.id)),
    ...(existing.type === 'expense' ? [button('Refund','refund-entry','ghost')] : []),
    ...(existing.type !== 'refund' ? [button('Duplicate','duplicate-entry','ghost'),button('Save favorite','save-existing-favorite','ghost')] : []),
  ].join('') : '';
  const otherRefunds = refundOriginal ? linkedRefunds(refundOriginal).filter(item => item.id !== existing?.id) : [];
  const remaining = refundOriginal ? enteredAmount(refundOriginal) - otherRefunds.reduce((sum,item) => sum + enteredAmount(item),0) : 0;
  const remainingBase = refundOriginal ? refundOriginal.amount - otherRefunds.reduce((sum,item) => sum + item.amount,0) : 0;
  const content = `${choices}<div class="entry-money">${label('Amount',amountInput('amount',entered?.amount ?? values.amount ?? (refundOriginal ? remaining : undefined)),'entry-amount')}${currencyField}</div>${rateField}
    ${engine && currency !== base && !locked ? '<p id="entry-conversion" class="small muted" aria-live="polite"></p>' : ''}
    ${refundOriginal ? `<p class="small muted">${e(money(remaining,currency))} available to refund.</p>` : ''}
    <div class="form-grid">${label(type === 'transfer' ? 'From account' : 'Account',select('account',accounts,sourceAccount,'required'))}${categoryField}</div>${categoryExtras}
    <div class="form-grid">${label('Description',textInput('name',values.name || '','maxlength="100" placeholder="Optional"'))}${label('Date',dateInput('date',values.date || today()))}</div>
    <details class="entry-details" ${values.note || values.project || values.favorite || existing ? 'open' : ''}><summary>${icon('plan',16)}More details</summary>${favorites}
    ${type === 'expense' || type === 'income' ? label('Trip or project',select('project',[['','None'],...projectOptions()],values.project || '')) : ''}
    ${label('Note',textArea('note',values.note || ''))}
    ${!existing && !source && type !== 'refund' ? `<label class="check"><input type="checkbox" name="favorite" ${values.favorite ? 'checked' : ''}> Save as a favorite</label>` : ''}
    ${editingTools ? `<div class="inline-actions">${editingTools}</div>` : ''}</details>`;
  const title = existing ? 'Edit entry' : source ? 'Confirm occurrence' : refundOriginal ? 'Record refund' : isDuplicate ? 'Duplicate entry' : 'New entry';
  showDialog(title,content,async data => {
    if (engine && existing) calc({op:'check-edit',id:existing.id});
    const nativeAmount = positiveAmount(data.get('amount'));
    const foreignRate = currency === base ? undefined : locked ? rate : exchangeRate(data.get('exchangeRate'));
    if (currency !== base && !Number.isFinite(foreignRate)) throw new Error('Enter a positive exchange rate with up to eight decimal places.');
    if (refundOriginal && nativeAmount > remaining) throw new Error('The refund exceeds the unrefunded amount.');
    const converted = foreignRate ? convertAmount(nativeAmount,foreignRate) : nativeAmount;
    let amount = converted;
    if (refundOriginal && foreignRate) {
      if (existing && nativeAmount === enteredAmount(existing)) amount = existing.amount;
      else amount = nativeAmount === remaining ? remainingBase : Math.min(converted,remainingBase - 1);
    }
    if (amount < 1 || amount > 99999999999) throw new Error('The converted amount is outside the supported range.');
    const date = data.get('date');
    const account = data.get('account');
    const name = data.get('name').trim() || (type === 'transfer' ? 'Transfer' : type === 'refund' ? `Refund · ${refundOriginal.name}`.slice(0,100) : cat(data.get('category'))?.name || 'Split expense');
    const entry = {
      id:existing?.id || uid(), type, amount, date, account, name, project:data.get('project') || '',
      note:data.get('note').trim(), created:existing?.created || Date.now(),
    };
    if (foreignRate) entry.foreign = {currency,amount:nativeAmount,rate:foreignRate};
    if (type === 'transfer') {
      entry.to = data.get('to');
      if (!entry.to || entry.to === account) throw new Error('Choose two different accounts.');
    } else if (type === 'refund') {
      if (date < refundOriginal.date) throw new Error('The refund date must be on or after the original expense.');
      entry.original = refundOriginal.id;
    } else if (partList) {
      const partCategories = data.getAll('partCategory');
      entry.parts = data.getAll('partAmount').map((value,index) => ({category:partCategories[index],amount:positiveAmount(value)}));
      if (entry.parts.length < 2) throw new Error('Add at least two category rows, or use one category.');
      if (entry.parts.reduce((sum,part) => sum + part.amount,0) !== nativeAmount) throw new Error('Split amounts must add up to the entry amount.');
      if (foreignRate) {
        entry.foreign.parts = entry.parts.map(part => part.amount);
        let total = 0;
        for (const part of entry.parts) {
          const previous = convertAmount(total,foreignRate);
          total += part.amount;
          part.amount = convertAmount(total,foreignRate) - previous;
          if (part.amount < 1) throw new Error('Each split must convert to at least 0.01 in the ledger currency.');
        }
      }
      entry.category = entry.parts[0].category;
    } else {
      entry.category = data.get('category');
      if (!entry.category) throw new Error('Add or unarchive a category in Settings first.');
    }
    if (source || existing?.billId) {
      entry.billId = source?.id || existing.billId;
      entry.due = due || existing.due;
    }
    const refunds = linkedRefunds(existing);
    if (refunds.length && (nativeAmount < refunds.reduce((sum,r) => sum + enteredAmount(r),0) || amount < refunds.reduce((sum,r) => sum + r.amount,0) || refunds.some(r => r.date < date))) throw new Error('The amount and date must cover the refunds already linked to this expense.');
    await update(next => {
      put(next.transactions,entry);
      if (data.get('favorite')) next.favorites.push(makeFavorite(entry));
    },source ? 'Occurrence recorded.' : existing ? 'Entry updated.' : 'Entry added.',existing?.id);
    dialog.close();
  },{drawer:true,submit:existing ? 'Save changes' : source ? 'Confirm entry' : 'Save entry',actions:existing ? button('Delete','delete-entry','ghost danger') : '',focus:keepFocus ? '' : '[name="amount"]'});
}
function captureDraft() {
  const data = new FormData(dialog.querySelector('form'));
  const partAmounts = data.getAll('partAmount');
  const partCategories = data.getAll('partCategory');
  const parts = partAmounts.map((value,i) => ({category:partCategories[i],amount:minor(value)}));
  const rawAmount = data.get('amount');
  return {
    ...entryContext.draft, foreign:undefined, amount:minor(rawAmount),
    entryCurrency:data.get('entryCurrency') ?? entryContext.draft?.entryCurrency,
    rate:data.get('exchangeRate') ?? entryContext.draft?.rate ?? entryContext.existing?.foreign?.rate, date:data.get('date'), account:data.get('account'),
    name:data.get('name'), note:data.get('note'), category:data.get('category'),
    project:data.get('project') || '', to:data.get('to'), favorite:Boolean(data.get('favorite')),
    parts:parts.length ? parts : undefined,
  };
}
function makeFavorite(entry) {
  const { id, billId, due, created, ...draft } = entry;
  return {...draft,id:uid()};
}
const editTools = (existing, key) => existing ? confirmDelete(key) : '';
function editAccount(id) {
  const existing = acc(id);
  const type = existing?.type || 'cash';
  showDialog(existing ? 'Edit account' : 'Add account',`${label('Name',textInput('name',existing?.name || '','required maxlength="100"'))}
    ${label('Type',select('type',Object.entries(accountTypes),type))}
    ${label('Opening balance',amountInput('opening',existing ? existing.opening * (['card','loan'].includes(type) ? -1 : 1) : 0))}
    <p class="small muted">For a credit card or loan, enter the amount owed as a positive number.</p>`,async data => {
    const opening = minor(data.get('opening'));
    if (!Number.isSafeInteger(opening)) throw new Error('Enter a valid opening balance.');
    const type = data.get('type');
    const account = {id:existing?.id || uid(),name:named(data.get('name')),type,opening:['card','loan'].includes(type) ? -opening : opening};
    await update(next => put(next.accounts,account),'Account saved.');
    dialog.close();
  },{actions:editTools(existing,'account')});
  dialog.dataset.recordId = id || '';
}
function editBill(id, partial = {}) {
  const existing = ledger.bills.find(b => b.id === id);
  const details = { ...existing, ...partial };
  const kind = details.kind || 'bill';
  const title = existing ? 'Edit schedule' : 'Add schedule';
  showDialog(title,`
    ${label('Name',textInput('name',details.name || '','required maxlength="100"'))}
    <div class="form-grid">${label('Type',select('kind',[['bill','Bill'],['subscription','Subscription'],['paycheck','Paycheck']],kind))}${label('Repeats',select('interval',Object.entries(intervals),details.interval || 'monthly'))}</div>
    <div class="form-grid">${label('Expected amount',amountInput('amount',details.amount))}${label('First due date',dateInput('start',details.start || today()))}</div>
    <div class="form-grid">${label('Account',select('account',accountOptions(),details.account,'required'))}${label('Category',categoryPicker('category',details.category,{first:kind === 'paycheck' ? 'income' : 'expense',attrs:'aria-label="Category" required'}))}</div>`,async data => {
    const bill = {id:existing?.id || uid(),name:named(data.get('name')),kind:data.get('kind'),interval:data.get('interval'),amount:positiveAmount(data.get('amount')),start:data.get('start'),account:data.get('account'),category:data.get('category')};
    await update(next => put(next.bills,bill),'Schedule saved.');
    dialog.close();
  },{actions:editTools(existing,'bill')});
  dialog.dataset.recordId = id || '';
}
function editBudget(id) {
  const existing = ledger.budgets.find(b => b.id === id);
  const used = ledger.budgets.filter(b => b.id !== id).map(b => b.category);
  showDialog(existing ? 'Edit budget' : 'Add budget',`${label('Budget for',categoryPicker('category',existing?.category,{overall:!used.includes(''),used,attrs:'aria-label="Budget for"'}))}${label('Limit per period',amountInput('amount',existing?.amount))}`,async data => {
    const category = data.get('category');
    if (category === null) throw new Error('Every available category already has a budget.');
    const budget = {id:existing?.id || uid(),category,amount:positiveAmount(data.get('amount'))};
    await update(next => put(next.budgets,budget),'Budget saved.');
    dialog.close();
  },{actions:editTools(existing,'budget')});
  dialog.dataset.recordId = id || '';
}
function editGoal(id) {
  const existing = ledger.goals.find(goal => goal.id === id);
  showDialog(existing ? 'Edit savings goal' : 'Add savings goal',`
    ${label('Name',textInput('name',existing?.name || '','required maxlength="100"'))}
    ${label('Target amount',amountInput('target',existing?.target))}
    ${label('Target date (optional)',dateInput('date',existing?.date || '',false))}`,async data => {
    const goal = {id:existing?.id || uid(),name:named(data.get('name')),target:positiveAmount(data.get('target')),date:data.get('date'),contributions:existing?.contributions || []};
    await update(next => put(next.goals,goal),'Savings goal saved.');
    dialog.close();
  },{actions:editTools(existing,'goal')});
  dialog.dataset.recordId = id || '';
}
function goalHistory(id) {
  const goal = ledger.goals.find(item => item.id === id);
  if (!goal) return;
  const rows = [...goal.contributions].sort((a,b) => b.date.localeCompare(a.date)).map(c => `<button type="button" class="item-row" data-action="edit-contribution" ${attrId(id)} data-other="${e(c.id)}">${rowIcon(c.amount > 0 ? 'plus' : 'down')}<span><strong>${c.amount > 0 ? 'Contribution' : 'Withdrawal'}</strong><small>${e(dateText(c.date))}</small></span>${amt(c.amount)}</button>`).join('');
  showDialog(goal.name,`<div>${rows || empty('No contributions yet.')}</div>`,null,{actions:idButton('Add contribution','edit-contribution',id,'primary','plus')});
}
function editContribution(id, other) {
  const goal = ledger.goals.find(g => g.id === id);
  if (!goal) return;
  const existing = goal.contributions.find(c => c.id === other);
  showDialog(existing ? 'Edit contribution' : 'Add contribution',`
    ${label('Type',select('direction',[['in','Set aside'],['out','Withdraw']],existing?.amount < 0 ? 'out' : 'in'))}
    ${label('Amount',amountInput('amount',existing ? Math.abs(existing.amount) : undefined))}
    ${label('Date',dateInput('date',existing?.date || today()))}
    <p class="small muted">Goal contributions track earmarked money. Record an account transfer separately if you moved it.</p>`,async data => {
    const amount = positiveAmount(data.get('amount')) * (data.get('direction') === 'out' ? -1 : 1);
    const nextContributions = goal.contributions.filter(c => c.id !== existing?.id);
    if (nextContributions.reduce((sum,c) => sum + c.amount,amount) < 0) throw new Error('The withdrawal would leave this goal below zero.');
    await update(next => {
      const edited = next.goals.find(g => g.id === id);
      put(edited.contributions,{id:existing?.id || uid(),amount,date:data.get('date')});
    },'Contribution saved.');
    dialog.close();
  },{actions:existing ? button('Delete','delete-contribution','ghost danger','',`${attrId(id)} data-other="${e(existing.id)}"`) : ''});
}
function editProject(id) {
  const existing = ledger.projects.find(item => item.id === id);
  showDialog(existing ? 'Edit trip or project' : 'Add trip or project',`
    ${label('Name',textInput('name',existing?.name || '','required maxlength="100"'))}
    ${label('Budget (optional)',amountInput('budget',existing?.budget || undefined,false))}
    ${label('Note',textArea('note',existing?.note || ''))}`,async data => {
    const project = {id:existing?.id || uid(),name:named(data.get('name')),budget:data.get('budget').trim() ? positiveAmount(data.get('budget')) : 0,note:data.get('note').trim()};
    await update(next => put(next.projects,project),'Project saved.');
    dialog.close();
  },{actions:editTools(existing,'project')});
  dialog.dataset.recordId = id || '';
}
function editCategory(id) {
  const existing = cat(id);
  const index = ledger.categories.findIndex(c => c.id === id);
  const controls = existing ? `<div class="inline-actions">${button('Move up','move-category','secondary','',`data-step="-1" ${index === 0 ? 'disabled' : ''}`)}${button('Move down','move-category','secondary','',`data-step="1" ${index === ledger.categories.length - 1 ? 'disabled' : ''}`)}</div>` : '';
  const content = `${label('Name',textInput('name',existing?.name || '','required maxlength="100"'))}
    ${existing ? `<p class="small muted">${existing.type === 'income' ? 'Income category' : 'Expense category'}</p>` : label('Type',select('type',[['expense','Expense'],['income','Income']],'expense'))}
    ${label('Chart color',select('color',['Pine','Apricot','Slate blue','Orchid','Olive','Clay','Lavender','Lake'].map((name,i) => [String(i),name]),String(existing?.color ?? ledger.categories.length % palette.length)))}
    <label class="check"><input type="checkbox" name="archived" ${existing?.archived ? 'checked' : ''}> Archive this category</label>${controls}`;
  showDialog(existing ? 'Edit category' : 'Add category',content,async data => {
    const category = {id:existing?.id || uid(),name:named(data.get('name')),type:existing?.type || data.get('type'),icon:existing?.icon || 'grid',color:Number(data.get('color')),archived:Boolean(data.get('archived'))};
    await update(next => put(next.categories,category),'Category saved.');
    dialog.close();
  });
  dialog.dataset.recordId = id || '';
}

function download(filename, mime, value) {
  const url = URL.createObjectURL(new Blob([value],{type:mime}));
  const link = document.createElement('a');
  link.href = url;
  link.download = filename;
  document.body.append(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(url),1000);
}
const csvText = value => {
  let text = String(value ?? '');
  // Keep names and notes inert when the export is opened in a spreadsheet.
  if (typeof value === 'string' && /^[\s\uFEFF]*[=+@-]/.test(text)) text = "'" + text;
  return '"' + text.replaceAll('"','""') + '"';
};
function exportCsv() {
  const rows = [['Date','Type','Description','Amount','Currency','Ledger amount','Ledger currency','Exchange rate','Account','To account','Category','Category split','Project','Note','Entry ID','Original expense ID','Scheduled date']];
  for (const entry of (engine && view === 'activity' ? filteredActivity() : sortEntries(ledger.transactions))) {
    rows.push([entry.date,entry.type,entry.name,formAmount(enteredAmount(entry)),entry.foreign?.currency ?? ledger.settings.currency,formAmount(entry.amount),ledger.settings.currency,entry.foreign?.rate,acc(entry.account)?.name,
      acc(entry.to)?.name,entryCategory(entry),entry.parts?.map(p => `${cat(p.category)?.name}: ${formAmount(p.amount)}`).join(' | '),
      ledger.projects.find(p => p.id === getProject(entry))?.name,entry.note,entry.id,entry.original,entry.due]);
  }
  download(`mizan-transactions-${today()}.csv`,'text/csv;charset=utf-8',rows.map(row => row.map(csvText).join(',')).join('\r\n') + '\r\n');
}
function downloadBackup() {
  const plain = button('Download unencrypted','backup-plain','secondary');
  if (!globalThis.crypto?.subtle) {
    showDialog('Download backup','<p>Open Mizan in a secure browser context to encrypt a backup.</p>',null,{actions:plain});
    return;
  }
  showDialog('Download backup',`<p>Protect the backup with a password. Keep it somewhere safe so you can restore the file later.</p>
    ${label('Backup password',textInput('password','','type="password" autocomplete="new-password" minlength="12" maxlength="256" required'))}
    ${label('Repeat password',textInput('confirm','','type="password" autocomplete="new-password" minlength="12" maxlength="256" required'))}`,async data => {
    const password = data.get('password');
    if (password !== data.get('confirm')) throw new Error('The passwords must match.');
    const form = dialog.querySelector('form');
    const encrypted = await encryptBackup(ledger,password);
    if (!dialog.open || !form.isConnected) return;
    download(`mizan-encrypted-backup-${today()}.json`,'application/json',encrypted);
    dialog.close();
  },{actions:plain,submit:'Download encrypted'});
}

function previewRestore(parsed, expected) {
  if (engine) parsed = calc({op:'validate'},parsed);
  else if (!validLedger(parsed)) throw new Error('This file is not a valid Mizan backup.');
  const counts = `${parsed.transactions.length} ${parsed.transactions.length === 1 ? 'entry' : 'entries'} across ${parsed.accounts.length} ${parsed.accounts.length === 1 ? 'account' : 'accounts'}`;
  confirmAction('Replace personal ledger?',`This backup contains ${counts}. Restore it on this device?`,async () => {
    await save(upgradeLedger(parsed),'Backup restored.',true,expected);
    period = cycleKey(today(),ledger.settings.startDay);
    filters = defaultFilters();
    dialog.close();
    go('home');
  },'Restore backup');
}

function restore() {
  const expected = storedSnapshot;
  showDialog('Restore backup',`<p>Choose a Mizan backup. Restoring replaces the personal ledger and settings on this device.</p>
    ${label('Backup file',textInput('backup','','type="file" accept=".json,application/json" required'))}`,async data => {
    const form = dialog.querySelector('form');
    const parsed = await readBackup(data.get('backup'));
    if (!dialog.open || !form.isConnected) return;
    if (!isEncryptedBackup(parsed)) { previewRestore(parsed,expected); return; }
    if (!globalThis.crypto?.subtle) throw new Error('Open Mizan in a secure browser context to unlock this backup.');
    showDialog('Unlock backup',label('Backup password',textInput('password','','type="password" autocomplete="current-password" maxlength="256" required')),async credentials => {
      const unlockForm = dialog.querySelector('form');
      const ledgerBackup = await decryptBackup(parsed,credentials.get('password'));
      if (dialog.open && unlockForm.isConnected) previewRestore(ledgerBackup,expected);
    },{submit:'Unlock backup'});
  },{submit:'Review backup'});
}
function deleteRecord(kind) {
  const fields = {account:'accounts',bill:'bills',budget:'budgets',goal:'goals',project:'projects'};
  const id = dialog.dataset.recordId;
  const record = ledger[fields[kind]]?.find(item => item.id === id);
  if (!record) return;
  const accountUsed = kind === 'account' && [ledger.transactions,ledger.bills,ledger.favorites].some(list => list.some(entry => entry.account === id || entry.to === id));
  if (accountUsed || (kind === 'account' && ledger.accounts.length < 2)) {
    formError(accountUsed ? 'This account is still used by transactions, schedules, or favorites.' : 'Keep at least one account in your ledger.');
    return;
  }
  const message = {
    account:'Remove this account from your ledger?', bill:'Remove this schedule? Previously confirmed entries stay in Activity.',
    budget:'Remove this spending limit?', goal:'Remove this goal and its contribution history?',
    project:'Remove this project? Its entries stay in Activity with the project tag cleared.',
  }[kind];
  confirmAction(`Delete ${kind === 'bill' ? 'schedule' : kind}?`,message,async () => {
    await update(next => {
      drop(next[fields[kind]],id);
      if (kind === 'project') for (const item of [...next.transactions,...next.favorites]) if (item.project === id) item.project = '';
    },'Removed.');
    dialog.close();
  });
}
function postBill(id, due) {
  const bill = ledger.bills.find(item => item.id === id);
  if (!bill || !billOccurrences(ledger,due).some(item => item.bill.id === id && item.due === due && !item.entry)) {
    notify('This occurrence is already recorded or no longer scheduled.');
    return;
  }
  showEntry({source:bill,due,draft:{...bill,type:bill.kind === 'paycheck' ? 'income' : 'expense',date:today()}});
}
function drill(kind,id) {
  selectedEntryIds = undefined;
  reportDetail = undefined;
  filters = defaultFilters();
  if (['spending','income','cashflow'].includes(kind)) { filters.range = 'period'; filters.type = kind; }
  if ((kind === 'spending' || kind === 'income') && id) filters.category = id;
  if (kind === 'account' || kind === 'project') filters[kind] = id;
  go('activity');
}
const linkPrefix = 'mizan-local-link-v1-';
async function copyLocalLink(target) {
  const token=crypto.randomUUID();
  localStorage.setItem(linkPrefix+token,JSON.stringify({...target,mode}));
  const url=new URL(location.href);
  url.hash='link/'+token;
  try {
    await navigator.clipboard.writeText(url.href);
    notify('Local link copied.');
  } catch {
    if (dialog.open) {
      const input=document.createElement('input');
      input.value=url.href;
      input.readOnly=true;
      input.setAttribute('aria-label','Local link');
      dialog.querySelector('.modal-foot').prepend(input);
      input.select();
    } else {
      showDialog('Local report link',label('Copy this link',textInput('link',url.href,'readonly')));
      dialog.querySelector('input')?.select();
    }
  }
}
function restoreRoute() {
  if (appLocked) { render(); return; }
  const route=location.hash.slice(1);
  if (dialog.open) dialog.close();
  try {
    if (route.startsWith('link/')) {
      const token=route.slice(5);
      const target=/^[a-f0-9-]{36}$/i.test(token) && JSON.parse(localStorage.getItem(linkPrefix+token));
      if (!target || target.mode!==mode) throw new Error('This link is unavailable in the current local ledger.');
      if (target.kind==='report' && engine) {
        financeWorkspace.setView(target.view);
        go('reports',route,null,true);
      } else if (target.kind==='entry') {
        const entry=txn(target.id);
        if (!entry) throw new Error('This entry is missing from your local ledger.');
        go('activity',route,null,true);
        showEntry({existing:entry});
      } else {
        throw new Error('This link is unavailable.');
      }
    } else if (route==='report-entries' && history.state?.detail) {
      reportDetail=history.state.detail;
      selectedEntryIds=new Set(reportDetail.ids);
      filters=defaultFilters();
      go('activity',route,null,true);
    } else {
      reportDetail=undefined;
      selectedEntryIds=undefined;
      go(views.includes(route) ? route : 'home',route,null,true);
    }
  } catch(error) {
    render();
    notify(error.message);
  }
}
let reportDrawer;
function openReportDrawer(detail,report) {
  reportDrawer={...detail,report};
  const ids=new Set(detail.ids);
  const rows=sortEntries(ledger.transactions.filter(entry=>ids.has(entry.id)));
  const total=detail.percentage && !ledger.settings.hide ? (detail.amount/100).toFixed(2)+'%' : money(detail.amount);
  showDialog(detail.title,`<div class="page-stack"><strong class="report-metric">${e(total)}</strong>
    <p class="small muted">${rows.length} matching entries</p>${rows.map(activityRow).join('')}</div>`,
    null,{drawer:true,actions:button('Open in Activity','open-report-activity','primary','activity')});
}
const financeWorkspace = workspace({
  e,button,panel,heading,label,select,textInput,dateInput,textArea,showDialog,empty,icon,copyLink:copyLocalLink,
  get:()=>ledger,calc,update,render,download,money,notify,put,drop,dialog,workbook,
  drill:openReportDrawer,
  snapshot:()=>storedSnapshot,replace:(next,message,expected)=>save(next,message,true,expected),
  personal:()=>mode === 'personal',
});
function appLockSettings() {
  const controls=lockRecord
    ? button('Lock now','lock-now','primary','lock')+button('Change password','lock-change','secondary')+button('Turn off','lock-disable','secondary')
    : button('Set password','lock-enable','primary','lock');
  return `<div class="page-stack"><p>${lockRecord?'On · Mizan asks for a password at startup.':'Off · Require a password when Mizan opens.'}</p>
    <div class="inline-actions">${controls}</div><p class="small muted">App lock covers the app window. Browser storage controls access to the ledger.</p></div>`;
}
function configureLock(mode) {
  const passwordField=(name,title,autocomplete)=>label(title,textInput(name,'',`type="password" autocomplete="${autocomplete}" maxlength="512" required`));
  const disable=mode==='disable';
  const fields=(mode==='enable'?'':passwordField('current','Current password','current-password'))
    +(disable?'':passwordField('password','Password','new-password')+passwordField('confirmation','Confirm password','new-password')+'<p class="small muted">Use 8 to 256 characters.</p>');
  showDialog(disable?'Turn off App lock':mode==='enable'?'Set a password':'Change password',fields,async data=>{
    const original=localStorage.getItem(lockKey);
    if (original!==lockRecord) throw new Error('App lock changed. Reload Mizan and try again.');
    if (original && !await verifyLock(original,data.get('current'))) throw new Error('Incorrect current password.');
    if (disable) {
      localStorage.removeItem(lockKey);
      lockRecord=null;
    } else {
      const password=data.get('password');
      if (password!==data.get('confirmation')) throw new Error('The passwords don’t match.');
      const next=await createLock(password);
      if (localStorage.getItem(lockKey)!==original) throw new Error('App lock changed. Reload Mizan and try again.');
      localStorage.setItem(lockKey,next);
      lockRecord=next;
    }
    dialog.close();
    render();
    notify(disable?'App lock is off.':'App lock is on.');
  },{submit:disable?'Turn off lock':'Save password'});
}
function lockNow() {
  lockRecord=localStorage.getItem(lockKey);
  if (!lockRecord) {render();return;}
  if (dialog.open) { dialog.close(); dialog.innerHTML=''; }
  toast.textContent='';
  appLocked=true;
  lockError='';
  undoEntry=undefined;
  render();
}
function findEntries(query) {
  const needle=query.trim().toLowerCase();
  const entries=sortEntries(ledger.transactions.filter(entry=>[entry.name, entryCategory(entry), acc(entry.account)?.name].join(' ').toLowerCase().includes(needle)));
  return entries.length ? entries.slice(0,35).map(activityRow).join('') : empty('No entries match this search.');
}
function globalFind() {
  showDialog('Find an entry',label('Search name, category, or account',textInput('globalQuery','','type="search"'))
    +`<div id="global-find-results" class="page-stack">${findEntries('')}</div>`,null);
}
const actions = {
  'lock-enable':()=>configureLock('enable'),
  'lock-change':()=>configureLock('change'),
  'lock-disable':()=>configureLock('disable'),
  'lock-now':lockNow,
  'global-find':globalFind,
  'open-report-activity':()=>{
    if (!reportDrawer) return;
    reportDetail=reportDrawer;
    selectedEntryIds=new Set(reportDrawer.ids);
    filters=defaultFilters();
    dialog.close();
    go('activity','report-entries',{detail:reportDetail});
  },
  'undo-entry':async ()=>{
    const saved=undoEntry;
    if (!saved || ledger!==saved.current) throw new Error('This change can no longer be undone.');
    await save(saved.previous,'Change undone.');
    highlightedEntry=saved.id;
    render();
  },
  ...financeWorkspace.commands,
  'check-update': () => { void checkForUpdate(true); },
  'reload-update': reloadWhenReady,
  go: target => go(target.dataset.view),
  period: target => { period = moveMonth(period,Number(target.dataset.step)); render(); },
  'set-period': target => { period = target.dataset.date; render(); },
  'new-entry': () => showEntry(),
  'entry-category-back': () => drawEntry(),
  'entry-category': () => {
    entryContext.draft = captureDraft();
    const type = entryContext.draft.type || entryContext.existing?.type || 'expense';
    showDialog('New category',label('Category name',textInput('name','','required maxlength="100"')),async data=>{
      const category={id:uid(),name:named(data.get('name')),type,icon:'grid',color:ledger.categories.length%palette.length,archived:false};
      await update(next=>next.categories.push(category),'Category added.');
      entryContext.draft.category=category.id;
      drawEntry();
    },{actions:button('Back to entry','entry-category-back','ghost')});
  },
  'edit-entry': target => showEntry({existing:txn(target.dataset.id)}),
  'copy-entry-link': target => copyLocalLink({kind:'entry',id:target.dataset.id}),
  'back-to-report': () => {
    if (location.hash==='#report-entries' && history.state?.detail) history.back();
    else if (reportDetail) {financeWorkspace.setView(reportDetail.report);go('reports');}
  },
  'open-plan': target => { plan = target.dataset.plan; go('plan'); document.querySelector(`#tab-${plan}`)?.focus({preventScroll:true}); },
  'toggle-hide': () => update(next => { next.settings.hide = !next.settings.hide; }),
  personal: () => changeMode('personal'),
  demo: () => changeMode('demo'),
  close: () => dialog.close(),
  drill: target => drill(target.dataset.kind,target.dataset.id),
  'clear-filters': () => { selectedEntryIds=reportDetail ? new Set(reportDetail.ids) : undefined; filters = defaultFilters(); render(); },
  'edit-account': target => editAccount(target.dataset.id),
  'edit-bill': target => editBill(target.dataset.id),
  'edit-budget': target => editBudget(target.dataset.id),
  'edit-goal': target => editGoal(target.dataset.id),
  'edit-project': target => editProject(target.dataset.id),
  'edit-category': target => editCategory(target.dataset.id),
  'edit-contribution': target => editContribution(target.dataset.id,target.dataset.other),
  'goal-history': target => goalHistory(target.dataset.id),
  'confirm-bill': target => postBill(target.dataset.id,target.dataset.date),
  'project-entry': target => showEntry({draft:{project:target.dataset.id}}),
  'account-transfer': target => {
    const account = acc(target.dataset.id);
    if (!account) return;
    const others = ledger.accounts.filter(a => a.id !== account.id);
    const source = others.find(a => a.type !== 'card') || others[0];
    showEntry({draft:account.type === 'card' ? {type:'transfer',account:source?.id,to:account.id} : {type:'transfer',account:account.id}});
  },
  'entry-type': target => {
    const kind = target.dataset.kind;
    const draft = captureDraft();
    if (kind !== entryContext.draft?.type && kind !== entryContext.existing?.type) {
      draft.category = undefined;
      draft.parts = undefined;
    }
    entryContext.draft = {...draft,type:kind};
    drawEntry(true);
    dialog.querySelector(`[data-kind="${kind}"]`)?.focus({preventScroll:true});
  },
  'quick-category': target => {
    const picker = dialog.querySelector('[name="category"]');
    if (picker) picker.value = target.dataset.id;
  },
  'toggle-split': () => {
    const draft = captureDraft();
    draft.parts = draft.parts ? undefined : [{category:draft.category},{}];
    entryContext.draft = draft;
    drawEntry(true);
    dialog.querySelector('[name="partCategory"],[name="category"]')?.focus({preventScroll:true});
  },
  'add-split-row': () => {
    dialog.querySelector('#split-rows').insertAdjacentHTML('beforeend',splitRow());
    dialog.querySelector('#split-rows .split-part:last-child select')?.focus();
  },
  'remove-split-row': target => {
    const rows = dialog.querySelectorAll('.split-part');
    if (rows.length <= 2) {
      formError('A split needs two rows. Choose “Use one category” to remove the split.');
      return;
    }
    target.closest('.split-part').remove();
    dialog.querySelector('[data-action="add-split-row"]')?.focus();
  },
  'refund-entry': () => {
    const original = entryContext.existing;
    const refunded = linkedRefunds(original).reduce((sum,t) => sum + t.amount,0);
    if (refunded >= original.amount) { formError('This entry has already been refunded in full.'); return; }
    showEntry({original,draft:{account:original.account,date:original.date > today() ? original.date : today()}});
  },
  'duplicate-entry': () => {
    const original = entryContext.existing;
    const { id, billId, due, created, ...draft } = original;
    showEntry({draft:{...draft,date:today()},isDuplicate:true});
  },
  'save-existing-favorite': async () => {
    await update(next => next.favorites.push(makeFavorite(entryContext.existing)),'Favorite saved.');
    dialog.close();
  },
  'favorite-entry': target => {
    const favorite = ledger.favorites.find(item => item.id === target.dataset.id);
    if (favorite) showEntry({draft:{...favorite,date:today()}});
  },
  'entry-settings': () => { dialog.close(); go('settings'); },
  'remove-favorite': target => update(next => drop(next.favorites,target.dataset.id),'Favorite removed.'),
  'delete-entry': () => {
    const entry = entryContext.existing;
    if (engine) calc({op:'check-edit',id:entry.id});
    const refunds = linkedRefunds(entry);
    const message = refunds.length ? `This also removes ${refunds.length} linked ${refunds.length === 1 ? 'refund' : 'refunds'}.` : entry.billId ? 'This entry will be removed from the ledger. Its occurrence can be confirmed again if still scheduled.' : 'Remove this entry from your ledger?';
    confirmAction('Delete entry?',message,async () => {
      await update(next => {
        drop(next.transactions,entry.id);
        for (const item of refunds) drop(next.transactions,item.id);
      },'Entry deleted.',entry.id);
      dialog.close();
    });
  },
  'delete-record': target => deleteRecord(target.dataset.id),
  'delete-contribution': target => {
    const {id,other} = target.dataset;
    confirmAction('Delete contribution?','Remove this contribution from the goal history?',async () => {
      await update(next => {
        const goal = next.goals.find(g => g.id === id);
        drop(goal.contributions,other);
        if (goal.contributions.reduce((sum,c) => sum + c.amount,0) < 0) throw new Error('Remove or adjust the linked goal withdrawals first.');
      },'Contribution removed.');
      dialog.close();
    });
  },
  'move-category': async target => {
    const id = dialog.dataset.recordId;
    const offset = Number(target.dataset.step);
    await update(next => {
      const index = next.categories.findIndex(c => c.id === id);
      const to = index + offset;
      if (to >= 0 && to < next.categories.length) {
        const [moved] = next.categories.splice(index,1);
        next.categories.splice(to,0,moved);
      }
    },'Categories reordered.');
    editCategory(id);
  },
  'save-note': async () => {
    const data = new FormData(document.querySelector('#review-form'));
    await update(next => { next.notes[period] = data.get('note').trim(); },'Review note saved.');
  },
  backup: downloadBackup,
  'backup-plain': () => {
    download(`mizan-backup-${today()}.json`,'application/json',JSON.stringify(ledger,null,2));
    dialog.close();
  },
  restore,
  csv: exportCsv,
};

document.addEventListener('click', async event => {
  if (appLocked) return;
  const target = event.target.closest('[data-action]');
  const handler = actions[target?.dataset.action];
  if (typeof handler !== 'function') return;
  try { await handler(target); }
  catch (error) { if (dialog.open) formError(error.message); else notify(error.message); }
});
document.addEventListener('submit', async event => {
  if (event.target.id === 'unlock-app') {
    event.preventDefault();
    if (!appLocked) return;
    const password=new FormData(event.target).get('password');
    if (event.submitter) event.submitter.disabled=true;
    const current=localStorage.getItem(lockKey);
    try {
      if (!await verifyLock(current,password) || current!==localStorage.getItem(lockKey)) {
        lockError='Incorrect password. Try again.';
      } else {
        appLocked=false;
        lockRecord=current;
        lockError='';
        restoreRoute();
        return;
      }
    } catch { lockError='Could not verify the password in this browser.'; }
    render();
    return;
  }
  if (appLocked) return;
  if (!['dialog-form','filters','preferences','review-form','v1-filter'].includes(event.target.id)) return;
  event.preventDefault();
  if (event.target.id === 'v1-filter') { financeWorkspace.filter(new FormData(event.target)); return; }
  if (event.target.id === 'filters') return;
  if (event.target.id === 'review-form') return;
  try {
    const data = new FormData(event.target);
    if (event.target.id === 'dialog-form') {
      const submit = modalSubmit;
      if (!submit) return;
      const submitter = event.submitter;
      if (submitter) submitter.disabled = true;
      try { await submit(data); }
      finally { if (submitter?.isConnected) submitter.disabled = false; }
      return;
    }
    const startDay = Number(data.get('startDay'));
    const previousDay = ledger.settings.startDay;
    await update(next => {
      next.settings = {currency:hasLedgerAmounts(next) ? next.settings.currency : data.get('currency'),dateStyle:data.get('dateStyle'),theme:data.get('theme'),startDay,hide:Boolean(data.get('hide'))};
    },'Preferences saved.');
    if (startDay !== previousDay) period = cycleKey(today(),startDay);
  } catch (error) {
    if (dialog.open) formError(error.message);
    else notify(error.message);
  }
});
function markUnfinishedEdit(event) {
  const form = event.target.form;
  if (form?.id === 'preferences' || form?.id === 'review-form') form.dataset.updateDirty = '';
}

document.addEventListener('input', event => {
  if (appLocked) return;
  if (event.target.name==='globalQuery') {
    const results=document.querySelector('#global-find-results');
    if (results) results.innerHTML=findEntries(event.target.value);
    return;
  }
  markUnfinishedEdit(event);
  const input=event.target;
  if (engine && input.form?.id === 'dialog-form') {
    if (input.name==='categorySearch') {
      const picker = dialog.querySelector('[name="category"]');
      const type = entryContext.draft?.type || entryContext.existing?.type || 'expense';
      const sample = document.createElement('template');
      sample.innerHTML=categoryPicker('category',picker.value,{first:type,search:input.value});
      picker.innerHTML=sample.content.firstElementChild.innerHTML;
    }
    if (input.name==='amount' || input.name==='exchangeRate') {
      const caption=dialog.querySelector('#entry-conversion');
      if (caption) {
        const total=minor(input.form.elements.amount.value);
        const rate=exchangeRate(input.form.elements.exchangeRate.value);
        caption.textContent=total>0 && Number.isFinite(rate) ? 'Ledger amount '+money(convertAmount(total,rate)) : '';
      }
    }
  }
  if (input.form?.id !== 'filters') return;
  filters[event.target.name] = event.target.value;
  document.querySelector('#activity-results').innerHTML = activityResults();
});
document.addEventListener('change', event => {
  markUnfinishedEdit(event);
  const target = event.target;
  if (target.id === 'activity-sort') {
    activityOrder=target.value;
    document.querySelector('#activity-results').innerHTML=activityResults();
  }
  if (target.dataset?.activityColumn) {
    if (target.checked) activityColumns.add(target.dataset.activityColumn);
    else activityColumns.delete(target.dataset.activityColumn);
    document.querySelector('#activity-results').innerHTML=activityResults();
  }
  if (engine && target.name === 'scenario') financeWorkspace.setScenario(target.value);
  if (target.id === 'activity-range') {
    filters.range = target.value;
    render();
    document.querySelector('#activity-range')?.focus();
  }
  if (target.form?.id !== 'dialog-form') return;
  if (target.name === 'entryCurrency') {
    entryContext.draft = {...captureDraft(),entryCurrency:target.value,rate:undefined};
    drawEntry(true);
    dialog.querySelector('[name="entryCurrency"]')?.focus({preventScroll:true});
  }
  if (target.name === 'account' && dialog.querySelector('[name="to"]')) {
    const picker = dialog.querySelector('[name="to"]');
    picker.innerHTML = accountOptions().filter(([id]) => id !== target.value).map(([key,name]) => option(key,name,picker.value)).join('');
  }
});
document.addEventListener('keydown', event => {
  if (appLocked) return;
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase()==='f') {
    event.preventDefault();
    if (dialog.open) return;
    if (view==='activity') document.querySelector('#filters [name="q"]')?.focus();
    else globalFind();
    return;
  }
  if ((event.ctrlKey || event.metaKey) && event.key==='Enter' && dialog.open) {
    event.preventDefault();
    dialog.querySelector('form')?.requestSubmit();
    return;
  }
  if (event.target.getAttribute('role') !== 'tab' || !['ArrowLeft','ArrowRight','Home','End'].includes(event.key)) return;
  event.preventDefault();
  const keys = Object.keys(planTabs);
  const index = keys.indexOf(plan);
  const next = event.key === 'Home' ? 0 : event.key === 'End' ? keys.length - 1 : (index + (event.key === 'ArrowLeft' ? -1 : 1) + keys.length) % keys.length;
  plan = keys[next];
  render();
  document.querySelector(`#tab-${plan}`)?.focus();
});
dialog.addEventListener('close', () => {
  if (dialog.open) return;
  modalSubmit = undefined;
  reportDrawer=undefined;
  dialog.innerHTML='';
  syncPersonalLedger();
  reloadWhenReady();
});
if (!appLocked && (location.hash.startsWith('#link/') || location.hash==='#report-entries')) restoreRoute();
else render();
window.addEventListener('storage',event=>{
  if (event.key!==lockKey) return;
  lockRecord=event.newValue;
  if (lockRecord) lockNow();
  else {
    appLocked=false;
    render();
  }
});
startUpdateChecks();
