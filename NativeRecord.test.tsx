import { open, test } from "nsh/test";
import { ownerFlow } from "./OwnerFlow";

test("records the native Vie POS owner checkout", async () => {
  const app = await open(".");
  await app.screenshot("test-recordings/00-login.png");
  await app.wait(2300);
  await ownerFlow(app, async name => {
    await app.screenshot(`test-recordings/${name}.png`);
    await app.wait(name === "01-menu" ? 4000 : 2400);
  });
}, 240000);
