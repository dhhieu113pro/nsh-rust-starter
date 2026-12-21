import {html,render,nothing} from 'lit';
import {products,groups,drinkExtras,foodExtras,sizeDiff} from './menu.js';
import {read,commit,money,totals,lineTotal} from './store.js';
const date=s=>new Intl.DateTimeFormat('vi-VN',{dateStyle:'short',timeStyle:'short'}).format(new Date(s));
const dt=()=>new Date().toISOString();
const uid=()=>crypto.randomUUID();
const icon=(name,cls='')=>html`<svg class=${'native-icon '+cls} width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d=${NATIVE_ICONS[name]}></path></svg>`;
const groupIcon=['Menu','Cup','Leaf','Food'];
const itemLine=(p,f,extras)=>{const size=p.drink?String(f?.get('size')??'M'):null;
return {id:uid(),product:p.id,name:p.name,price:p.base+(size?sizeDiff[size]:0),qty:1,size,
 sugar:p.drink?Number(f?.get('sugar')??50):null,ice:p.drink?Number(f?.get('ice')??50):null,extras,note:String(f?.get('note')??'').trim()};};
const appearanceKey='vie-pos-appearance';

const plain=s=>s.toLowerCase().normalize('NFD').replace(/\p{Diacritic}/gu,'').replaceAll('đ','d');
const details=i=>[i.size?'Size '+i.size:null,i.sugar!=null?'Đường '+i.sugar+'%':null,i.ice!=null?'Đá '+i.ice+'%':null,...i.extras.map(x=>x.name),i.note?'Ghi chú: '+i.note:null].filter(Boolean).join(' · ');
const qty=c=>c.items.reduce((n,i)=>n+i.qty,0);
const buttons=(text,fn,{kind='',disabled=false}={})=>html`<button type="button" class="btn ${kind}" ?disabled=${disabled} @click=${fn}>${text}</button>`;
function receipt(order){
 return html`<section class="receipt">
 <h3>Mây Coffee</h3><p>${order.method?'Phiếu thanh toán':'Phiếu tạm tính'}</p><p>${date(order.at)} · Minh Anh</p>
 ${order.id?html`<p>Mã: ${order.id.slice(0,8).toUpperCase()}</p>`:nothing}<hr>
 ${order.cart.items.map(i=>html`<div class="split"><span>${i.qty} × ${i.name}</span><span>${money(lineTotal(i))}</span></div><p>${details(i)}</p>`)}
 <hr><div class="split"><span>Tạm tính</span><span>${money(order.sub)}</span></div>
 ${order.cut?html`<div class="split"><span>Giảm giá</span><span>−${money(order.cut)}</span></div>`:nothing}
 <div class="split"><strong>Tổng</strong><strong>${money(order.net)}</strong></div>
 ${order.method?html`<p>${order.method} (mô phỏng)</p>`:nothing}<p>Phiếu thử · Không phải hóa đơn điện tử.</p></section>`;
}
class PosApp extends HTMLElement{
 state=null; screen='sale'; dark=false; category='Tất cả'; query=''; modal=null; busy=false; offlineReady=false; status=''; error=false;
 connectedCallback(){
  document.querySelector('#startup')?.remove();
  try{this.dark=localStorage.getItem(appearanceKey)==='dark';}catch{}
  this.applyTheme();this.draw();this.load();
  window.addEventListener('online',()=>this.draw());
  window.addEventListener('offline',()=>this.draw());
  if('serviceWorker' in navigator){
   navigator.serviceWorker.register('/pos-sw.js', {scope:'/pos'}).then(()=>navigator.serviceWorker.ready).then(()=>{this.offlineReady=true;this.draw();}).catch(()=>this.draw());
  }
 }
 applyTheme(){document.documentElement.dataset.theme=this.dark?'dark':'light';}
 toggleTheme(){this.dark=!this.dark;this.applyTheme();try{localStorage.setItem(appearanceKey,this.dark?'dark':'light');}catch{}this.draw();}
 async load(){try{this.state=await read();}catch(e){this.initialError='Không mở được bộ nhớ cục bộ. Hãy bật lưu trữ trong trình duyệt để dùng bản thử.';}this.draw();}
 msg(text,error=false){this.status=text;this.error=error;this.draw();}
 nav(screen){this.screen=screen;this.msg('');}
 async change(action,message,after){
  if(this.busy||!this.state)return;
  this.busy=true;this.draw();
  try{
   this.state=await commit(this.state.rev,action);
   if(after)after();
   this.status=message;this.error=false;
  }catch(e){
   if(e.stale)this.state=await read().catch(()=>this.state);
   this.status=e.message||'Không lưu được thao tác.';this.error=true;
  }finally{this.busy=false;this.draw();}
 }
 open(mode,value){this.status='';this.modal={mode,value};this.draw();this.querySelector('dialog').showModal();}
 dismiss(){const el=this.querySelector('dialog');if(el.open)el.close();this.modal=null;this.draw();}
 add(e,p){
  e.preventDefault();const f=new FormData(e.target);
  const extras=(p.drink?drinkExtras:foodExtras).filter(x=>f.getAll('extra').includes(x.name));
  const line=itemLine(p,f,extras);
  this.change({type:'add',line},'Đã thêm '+p.name+' vào đơn.',()=>this.dismiss());
 }
 quick(p){this.change({type:'add',line:itemLine(p,null,[])},'Đã thêm '+p.name+' vào đơn.');}
 minus(p){
  const lines=this.state.cart.items.filter(i=>i.product===p.id);
  if(lines.length===1)this.change({type:'quantity',id:lines[0].id,delta:-1},'Đã cập nhật số lượng.');
  else if(lines.length>1){this.msg('Chọn dòng muốn giảm trong đơn hiện tại.');this.querySelector('#cart')?.scrollIntoView({block:'start'});}
 }
 modalView(){
  if(!this.modal)return nothing;
  const {mode,value}=this.modal;
  const head=title=>html`<div class="split"><h2>${title}</h2>${buttons('Đóng',()=>this.dismiss(),{kind:'small'})}</div>`;
  const picks=(title,name,values,defaultValue)=>html`<fieldset><legend>${title}</legend>${values.map(([v,label])=>html`<label><input type="radio" name=${name} value=${v} .defaultChecked=${v===defaultValue}> ${label}</label>`)}</fieldset>`;
  if(mode==='product')return html`<form class="stack" @submit=${e=>this.add(e,value)}>
  ${head(value.name)}<p class="muted">Từ ${money(value.base)}</p>
  ${value.drink?html`${picks('Kích cỡ','size',[['S','S'],['M','M'],['L','L (+8.000 ₫)']],'M')}${picks('Đường','sugar',[[30,'30%'],[50,'50%'],[100,'100%']],50)}${picks('Đá','ice',[[30,'30%'],[50,'50%'],[100,'100%']],50)}`:nothing}
  <fieldset><legend>Topping</legend>${(value.drink?drinkExtras:foodExtras).map(x=>html`<div><label><input name="extra" value=${x.name} type="checkbox"> ${x.name} (+${money(x.price)})</label></div>`)}</fieldset>
  <label>Ghi chú của khách<textarea class="field" name="note" rows="2" maxlength="200" placeholder="Ví dụ: Để topping riêng"></textarea></label>
  <button class="btn main" ?disabled=${this.busy}>Thêm món</button></form>`;
  if(mode==='checkout')return html`<form class="stack" @submit=${e=>{
   e.preventDefault();const method=String(new FormData(e.target).get('method'));const id=uid();
   this.change({type:'checkout',id,at:dt(),method},'Đã lưu đơn mô phỏng. Không có giao dịch thật.',()=>{this.dismiss();this.screen='orders';});
  }}>${head('Thanh toán thử')}<p>Ghi nhận tại chỗ. Không thu tiền hay gửi lệnh chuyển khoản.</p>
  <div class="total">${money(totals(this.state.cart).net)}</div>
  ${picks('Phương thức','method',[['Tiền mặt','Tiền mặt'],['Chuyển khoản','Chuyển khoản']],'Tiền mặt')}
  <button class="btn main" ?disabled=${this.busy}>Xác nhận thanh toán thử</button></form>`;
  return html`<div class="stack">${head('Xem phiếu')}${receipt(value)}${buttons('In qua trình duyệt',()=>{
   const container=document.createElement('div');container.className='receipt-print';container.hidden=true;
   render(receipt(value),container);document.body.append(container);
   try{window.print();}finally{container.remove();}
  },{kind:'main'})}</div>`;
 }
 sale(){
  const {cart}=this.state,{sub,cut,net}=totals(cart);
  const matches=products.filter(p=>(this.category==='Tất cả'||p.group===this.category)&&plain(p.name).includes(plain(this.query.trim())));
  return html`<div class="workspace">
  <section class="panel pad"><div class="section-top"><div class="split"><h2>Thực đơn</h2><a class="btn small jump" href="#cart">Đơn (${qty(cart)})</a></div>
  <input aria-label="Tìm món" class="field" placeholder="Tìm món, ví dụ: matcha…" .value=${this.query} @input=${e=>{this.query=e.target.value;this.draw();}}>
  <div class="chips" aria-label="Loại món">${groups.map((g,i)=>html`<button class="chip" aria-pressed=${g===this.category} @click=${()=>{this.category=g;this.draw();}}>${icon(groupIcon[i])}<span>${g}${i===0?' · '+products.length:''}</span></button>`)}</div></div>
  ${matches.length?html`<div class="catalog">${matches.map(p=>{
   const count=cart.items.filter(i=>i.product===p.id).reduce((n,i)=>n+i.qty,0);
   return html`<article class=${'product'+(count?' picked':'')}>
    <button type="button" class="art" aria-label=${'Thêm 1 '+p.name} ?disabled=${this.busy} @click=${()=>this.quick(p)}>${icon(!p.drink?'Food':p.group==='Cà phê'?'Cup':'Leaf')}</button>
    <button type="button" class="options" aria-label=${'Tùy chọn '+p.name} @click=${()=>this.open('product',p)}><strong>${p.name}</strong><span>${icon('Options')} ${p.drink?'Size M':'Tùy chọn món'}</span></button>
    <strong class="price">${money(p.base)}</strong>
    <div class="product-counter"><button aria-label=${'Bớt '+p.name} type="button" ?disabled=${!count||this.busy} @click=${()=>this.minus(p)}>${icon('Minus')}</button><span>${count}</span><button aria-label=${'Thêm '+p.name} type="button" ?disabled=${this.busy} @click=${()=>this.quick(p)}>${icon('Add')}</button></div></article>`;
  })}</div>`:html`<p class="empty">Không tìm thấy món.</p>`}</section>
  <section id="cart" class="panel"><div class="pad"><div class="split"><h2>Đơn hiện tại</h2><span class="badge">${qty(cart)} món</span></div>
  ${cart.items.length?cart.items.map(i=>html`<div class="line stack"><div class="split"><strong>${i.name}</strong><strong>${money(lineTotal(i))}</strong></div><p class="smalltext">${details(i)}</p>
  <div class="actions"><button type="button" class="btn small" aria-label=${'Giảm số lượng '+i.name} ?disabled=${this.busy} @click=${()=>this.change({type:'quantity',id:i.id,delta:-1},'Đã cập nhật số lượng.')}>−</button>
  <span class="row">${i.qty}</span><button type="button" class="btn small" aria-label=${'Tăng số lượng '+i.name} ?disabled=${this.busy} @click=${()=>this.change({type:'quantity',id:i.id,delta:1},'Đã cập nhật số lượng.')}>+</button></div></div>`):
  html`<p class="empty muted">Chọn một món để bắt đầu.</p>`}</div>
  <div class="summary stack"><label>Giảm giá cả đơn
   <select class="field" aria-label="Giảm giá cả đơn" ?disabled=${this.busy||!cart.items.length} .value=${String(cart.discount)} @change=${e=>this.change({type:'discount',value:Number(e.target.value)},'Đã cập nhật giảm giá.')}>
    ${[0,5,10,15,20].map(n=>html`<option value=${n} ?selected=${cart.discount===n}>${n===0?'Không giảm giá':n+'%'}</option>`)}</select></label>
   <p class="split"><span>Tạm tính</span><span>${money(sub)}</span></p>
   ${cut?html`<p class="split"><span>Tiết kiệm</span><span>−${money(cut)}</span></p>`:nothing}
   <div class="payment-bar"><p><span>Khách cần trả</span><strong class="total">${money(net)}</strong></p>${buttons('Thanh toán thử',()=>this.open('checkout'),{kind:'main',disabled:this.busy||!cart.items.length})}</div>
   <div class="actions">${buttons('Giữ đơn',()=>this.change({type:'hold',id:uid(),at:dt()},'Đã lưu đơn vào mục Đơn giữ.'),{kind:'small',disabled:this.busy||!cart.items.length})}
   ${buttons('In phiếu',()=>this.open('receipt',{cart,at:dt(),...totals(cart)}),{kind:'small',disabled:this.busy||!cart.items.length})}</div></div></section></div>`;
 }
 history(){
  const hold=this.screen==='held', orders=hold?this.state.held:this.state.orders;
  return html`<section class="history"><div class="panel pad stack"><h2>${hold?'Đơn đang giữ':'Báo cáo doanh thu'}</h2>
  ${hold?html`<p class="muted">Đơn tạm không tính vào doanh thu.</p>`:html`<div class="metric"><span>Doanh thu thử · ${orders.length} đơn</span><strong>${money(orders.reduce((n,o)=>n+o.net,0))}</strong></div>`}
  ${orders.length?orders.map(o=>html`<article class="line stack"><div class="split"><strong>${date(o.at)}</strong><span>${money(totals(o.cart).net)}</span></div>
  <p class="muted">${o.cart.items.map(i=>i.qty+' × '+i.name).join(', ')}${o.method?' · '+o.method+' (mô phỏng)':''}</p>
  ${hold?buttons('Mở lại đơn',()=>this.change({type:'reopen',id:o.id},'Đã mở lại đơn tạm.',()=>{this.screen='sale';}),{kind:'small',disabled:this.busy}):buttons('Xem phiếu',()=>this.open('receipt',o),{kind:'small'})}</article>`):
  html`<p class="empty muted">${hold?'Chưa có đơn tạm.':'Chưa có đơn thanh toán.'}</p>`}
  </div></section>`;
 }
 draw(){
  const nav=[['sale','Bán hàng'],['held','Đơn giữ'+(this.state?.held.length?' ('+this.state.held.length+')':'')],['orders','Doanh thu']];
  render(html`<header class="top wrap"><div class="bar"><div class="brand"><img class="logo" src="/pos-demo-assets/icon.png" alt=""><div><h1>Mây Coffee</h1><p class="smalltext">Vie POS · Quầy bán hàng thử</p></div></div>
  <div class="top-actions"><span class="pill"><span class="dot" aria-hidden="true"></span>${!navigator.onLine?'Đang offline':this.offlineReady?'Sẵn sàng offline':'Đang chuẩn bị offline'}</span><button type="button" class="theme-toggle" aria-label=${this.dark?'Chuyển sang giao diện sáng':'Chuyển sang giao diện tối'} @click=${()=>this.toggleTheme()}>${icon(this.dark?'Sun':'Moon')}</button></div></div></header>
  <main class="wrap">
  <p role="status" class=${'status'+(this.error?' error':'')}>${this.status}</p>
  ${this.state?(this.screen==='sale'?this.sale():this.history()):html`<p class="loading" role="status">${this.initialError??'Đang mở dữ liệu trên thiết bị…'}</p>`}
  </main><nav class="links" aria-label="Điều hướng">${nav.map(([screen,label],i)=>html`<button class="nav" aria-current=${screen===this.screen?'page':nothing} @click=${()=>this.nav(screen)}>${icon(['Cart','Pause','Report'][i])}<span>${label}</span></button>`)}</nav><footer class="foot wrap">Bản thử miễn phí. Dữ liệu không gửi lên máy chủ và có thể mất nếu xóa bộ nhớ trình duyệt. Không dùng để thu tiền thật.</footer>
  <dialog class="dialog" @cancel=${e=>{e.preventDefault();this.dismiss();}}>${this.modalView()}${this.modal&&this.error?html`<p role="alert" class="error">${this.status}</p>`:nothing}</dialog>`,this);
 }
}
customElements.define('pos-app',PosApp);
