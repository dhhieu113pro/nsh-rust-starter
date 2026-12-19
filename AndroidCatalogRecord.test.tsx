import { open, test } from "nsh/test";
import { catalogFlow } from "./CatalogFlow";
test("records menu administration and a staff sale on Android", async()=>{
  const app=await open(".");
  await app.screenshot("test-recordings/00-login.png");await app.wait(2400);
  await catalogFlow(app,async(name)=>{await app.screenshot(`test-recordings/${name}.png`);await app.wait(1600);});
},240000);
