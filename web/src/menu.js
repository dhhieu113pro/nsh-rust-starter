const item=(id,name,group,base,icon,tone)=>({id,name,group,base,icon,tone,drink:group!=='Bánh & món nhẹ'});
export const products=[
 item('sua','Cà phê sữa đá','Cà phê',29000,'☕','#e9dfcf'),item('bacxiu','Bạc xỉu','Cà phê',35000,'🥛','#f1e6d3'),
 item('matcha','Matcha latte','Trà & matcha',45000,'🍵','#e0efda'),item('dao','Trà đào cam sả','Trà & matcha',39000,'🍑','#f8e4d4'),
 item('sen','Trà sen vàng','Trà & matcha',39000,'🫖','#f1edcf'),item('den','Cà phê đen đá','Cà phê',25000,'🧊','#e9e1db'),
 item('croissant','Croissant bơ','Bánh & món nhẹ',32000,'🥐','#f5e5cb'),item('mi','Bánh mì gà xé','Bánh & món nhẹ',39000,'🥖','#f3e9d1'),
 item('bonglan','Bông lan trứng muối','Bánh & món nhẹ',35000,'🍰','#f3e3e5')
];
export const groups=['Tất cả','Cà phê','Trà & matcha','Bánh & món nhẹ'];
export const drinkExtras=[{name:'Trân châu',price:5000},{name:'Thạch dừa',price:5000},{name:'Kem sữa',price:7000}];
export const foodExtras=[{name:'Thêm trứng',price:7000}];
export const sizeDiff={S:0,M:0,L:8000};
