export const money = n => new Intl.NumberFormat('vi-VN',{style:'currency',currency:'VND'}).format(n);
export const blank = () => ({items:[], discount:0});
export const init = () => ({rev:0,cart:blank(),held:[],orders:[]});
export const lineTotal = l => (l.price+l.extras.reduce((n,x)=>n+x.price,0))*l.qty;
export function totals(cart){
 const sub=cart.items.reduce((n,l)=>n+lineTotal(l),0);
 const cut=Math.round(sub*Math.min(100,Math.max(0,cart.discount))/100);
 return {sub,cut,net:sub-cut};
}
export function updateModel(state,action){
 const next=structuredClone(state);
 const cart=next.cart;
 switch(action.type){
  case 'add':
   {const prev=cart.items.find(i=>same(i,action.line));if(prev)prev.qty++;else cart.items.push(action.line);break;}
  case 'quantity':
   {const line=cart.items.find(i=>i.id===action.id);if(!line)throw Error('Không tìm thấy món.');
   line.qty+=action.delta;cart.items=cart.items.filter(i=>i.qty>0);break;}
  case 'discount':
   if(!Number.isInteger(action.value)||action.value<0||action.value>100)throw Error('Giảm giá phải từ 0 đến 100%.');
   cart.discount=action.value;break;
  case 'hold':
   if(!cart.items.length)throw Error('Đơn đang trống.');
   next.held.unshift({id:action.id,at:action.at,cart});next.cart=blank();break;
  case 'reopen':
   if(cart.items.length)throw Error('Hãy lưu tạm hoặc thanh toán đơn hiện tại trước.');
   {const i=next.held.findIndex(o=>o.id===action.id);if(i===-1)throw Error('Không tìm thấy đơn tạm.');
   next.cart=next.held.splice(i,1)[0].cart;}break;
  case 'checkout':
   if(!cart.items.length)throw Error('Đơn đang trống.');
   if(!['Tiền mặt','Chuyển khoản'].includes(action.method))throw Error('Chọn phương thức thanh toán.');
   next.orders.unshift({id:action.id,at:action.at,method:action.method,cart,...totals(cart)});
   next.cart=blank();break;
  default:throw Error('Thao tác không hợp lệ.');
 }
 next.rev++;return next;
}
const same=(a,b)=>a.product===b.product&&a.size===b.size&&a.sugar===b.sugar&&a.ice===b.ice&&a.note===b.note&&JSON.stringify(a.extras)===JSON.stringify(b.extras);
const db = ()=>new Promise((ok,fail)=>{
 const req=indexedDB.open('vie-pos-may-coffee-web',1);
 req.onupgradeneeded=()=>req.result.createObjectStore('workspaces');
 req.onerror=()=>fail(req.error);
 req.onsuccess=()=>ok(req.result);
});
export async function read(){
 const conn=await db();try{return await new Promise((ok,fail)=>{
 const req=conn.transaction('workspaces').objectStore('workspaces').get('demo');
 req.onsuccess=()=>ok(req.result??init());req.onerror=()=>fail(req.error);
 });}finally{conn.close();}
}
export async function commit(rev,action){
 const conn=await db();try{return await new Promise((ok,fail)=>{
 const tx=conn.transaction('workspaces','readwrite'), rows=tx.objectStore('workspaces'), req=rows.get('demo');
 let next, error;
 tx.oncomplete=()=>ok(next);tx.onabort=()=>fail(error??tx.error??Error('Không lưu được vào trình duyệt.'));
 req.onsuccess=()=>{try{
 const latest=req.result??init();if(latest.rev!==rev){error=Error('Dữ liệu vừa đổi ở tab khác. Đã tải lại; vui lòng thử lại.');error.stale=true;throw error;}
 next=updateModel(latest,action);rows.put(next,'demo');
 }catch(e){error=e;tx.abort();}};
 });}finally{conn.close();}
}
