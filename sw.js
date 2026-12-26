const PREFIX = 'poker-kloo-mario-assets-';
const CACHE = PREFIX + 'v2';
const ASSETS = [
  './SuperMario/index.html',
  './SuperMario/supermario.nes',
  './SuperMario/data/loader.js',
  './SuperMario/data/emulator.min.js',
  './SuperMario/data/emulator.min.css',
  './SuperMario/data/extract7z.js',
  './SuperMario/data/compression/extract7z.js',
  './SuperMario/data/cores/fceumm-wasm.data'
];
self.addEventListener('install', event => {
  self.skipWaiting();
  event.waitUntil(caches.open(CACHE).then(cache => Promise.allSettled(ASSETS.map(url =>
    fetch(url, {cache:'no-cache'}).then(response => { if (response && response.ok) return cache.put(url, response); }).catch(() => {})
  ))));
});
self.addEventListener('activate', event => {
  event.waitUntil(caches.keys().then(keys => Promise.all(keys.filter(key => key.startsWith(PREFIX) && key !== CACHE).map(key => caches.delete(key)))).then(() => self.clients.claim()));
});
// Only Mario requests are handled here; the existing Poker service workers keep their scope and behavior.
self.addEventListener('fetch', event => {
  const url = new URL(event.request.url);
  if (event.request.method !== 'GET' || url.origin !== self.location.origin || !url.pathname.includes('/SuperMario/')) return;
  event.respondWith(caches.match(event.request, {ignoreSearch:true}).then(cached => {
    if (cached) return cached;
    return fetch(event.request).then(response => {
      if (response && response.ok) { const copy = response.clone(); caches.open(CACHE).then(cache => cache.put(event.request, copy)).catch(() => {}); }
      return response;
    });
  }));
});
