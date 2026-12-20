import { open, test } from "nsh/test";
import { ownerFlow } from "./OwnerFlow";

for (const width of [390, 1200]) {
  test(`creates a shop, checks owner PIN and records a sale at ${width}px`, async () => {
    await ownerFlow(await open(".", {width, height: 844}));
  }, 120000);
}
