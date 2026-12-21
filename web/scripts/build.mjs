import {build} from 'esbuild';
import {cp,mkdir,readFile,writeFile} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import {join} from 'node:path';
import {nativeTheme} from './theme.mjs';

const web=new URL('../',import.meta.url), repo=new URL('../',web);
const out=fileURLToPath(new URL('dist/',web));
const assets=join(out,'pos-demo-assets');
await mkdir(assets,{recursive:true});
await cp(new URL('static/',web),out,{recursive:true});
await cp(new URL('assets/icons/vie-pos-128.png',repo),join(assets,'icon.png'));
const {css,paths}=await nativeTheme(repo);
const style=join(assets,'style.css');
await writeFile(style,css+await readFile(style,'utf8'));
await build({absWorkingDir:fileURLToPath(web),entryPoints:['src/app.js'],outfile:join(assets,'app.js'),
 bundle:true,minify:true,target:'es2022',tsconfigRaw:{},define:{NATIVE_ICONS:JSON.stringify(paths)}});
// Derive a cache key from the exact asset bytes, so old visitors get this build.
import {createHash} from 'node:crypto';
const hash=createHash('sha256');
for(const path of ['pos.html','pos-sw.js','pos-demo-assets/app.js','pos-demo-assets/style.css','pos-demo-assets/icon.png','pos-demo-assets/manifest.webmanifest']) hash.update(await readFile(join(out,path)));
const sw=join(out,'pos-sw.js');
await writeFile(sw,(await readFile(sw,'utf8')).replace('BUILD_ID',hash.digest('hex').slice(0,16)));
