import assert from 'node:assert/strict';
import {mkdir} from 'node:fs/promises';
import {chromium} from 'playwright';

const url = process.env.VIE_POS_URL ?? 'http://127.0.0.1:9181/pos/';
const wide = process.env.VIE_POS_MOBILE !== '1';
const headless = process.env.CHROMIUM_EXECUTABLE;
const viewport = wide ? {width:1440,height:900} : {width:390,height:844};
const dir = process.env.VIE_POS_RECORD_DIR ?? './proof';
await mkdir(dir,{recursive:true});
const browser = await chromium.launch({executablePath:headless});
const context = await browser.newContext({viewport,locale:'vi-VN',recordVideo:{dir,size:viewport}});
const base=new URL(url).origin;
await context.route('**/*', route=>{
  const target=new URL(route.request().url());
  return target.origin===base||['data:','blob:'].includes(target.protocol)?route.continue():route.abort();
});
const page = await context.newPage();
const errors=[];
page.on('pageerror',error=>errors.push(String(error)));
const button=(name)=>page.getByRole('button',{name,exact:typeof name==='string'});
const click=async name=>button(name).first().click({timeout:9000});
const press=async id=>page.getByTestId(id).click({timeout:9000});
const show=async text=>page.getByText(text,{exact:false}).first().waitFor({state:'visible',timeout:15000});
const pause=async (stage)=>{console.log('PASS '+stage); await page.waitForTimeout(850);};
try {
 const response=await page.goto(url);assert(response?.ok(),'package did not serve');
 await show('Mây Coffee');await show('Lưu trên trình duyệt này');
 await show('Matcha latte');await pause('shared NSH register renders in Chromium');
 await click('Chuyển sang giao diện tối');
 await button('Chuyển sang giao diện sáng').waitFor({state:'visible'});
 await pause('dark mode from shared Rust theme');
 await click('Chuyển sang giao diện sáng');
 const offline=process.env.VIE_POS_OFFLINE==='1';
 if(offline) {
   await page.waitForFunction(()=>!!navigator.serviceWorker.controller);
   await show('Sẵn sàng offline');
   await context.setOffline(true);
 }
 await click('Tùy chọn Matcha latte');
 await press('size-L');
 await press('sugar-30');
 await press('ice-100');
 await click(/^Trân châu/);
 await page.getByPlaceholder('Ví dụ: Để riêng topping', {exact:true}).fill('Để topping riêng');
 await pause('size, sugar, ice, topping and customer note');
 await click(/^Thêm vào giỏ/);
 await click('Xem đơn');await show('Ghi chú: Để topping riêng');
 await click('Giữ đơn');
 await click('Lưu đơn giữ');await show('Đã giữ đơn');
 await page.reload({waitUntil:'domcontentloaded'});
 await show('Lưu trên trình duyệt này');
 await click('Đơn giữ');await click('Mở lại đơn');
 await show('Ghi chú: Để topping riêng');await show('Trân châu');await show('Đường 30% · Đá 100%');await show('58.000 ₫');
 await pause('held order reopened with options intact');
 await press('open-prebill');await show('PHIẾU TẠM TÍNH');
 await press('direct-prebill');
 await show('Đã in mô phỏng phiếu tạm tính.');await pause('pre-bill preview and simulated printing');
 await click('Xác nhận đã nhận');
 const saved=page.getByText(/Đã lưu đơn #(\d+) · 58\.000 ₫/).first();
 await saved.waitFor({state:'visible'});
 const id=Number((await saved.innerText()).match(/#(\d+)/)[1]);
 await press('report-tab');await show('Báo cáo doanh thu');
 await press(`order-details-${id}`);await press(`receipt-preview-${id}`);
 await show('PHIẾU ĐÃ THANH TOÁN');await show('58.000 ₫');
 await pause('paid receipt and total verified');
 await page.reload({waitUntil:'domcontentloaded'});
 await show('Lưu trên trình duyệt này');
 await press('report-tab');await show('Báo cáo doanh thu');
 await press(`order-details-${id}`);await press(`receipt-preview-${id}`);
 await show('PHIẾU ĐÃ THANH TOÁN');await show('58.000 ₫');
 await pause(offline?'paid receipt survived offline reload':'paid receipt survived reload');
 if(offline)await context.setOffline(false);
 const second=await context.newPage();
 await second.goto(url);
 await second.getByText('Vie POS đang mở ở thẻ khác.',{exact:false}).waitFor({timeout:15000});
 await second.close();
 await pause('second tab blocked from writing');
 assert.deepEqual(errors,[]);
} catch(error) {
 console.log('Visible UI at failure:\n'+(await page.locator('body').innerText()).slice(0,6500));
 console.log('Console errors:',JSON.stringify(errors));
 throw error;
} finally {
 await context.close();
 if(page.video())console.log('Recording:',await page.video().path());
 await browser.close();
}
