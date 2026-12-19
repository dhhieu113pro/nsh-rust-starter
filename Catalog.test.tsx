import { open, test } from "nsh/test";
import { catalogFlow } from "./CatalogFlow";
for (const width of [390,1200]) {
  test(`manager adds menu and topping, staff sells and old receipt survives at ${width}px`,async()=>{
    await catalogFlow(await open(".",{width,height:844}));
  },180000);
}
