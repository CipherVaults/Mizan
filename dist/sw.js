const version = 'mizan-shell-v12';
const shell = ['./', './index.html', './app.js', './app-lock.js', './app-lock.svg', './model.js', './backup.js', './workspace.js', './v1-storage.js', './engine/mizan_core.js', './engine/mizan_core_bg.wasm', './style.css', './manifest.webmanifest', './icon-192.png', './icon-512.png', './fonts/source-sans-3.woff2', './fonts/source-sans-3-latin-ext.woff2'];
self.addEventListener('install', event => {
  event.waitUntil(caches.open(version).then(cache => cache.addAll(shell.map(path => new Request(new URL(path,self.registration.scope),{cache:'reload'})))).then(() => self.skipWaiting()));
});
self.addEventListener('activate', event => {
  event.waitUntil(caches.keys().then(keys => Promise.all(keys.filter(key => key.startsWith('mizan-shell-') && key !== version).map(key => caches.delete(key)))).then(() => self.clients.claim()));
});
self.addEventListener('fetch', event => {
  const url = new URL(event.request.url);
  if (event.request.method !== 'GET' || url.origin !== location.origin || !url.href.startsWith(self.registration.scope)) return;
  if (event.request.mode === 'navigate') {
    event.respondWith(fetch(event.request,{cache:'no-cache'}).catch(async () => (await caches.open(version)).match('./index.html')));
    return;
  }
  event.respondWith(caches.open(version).then(async cache => (await cache.match(event.request)) || fetch(event.request)));
});
