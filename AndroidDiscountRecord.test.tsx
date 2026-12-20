import { open, test } from "nsh/test";
import { discountFlow } from "./DiscountFlow";
test("records discount, receipt, cash reconciliation and refund on Android", async()=>{
  const app=await open(".");
  await app.screenshot("test-recordings/00-login.png");await app.wait(2400);
  await discountFlow(app,async(name)=>{await app.screenshot(`test-recordings/${name}.png`);await app.wait(1600);});
},240000);
