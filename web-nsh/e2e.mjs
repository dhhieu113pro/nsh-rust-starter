import assert from 'node:assert/strict';
import {mkdir} from 'node:fs/promises';
import {chromium} from 'playwright';

const url = process.env.VIE_POS_URL ?? 'http://127.0.0.1:9181/';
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
const show=async text=>page.getByText(text,{exact:false}).first().waitFor({state:'visible',timeout:15000});
const pause=async (stage)=>{console.log('PASS '+stage); await page.waitForTimeout(850);};
try {
 const response=await page.goto(url);assert(response?.ok(),'package did not serve');
 await show('Mây Coffee');await show('Đơn thử mất khi tải lại');
 await show('Matcha latte');await pause('shared NSH register renders in Chromium');
 await click('Chuyển sang giao diện tối');
 await button('Chuyển sang giao diện sáng').waitFor({state:'visible'});
 await pause('dark mode from shared Rust theme');
 await click('Chuyển sang giao diện sáng');
 if(process.env.VIE_POS_OFFLINE==='1')await context.setOffline(true);
 await click('Tùy chọn Matcha latte');
 await click(/^Size L|^L ·/);
 const radios=page.getByRole('button').filter({hasText:'30%'});
 if(await radios.count())await radios.first().click();
 else await click(/Đường.*30/);
 const ice=page.getByRole('button').filter({hasText:'100%'});
 if(await ice.count()>1)await ice.last().click();
 else await click(/Đá.*100/);
 await click(/^Trân châu/);
 await page.getByPlaceholder('Ví dụ: Để riêng topping', {exact:true}).fill('Để topping riêng');
 await pause('size, sugar, ice, topping and customer note');
 await click(/^Thêm vào giỏ/);
 await click('Xem đơn');await show('Ghi chú: Để topping riêng');
 await click('Giữ đơn');
 await click('Lưu đơn giữ');await show('Đã giữ đơn');
 await click('Đơn giữ');await click('Mở lại đơn');
 await show('Ghi chú: Để topping riêng');await show('Trân châu');await show('Đường 30% · Đá 100%');await show('58.000 ₫');
 await pause('held order reopened with options intact');
 await click('In Phiếu');await show('CHƯA THANH TOÁN');await pause('pre-bill preview');
 await click('Đóng');
 await click('Xác nhận đã nhận');
 await show('Đã lưu đơn');await pause('simulated checkout recorded');
 await click('Doanh thu');await show('Báo cáo doanh thu');
 await pause('sales report opened');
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
