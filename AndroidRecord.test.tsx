import { open, test } from "nsh/test";
import { roleFlow } from "./RoleFlow";

test("records all three roles on Android native host", async () => {
  const app = await open(".");
  await app.screenshot("test-recordings/00-login.png");
  await app.wait(2300);
  await roleFlow(app, async name => {
    await app.screenshot(`test-recordings/${name}.png`);
    await app.wait(900);
  });
}, 240000);
