import assert from 'node:assert/strict';
import {mkdir} from 'node:fs/promises';
import {chromium} from 'playwright';

const url=process.env.VIE_POS_URL ?? 'http://127.0.0.1:9181/pos/';
const viewport=process.env.VIE_POS_MOBILE==='1'?{width:390,height:844}:{width:1440,height:900};
const dir=process.env.VIE_POS_RECORD_DIR ?? './proof';
await mkdir(dir,{recursive:true});
const browser=await chromium.launch({executablePath:process.env.CHROMIUM_EXECUTABLE});
const context=await browser.newContext({viewport,locale:'vi-VN',recordVideo:{dir,size:viewport},acceptDownloads:true});
const page=await context.newPage();
const errors=[];
page.on('pageerror',error=>errors.push(String(error)));
page.on('dialog',dialog=>dialog.dismiss());
const show=(p,value)=>p.getByText(value,{exact:false}).first().waitFor({timeout:20000});
const press=(p,id)=>p.getByTestId(id).click();
const click=(p,name)=>p.getByRole('button',{name,exact:true}).first().click();
const pin=async(p,value)=>{for(const digit of value)await press(p,`pin-${digit}`);};
const mark=async(s)=>{console.log('PASS '+s);await page.waitForTimeout(600);};
const verifyReceipt=async(p)=>{
  await press(p,'manager-report');
  await show(p,'Tổng thu: 74.000 ₫');
  await press(p,'order-details-1');await press(p,'receipt-preview-1');
  await show(p,'PHIẾU ĐÃ THANH TOÁN');await show(p,'Quán Trà Mây');
  await press(p,'close-print-preview');
};
try {
 await page.addInitScript(()=>{
   if(!localStorage.getItem('vie-pos:nsh:sqlite:v1'))localStorage.setItem('vie-pos:nsh:sqlite:v1','existing-demo-key');
 });
 await page.goto(url);
 await show(page,'Chào mừng đến với Vie POS');
 assert.equal(await page.getByText(/Bản thử web|Mở bản cũ|Sẵn sàng offline/).count(),0);
 await page.getByTestId('shop-name').fill('Quán Trà Mây');
 await press(page,'welcome-next');await show(page,'Hãy chọn ngành hàng.');
 await press(page,'industry-0');await press(page,'welcome-next');
 await press(page,'start-empty');
 await press(page,'include-samples');await press(page,'welcome-next');
 await pin(page,'193527');await press(page,'setup-submit');await show(page,'Nhập lại mã PIN');
 await pin(page,'193527');await press(page,'setup-submit');
 await show(page,'Thực thu hôm nay');
 await press(page,'manager-report');await show(page,'Tổng thu: 0 ₫');
 await show(page,'Chưa có hóa đơn.');await mark('owner onboarding with PIN and empty sales ledger');
 await press(page,'manager-home');await press(page,'manager-pos');
 await press(page,'SP01');await press(page,'SP02');await click(page,'Xem đơn');await show(page,'74.000 ₫');
 await press(page,'open-prebill');await show(page,'PHIẾU TẠM TÍNH');
 await press(page,'close-print-preview');await click(page,'Xác nhận đã nhận');
 await show(page,'Đã lưu đơn #0001 · 74.000 ₫');await mark('saved simulated test sale through merchant register');

 await page.waitForFunction(()=>!!navigator.serviceWorker.controller);
 await context.setOffline(true);
 await page.reload({waitUntil:'domcontentloaded'});
 await show(page,'Đăng nhập chủ cửa hàng');await show(page,'Quán Trà Mây');
 await pin(page,'193528');await show(page,'Mã PIN không đúng.');
 await pin(page,'193527');await show(page,'Thực thu hôm nay');
 await verifyReceipt(page);await mark('receipt survives offline reload and requires owner PIN');

 await press(page,'manager-home');await press(page,'manager-settings');
 await press(page,'my-shops');await press(page,'add-shop');
 await page.getByTestId('shop-name').fill('Tiệm Bánh Trăng');
 await press(page,'industry-3');await press(page,'welcome-next');await press(page,'start-empty');
 await press(page,'welcome-next');await press(page,'create-shop');
 await show(page,'Tiệm Bánh Trăng');await show(page,'Thực thu hôm nay');
 await press(page,'manager-report');await show(page,'Tổng thu: 0 ₫');
 await press(page,'manager-home');await press(page,'manager-settings');
 await mark('second shop starts with an independent empty sales ledger');
 const pending=page.waitForEvent('download');
 await press(page,'backup-browser');
 const backup=await (await pending).path();
 assert.ok(backup);await mark('downloaded SQLite backup from settings');
 const old=await page.evaluate(()=>localStorage.getItem('vie-pos:nsh:sqlite:v1'));
 assert.equal(old,'existing-demo-key','legacy database must not be written');
 await context.setOffline(false);
 const fresh=await browser.newContext({viewport,locale:'vi-VN'});
 try {
   const restored=await fresh.newPage();
   restored.on('pageerror',error=>errors.push(String(error)));
   await restored.goto(url);
   await show(restored,'Chào mừng đến với Vie POS');
   const choosing=restored.waitForEvent('filechooser');
   await press(restored,'restore-browser-backup');
   await (await choosing).setFiles(backup);
   await show(restored,'Đăng nhập chủ cửa hàng');await pin(restored,'193527');
   await show(restored,'Tiệm Bánh Trăng');
   await press(restored,'manager-settings');await press(restored,'my-shops');await press(restored,'shop-0');
   await verifyReceipt(restored);
   await mark('restored the same receipt in a fresh browser profile');
 } finally {await fresh.close();}
 assert.deepEqual(errors,[]);
} catch(error) {
 console.log('Visible UI at failure:\n'+(await page.locator('body').innerText()).slice(0,6500));
 console.log('Page errors: '+JSON.stringify(errors));
 throw error;
} finally {
 await context.close();
 if(page.video())console.log('Recording:',await page.video().path());
 await browser.close();
}
