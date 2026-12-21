import test from 'node:test';
import assert from 'node:assert/strict';
import {init,updateModel,totals} from '../src/store.js';
const line={id:'1',product:'matcha',name:'Matcha latte',price:53000,qty:1,size:'L',sugar:30,ice:100,extras:[{name:'Trân châu',price:5000}],note:'Để topping riêng'};
test('order survives hold, serialization, and reopening with the same amount and options',()=>{
 const actions=[
 {type:'add',line},{type:'discount',value:10},{type:'hold',id:'held',at:'2026-12-21T02:00:00Z'}];
 let s=actions.reduce(updateModel,init());
 assert.equal(s.cart.items.length,0);assert.equal(s.orders.length,0);
 s=updateModel(JSON.parse(JSON.stringify(s)),{type:'reopen',id:'held'});
 assert.deepEqual(s.cart.items,[line]);assert.deepEqual(totals(s.cart),{sub:58000,cut:5800,net:52200});assert.equal(s.held.length,0);
 s=updateModel(s,{type:'checkout',id:'paid',at:'2026-12-21T02:00:00Z',method:'Tiền mặt'});
 assert.equal(s.orders[0].net,52200);assert.equal(s.cart.items.length,0);
});
test('held order cannot overwrite the current cart',()=>{
 let s=[{type:'add',line},{type:'hold',id:'x',at:'now'},{type:'add',line}].reduce(updateModel,init());
 assert.throws(()=>updateModel(s,{type:'reopen',id:'x'}),/đơn hiện tại/);
 assert.equal(s.held.length,1);assert.equal(s.cart.items.length,1);
});
test('checkout rejects an empty cart and discount outside 0–100',()=>{
 assert.throws(()=>updateModel(init(),{type:'checkout',method:'Tiền mặt'}),/trống/);
 for(const value of [-1,101,NaN])assert.throws(()=>updateModel(init(),{type:'discount',value}),/100/);
});
