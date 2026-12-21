// Narrow allowlist: never intercept the rest of vieai.dev.
const CACHE = 'vieai-pos-try-BUILD_ID';
const prefix = '/pos-demo-assets/';
const files = ['app.js','style.css','manifest.webmanifest','icon.png'].map(file=>prefix+file);
self.addEventListener('install',event=>event.waitUntil((async()=>{
 const cache=await caches.open(CACHE);
 const response=await fetch('/pos',{cache:'reload'});
 if(!response.ok||!response.headers.get('content-type')?.startsWith('text/html')||!(await response.clone().text()).includes('<pos-app>'))throw Error('Vie POS unavailable');
 await cache.put('/pos',response);
 await cache.addAll(files);
 await self.skipWaiting();
})()));
self.addEventListener('activate',event=>event.waitUntil((async()=>{
 for(const key of await caches.keys())if(key.startsWith('vieai-pos-try-')&&key!==CACHE)await caches.delete(key);
 await self.clients.claim();
})()));
self.addEventListener('fetch',event=>{
 const u=new URL(event.request.url);
 if(event.request.method!=='GET'||u.origin!==self.location.origin)return;
 if(event.request.mode==='navigate'&&(u.pathname==='/pos'||u.pathname==='/pos/')){
  event.respondWith(caches.open(CACHE).then(cache=>cache.match('/pos')).then(saved=>saved??fetch(event.request)));
 }else if(files.includes(u.pathname)&&!u.search){
  event.respondWith(caches.open(CACHE).then(cache=>cache.match(event.request)).then(saved=>saved??fetch(event.request)));
 }
});
