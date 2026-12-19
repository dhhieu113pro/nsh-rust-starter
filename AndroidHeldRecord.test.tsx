import { open, test } from "nsh/test";
import { heldFlow } from "./HeldFlow";
test("records hold, next sale, resume and settle on Android", async()=>{
  const app=await open(".");
  await app.screenshot("test-recordings/00-login.png");await app.wait(2400);
  await heldFlow(app,async(name)=>{await app.screenshot(`test-recordings/${name}.png`);await app.wait(1600);});
},240000);
