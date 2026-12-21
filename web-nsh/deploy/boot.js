const script = document.querySelector('#pos-boot');
const lockKey = 'vie-pos:nsh:owner:v1';
const maxBytes=3*1024*1024;
function saveBackup() {
  const snapshot=localStorage.getItem(lockKey);
  if(!snapshot)throw new Error('Chưa có dữ liệu để sao lưu.');
  const blob=new Blob([snapshot],{type:'application/json'});
  const url=URL.createObjectURL(blob);
  const a=document.createElement('a');
  a.href=url;a.download='Vie-POS-'+new Date().toISOString().slice(0,10)+'.viepos';
  document.body.append(a);a.click();a.remove();
  setTimeout(()=>URL.revokeObjectURL(url),60_000);
}
function selectBackup() {
  if(localStorage.getItem(lockKey)!==null) throw new Error('Chỉ khôi phục vào cửa hàng trống.');
  const input=document.createElement('input');
  input.type='file';input.accept='.viepos,application/json';
  input.addEventListener('change',async()=>{
    const file=input.files?.[0]; if(!file)return;
    try {
      if(!file.size||file.size>maxBytes||localStorage.getItem(lockKey)!==null)throw new Error();
      const text=await file.text();
      if(localStorage.getItem(lockKey)!==null)throw new Error();
      sessionStorage.setItem('vie-pos:nsh:owner:restore',text);
      location.reload();
    }catch {alert('Không đọc được tệp, hoặc cửa hàng đã có dữ liệu.');}
  },{once:true});
  input.click();
}
function printReceipt(content) {
  const frame=document.createElement('iframe');
  frame.title='In phiếu Vie POS';
  frame.style.cssText='position:fixed;width:1px;height:1px;opacity:0;pointer-events:none';
  document.body.append(frame);
  const target=frame.contentDocument;
  const style=target.createElement('style');
  style.textContent='@page{margin:3mm}body{margin:0;width:52mm;color:#000;background:#fff}pre{white-space:pre-wrap;font:11px/1.45 monospace;margin:0}';
  target.head.append(style);
  const pre=target.createElement('pre'); pre.textContent=content;target.body.append(pre);
  try{frame.contentWindow.focus();frame.contentWindow.print();}
  finally{setTimeout(()=>frame.remove(),60_000);}
}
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
      Object.assign(window,{__viePosExport:saveBackup,__viePosRestore:selectBackup,__viePosPrint:printReceipt});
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
