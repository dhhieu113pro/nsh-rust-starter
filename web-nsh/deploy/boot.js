const script = document.querySelector('#pos-boot');
const lockKey = 'vie-pos:nsh:sqlite:v1';
const busy = 'Vie POS đang mở ở thẻ khác. Hãy đóng thẻ đó rồi tải lại.';
const failed = 'Không mở được kho dữ liệu Vie POS. Hãy tải lại hoặc đổi trình duyệt.';
try {
  if (!navigator.locks) throw new Error(failed);
  await new Promise((resolve, reject) => {
    navigator.locks.request(lockKey, {ifAvailable:true}, lock => {
      if (!lock) { reject(new Error(busy)); return; }
      // Leave the promise pending. The browser releases it on tab close,
      // reload, or crash; no application state can outlive the lock.
      Object.defineProperty(window, '__viePosWriter', {value:true});
      resolve();
      return new Promise(() => {});
    }).catch(reject);
  });
  await import(script.dataset.entry);
} catch (error) {
  const status = document.querySelector('#status');
  if (status) status.textContent = error.message === busy ? busy : failed;
  console.warn('Vie POS startup:', error);
}
