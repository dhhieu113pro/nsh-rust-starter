import { open, test } from "nsh/test";
import { operationsFlow } from "./OperationsFlow";
test("records void, refunds and shift reconciliation on Android", async()=>{
  const app=await open(".");
  await app.screenshot("test-recordings/00-login.png");await app.wait(2400);
  await operationsFlow(app,async(name)=>{await app.screenshot(`test-recordings/${name}.png`);await app.wait(1600);});
},240000);
