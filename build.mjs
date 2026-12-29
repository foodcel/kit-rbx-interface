// One file out of the page's parts, for the window to carry: node build.mjs <out.html>
// No bundler: the types are taken out of core.ts by node itself, and all parts go into one script, in this order.
import { readFileSync, writeFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import { join } from "node:path";

const here = import.meta.dirname, read = (...p) => readFileSync(join(here, ...p), "utf8");
export function build() {
  // `import` and `export` between the parts fall away. Two parts with one name do not start, and say so.
  const plain = (text) => text.replace(/^import .*?;$/gms, "").replace(/^export (?=const|function|async|class)/gm, "");
  // core.ts has short names of its own (`open`, `live`, `pause`...): it lives in a room of its own and hands out what page.js needs.
  const core = `const { Day, live, respond, pause, jobView, dayFile } = (() => {\n${plain(stripTypeScriptTypes(read("board", "core.ts")))}\nreturn { Day, live, respond, pause, jobView, dayFile };\n})();`;
  const script = [plain(read("host.js")), core, plain(read("town.js")), plain(read("page.js"))].join("\n");
  if (script.includes("</script")) throw new Error("a part holds </script");
  return read("page.html").replace("/*page*/", () => script).replace("fox.png", () => `data:image/png;base64,${readFileSync(join(here, "fox.png")).toString("base64")}`);
}
if (import.meta.main) writeFileSync(process.argv[2], build());
