// Native Shell's actual selling screen is the source of truth, not a second palette.
import {readFile} from 'node:fs/promises';

export async function nativeTheme(root) {
 const read=name=>readFile(new URL('src/'+name,root),'utf8');
 const [pos,theme,tab,icons]=await Promise.all(['pos.rs','theme.rs','tab_bar.rs','icons.rs'].map(read));
 const hex=(value,label)=>{if(!value||!/^0x[\da-f]{6}$/i.test(value))throw new Error('Cannot read native theme: '+label);return value.toLowerCase();};
 const constant=(src,name)=>hex(src.match(new RegExp('const\\s+'+name+'\\s*:\\s*u32\\s*=\\s*(0x[0-9a-fA-F]+)'))?.[1],name);
 const mapping=(name)=>{
  const body=theme.match(new RegExp('fn '+name+'\\(.*?\\{[\\s\\S]*?match c \\{([\\s\\S]*?)_\\s*=>\\s*c,?'))?.[1];
  if(!body)throw new Error('Missing native dark-mode mapping: '+name);
  const pairs=new Map();
  for(const line of body.matchAll(/((?:0x[\da-f]+\s*\|\s*)*0x[\da-f]+)\s*=>\s*(0x[\da-f]+)\s*,/gi))
   for(const key of line[1].split('|')) pairs.set(hex(key.trim(),name),hex(line[2],name));
  return pairs;
 };
 const fg=mapping('ink'),bg=mapping('fill');
 const categorySelected=hex(icons.match(/\(true,\s*true\)\s*=>\s*\((0x[\da-f]+),/)?.[1],'selected category');
 const navBorder=hex(tab.match(/border_color\(theme::surface\((0x[\da-f]+)\)/)?.[1],'navigation border');
 const posConst=name=>constant(pos,name), navConst=name=>constant(tab,name);
 const tokens={
  canvas:[posConst('BG'),bg], surface:[posConst('WHITE'),bg], navy:[posConst('NAVY'),bg],
  text:[posConst('TEXT'),fg], muted:[posConst('MUTED'),fg], line:[navBorder,fg],
  blue:[posConst('BLUE'),fg], 'blue-button':[posConst('BLUE'),null],green:[posConst('GREEN'),fg],
  'green-button':[posConst('GREEN'),null], active:[posConst('ACTIVE'),bg],
  'tab-bar':[navConst('BAR'),bg], 'tab-selected':[navConst('SELECTED'),bg], 'tab-green':[navConst('GREEN'),fg],
  'chip-selected':[categorySelected,bg],
 };
 const edge=(selector,dark)=>selector+'{\n'+Object.entries(tokens).map(([key,[value,map]])=>`  --pos-${key}: #${(dark?map?.get(value)??value:value).slice(2)};`).join('\n')+'\n}\n';
 const paths={};
 for(const name of ['Moon','Sun','Search','Cart','Pause','Report','Menu','Cup','Food','Leaf','Add','Minus','Options','Store']){
  const path=icons.match(new RegExp('\\b'+name+'\\s*=>\\s*(?:\\{\\s*)?"([^"]+)"'))?.[1];
  if(!path)throw new Error('Missing native icon: '+name);
  paths[name]=path;
 }
 return {css:'/* Generated from src/pos.rs, src/theme.rs, src/tab_bar.rs and src/icons.rs. */\n'+edge(':root',false)+edge(':root[data-theme="dark"]',true), paths};
}
