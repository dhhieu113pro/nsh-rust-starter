import { open, test } from "nsh/test";
import { operationsFlow } from "./OperationsFlow";
for (const width of [390, 1200]) {
  test(`void, cash change, close shift and refund at ${width}px`, async()=>{
    await operationsFlow(await open(".",{width,height:844}));
  }, 120000);
}
