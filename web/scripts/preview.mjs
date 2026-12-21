// Local preview matches Cloudflare's clean /pos pathname.
import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
const root=new URL('../dist/',import.meta.url);
const types={'.html':'text/html;charset=utf-8','.js':'text/javascript;charset=utf-8','.css':'text/css;charset=utf-8','.png':'image/png','.webmanifest':'application/manifest+json'};
const allow=new Set(['/pos','/pos/','/pos-sw.js','/pos-demo-assets/app.js','/pos-demo-assets/style.css','/pos-demo-assets/icon.png','/pos-demo-assets/manifest.webmanifest']);
const args=process.argv.slice(2);
const flag=(key,fallback)=>args.includes(key)?args[args.indexOf(key)+1]:fallback;
const port=Number(flag('--port',process.env.PORT??4173));
createServer(async(req,res)=>{
 const {pathname}=new URL(req.url,'http://localhost');
 if(pathname==='/'){res.writeHead(302,{Location:'/pos'}).end();return;}
 if(!allow.has(pathname)){res.writeHead(404).end('Not found');return;}
 const path=['/pos','/pos/'].includes(pathname)?'/pos.html':pathname;
 try{const data=await readFile(new URL('.'+path,root));res.writeHead(200,{'Content-Type':types[path.slice(path.lastIndexOf('.'))],'Cache-Control':'no-store'}).end(data);}
 catch{res.writeHead(503).end('Build web first');}
}).listen(port,flag('--host','127.0.0.1'),()=>console.log('Local Vie POS: http://127.0.0.1:'+port+'/pos'));
