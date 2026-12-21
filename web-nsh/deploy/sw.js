// Eager, verified updates: a failed asset download leaves the old worker active.
const RELEASE = /* release */ null;
const CACHE_PREFIX = 'vie-pos-nsh-release-';
const CACHE = CACHE_PREFIX + RELEASE.version;
const ASSETS = new Map(RELEASE.assets.map(([path]) => [path, new URL(path, self.location.origin).href]));
const MAIN = ['/pos', '/pos/'];

self.addEventListener('install', event => event.waitUntil((async () => {
  const cache = await caches.open(CACHE);
  await Promise.all(RELEASE.assets.map(async ([path, integrity]) => {
    const response = await fetch(ASSETS.get(path), {cache: 'reload', integrity, redirect: 'error'});
    if (!response.ok || response.type !== 'basic') throw new Error('Vie POS asset unavailable: ' + path);
    if (path.endsWith('.wasm') && !response.headers.get('content-type')?.startsWith('application/wasm')) {
      throw new Error('Wrong WASM MIME type: ' + path);
    }
    await cache.put(ASSETS.get(path), response);
  }));
  await self.skipWaiting();
})()));

self.addEventListener('activate', event => event.waitUntil(self.clients.claim()));

self.addEventListener('fetch', event => {
  const {request} = event;
  const url = new URL(request.url);
  if (request.method !== 'GET' || url.origin !== self.location.origin) return;
  // Retire the old demo. This does not delete anyone's browser data.
  if (request.mode === 'navigate' && ['/pos/legacy','/pos/legacy/'].includes(url.pathname)) {
    event.respondWith(Response.redirect(new URL('/pos/',self.location.origin),302));
    return;
  }
  const key = request.mode === 'navigate' && MAIN.includes(url.pathname) ? '/pos/' : url.pathname;
  if (!ASSETS.has(key) || (request.mode !== 'navigate' && url.search)) return;
  event.respondWith(caches.open(CACHE).then(cache => cache.match(ASSETS.get(key)))
    .then(saved => saved ?? fetch(request)));
});
