import test from 'node:test';
import assert from 'node:assert/strict';
import {nativeTheme} from '../scripts/theme.mjs';
test('web uses native colors in both modes and native icon paths',async()=>{
 const {css,paths}=await nativeTheme(new URL('../../',import.meta.url));
 const [light,dark]=css.split(':root[data-theme="dark"]');
 assert.match(light,/--pos-canvas: #eaf3fa/);
 assert.match(dark,/--pos-canvas: #0e1929/);
 assert.match(light,/--pos-tab-selected: #e0f4ec/);
 assert.match(dark,/--pos-tab-selected: #48505a/);
 assert.match(light,/--pos-chip-selected: #ffd467/);
 assert.match(dark,/--pos-chip-selected: #815300/);
 assert.match(paths.Cart,/^M2 3/);
});
