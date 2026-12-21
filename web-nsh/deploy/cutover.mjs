import assert from 'node:assert/strict';
import {symlink, rename, mkdir} from 'node:fs/promises';
import {chromium} from 'playwright';

const [active, release] = process.argv.slice(2);
assert(active && release, 'pass the local active symlink and staged release paths');
const origin = process.env.VIE_POS_ORIGIN ?? 'http://127.0.0.1:9181';
assert.equal(new URL(origin).hostname, '127.0.0.1', 'cutover rehearsal is local only');
const dir = process.env.VIE_POS_RECORD_DIR ?? './proof';
await mkdir(dir, {recursive:true});
const browser = await chromium.launch({executablePath:process.env.CHROMIUM_EXECUTABLE});
const context = await browser.newContext({locale:'vi-VN',viewport:{width:1440,height:900},recordVideo:{dir}});
const page = await context.newPage();
const errors = [];
page.on('pageerror', error => errors.push(String(error)));
const legacy = page.locator('pos-app');
const click = async name => page.getByRole('button', {name,exact:true}).click();
const show = async text => page.getByText(text,{exact:false}).first().waitFor({timeout:30000});
const readOld = () => page.evaluate(() => new Promise((resolve,reject) => {
  const request = indexedDB.open('vie-pos-may-coffee-web',1);
  request.onerror = () => reject(request.error);
  request.onsuccess = () => {
    const db = request.result;
    const get = db.transaction('workspaces').objectStore('workspaces').get('demo');
    get.onerror = () => reject(get.error);
    get.onsuccess = () => {db.close();resolve(get.result);};
  };
}));
try {
  await page.goto(origin+'/pos');
  await legacy.locator('button.product').first().waitFor({timeout:30000});
  await page.waitForFunction(()=>!!navigator.serviceWorker.controller);
  await legacy.locator('button.product').first().click();
  await click('Thêm món');
  await click('Thanh toán thử');
  await click('Xác nhận thanh toán thử');
  await page.getByRole('heading',{name:'Đã thanh toán',exact:true}).waitFor();
  const before = await readOld();
  assert.equal(before.orders.length,1);
  console.log('PASS paid order exists in legacy browser store');
  await page.waitForTimeout(850);

  await symlink(release, active+'.next', 'dir');
  await rename(active+'.next',active);
  await page.evaluate(()=>{window.__previousPosWorker=navigator.serviceWorker.controller;});
  // Script URL and scope are identical to the installed legacy registration.
  await page.evaluate(async () => {const reg=await navigator.serviceWorker.ready;await reg.update();});
  await page.waitForFunction(async ()=> (await caches.keys()).some(key=>key.startsWith('vie-pos-nsh-release-'))
   && (await (await caches.match(location.origin+'/pos/'))?.text())?.includes('pos-release-nav'));
  await page.waitForFunction(async ()=> {
    const reg=await navigator.serviceWorker.getRegistration('/pos');
    return !!reg?.active && !reg.installing && !reg.waiting;
  });
  await page.waitForFunction(()=>navigator.serviceWorker.controller && navigator.serviceWorker.controller!==window.__previousPosWorker);
  await page.goto(origin+'/pos/');
  await show('Lưu trên trình duyệt này');
  console.log('PASS returning browser switches from legacy worker to the Rust/NSH register');
  await page.waitForTimeout(850);

  await page.getByRole('link',{name:'Mở bản cũ và đơn thử cũ'}).click();
  await legacy.locator('button').first().waitFor();
  assert.deepEqual(await readOld(),before);
  await click('Đã thanh toán');
  await page.getByRole('heading',{name:'Đã thanh toán',exact:true}).waitFor();
  await show('29.000');
  console.log('PASS legacy checkout data remains identical and is still accessible');
  await page.waitForTimeout(850);

  await page.goto(origin);
  assert.match(await page.locator('body').innerText(), /homepage fixture \(unchanged\)/);
  assert.equal(await page.evaluate(()=>!!navigator.serviceWorker.controller),false);
  assert.deepEqual(errors,[]);
  console.log('PASS homepage remains out of POS scope');
} finally {
  await context.close();
  if(page.video())console.log('Recording:',await page.video().path());
  await browser.close();
}
