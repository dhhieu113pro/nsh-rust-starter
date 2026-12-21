import assert from 'node:assert/strict';
import {symlink,rename} from 'node:fs/promises';
import {chromium} from 'playwright';

const [active,release]=process.argv.slice(2);
const origin=process.env.VIE_POS_ORIGIN ?? 'http://127.0.0.1:9184';
assert.equal(new URL(origin).hostname,'127.0.0.1');
const browser=await chromium.launch({executablePath:process.env.CHROMIUM_EXECUTABLE});
try{
 const context=await browser.newContext({viewport:{width:1440,height:900},recordVideo:{dir:process.env.VIE_POS_RECORD_DIR ?? './proof'}});
 try{
 const page=await context.newPage();
 const key='vie-pos:nsh:sqlite:v1';
 await page.goto(origin+'/pos/');
 await page.getByText('Bản thử web',{exact:false}).first().waitFor();
 await page.waitForFunction(()=>!!navigator.serviceWorker.controller);
 await page.getByRole('button',{name:'Thêm Cà phê sữa đá',exact:true}).click();
 await page.getByRole('button',{name:'Xem đơn',exact:true}).click();
 await page.getByRole('button',{name:'Xác nhận đã nhận',exact:true}).click();
 await page.getByText('Đã lưu đơn #0010',{exact:false}).first().waitFor();
 const before=await page.evaluate(k=>localStorage.getItem(k),key);
 assert(before);
 console.log('PASS old NSH demo has a locally saved test receipt');
 await symlink(release,active+'.next','dir');
 await rename(active+'.next',active);
 await page.evaluate(async()=>{
   window.oldPosController=navigator.serviceWorker.controller;
   await (await navigator.serviceWorker.ready).update();
 });
 await page.waitForFunction(()=>navigator.serviceWorker.controller&&navigator.serviceWorker.controller!==window.oldPosController);
 await page.goto(origin+'/pos/');
 await page.getByText('Chào mừng đến với Vie POS',{exact:false}).first().waitFor();
 assert.equal(await page.getByText(/Bản thử web|Mở bản cũ|Sẵn sàng offline/).count(),0);
 assert.equal(await page.evaluate(k=>localStorage.getItem(k),key),before);
 assert.equal(await page.evaluate(()=>localStorage.getItem('vie-pos:nsh:owner:v1')),null);
 await page.goto(origin+'/pos/legacy/');
 await page.getByText('Chào mừng đến với Vie POS',{exact:false}).first().waitFor();
 assert.match(page.url(),/\/pos\/$/);
 console.log('PASS cached demo updates to the one NSH workspace; old SQLite snapshot stays untouched');
 }finally{await context.close();}
}finally{await browser.close();}
