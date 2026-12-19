import { open, test } from "nsh/test";
import { heldFlow } from "./HeldFlow";
for (const width of [390, 1200]) {
  test(`hold, next sale, resume and settle at ${width}px`, async()=>{
    await heldFlow(await open(".",{width,height:844}));
  }, 120000);
}
