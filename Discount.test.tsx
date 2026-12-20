import { open, test } from "nsh/test";
import { discountFlow } from "./DiscountFlow";
for (const width of [390, 1200]) {
  test(`discount, receipt, cash reconciliation and refund at ${width}px`, async()=>{
    await discountFlow(await open(".",{width,height:844}));
  }, 120000);
}
