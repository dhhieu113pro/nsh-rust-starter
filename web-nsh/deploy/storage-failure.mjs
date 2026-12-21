import assert from 'node:assert/strict';
import {chromium} from 'playwright';

const url = process.env.VIE_POS_URL ?? 'http://127.0.0.1:9181/pos/';
assert.equal(new URL(url).hostname, '127.0.0.1', 'storage fault injection is local only');
const browser = await chromium.launch({executablePath:process.env.CHROMIUM_EXECUTABLE});
try {
  const page = await browser.newPage();
  const key = 'vie-pos:nsh:owner:v1';
  const stored = () => page.evaluate(key=>localStorage.getItem(key),key);
  const ready = () => page.getByText('Đăng nhập chủ cửa hàng',{exact:false}).waitFor();
  await page.goto(url);
  const press=(id)=>page.getByTestId(id).click();
  const pin=async()=>{for(const digit of '193527')await press(`pin-${digit}`);};
  await page.getByTestId('shop-name').locator('input').fill('Hạt Mây');
  await press('industry-0');await press('welcome-next');await press('start-empty');await press('welcome-next');
  await pin();await press('setup-submit');await pin();await press('setup-submit');
  await page.getByText('Thực thu hôm nay').first().waitFor();
  await press('manager-settings');await press('logout');await ready();
  const saved = await stored();
  assert(saved?.length > 1000);
  await page.evaluate(key=> {
    const original = Storage.prototype.setItem;
    Storage.prototype.setItem = function (name, value) {
      if(name === key) throw new DOMException('test quota error','QuotaExceededError');
      return original.call(this,name,value);
    };
  },key);
  await page.getByRole('button',{name:'Chuyển sang giao diện tối',exact:true}).click();
  await page.getByText('Không lưu được trên trình duyệt.',{exact:false}).waitFor();
  assert.equal(await stored(),saved,'failed write must not replace the last checkpoint');
  await page.reload();
  await ready();
  await page.getByRole('button',{name:'Chuyển sang giao diện tối',exact:true}).waitFor();
  console.log('PASS storage failure blocks demo; last checkpoint recovers on reload');

  // A corrupted snapshot must never be replaced with freshly seeded data.
  await page.evaluate(key=>localStorage.setItem(key,'not-a-database'),key);
  await page.reload();
  await page.getByText('Không đọc được dữ liệu Vie POS đã lưu.',{exact:false}).waitFor();
  assert.equal(await stored(),'not-a-database');
  console.log('PASS corrupt snapshot preserved and no sales UI allowed');
} finally { await browser.close(); }
