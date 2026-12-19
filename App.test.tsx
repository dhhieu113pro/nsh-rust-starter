import { open, test } from "nsh/test";
import { roleFlow } from "./RoleFlow";

for (const width of [390, 1200]) {
  test(`PIN bootstrap, staff shift isolation and read-only accountant at ${width}px`, async () => {
    await roleFlow(await open(".", {width,height:844}));
  }, 120000);
}
