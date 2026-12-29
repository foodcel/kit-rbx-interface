// The board without Cloudroom: the plugin's own server.ts and page on http://127.0.0.1:4179, on the example's folder.
//   node board/preview/serve.mjs [folder]     KIT_TOOLS: where the bundler and the CSS tool are put, outside the repo
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import plugin from "../server.ts";

const HERE = import.meta.dirname, ROOT = join(HERE, ".."), home = process.argv[2] ?? "C:/tmp/kit-new/board-home";
const TOOLS = process.env.KIT_TOOLS ?? "C:/tmp/kit-new/board-tools", own = (...p) => join(TOOLS, "node_modules", ...p);
if (!existsSync(own("lucide-react"))) {
  mkdirSync(TOOLS, { recursive: true });
  writeFileSync(join(TOOLS, "package.json"), "{}");
  execFileSync("npm install --no-audit --no-fund esbuild@0.28.2 @tailwindcss/cli@4.3.5 tailwindcss@4.3.5 tw-animate-css@1.5.0 lucide-react@1.94.0 react@19 react-dom@19", { cwd: TOOLS, stdio: "inherit", shell: true, windowsHide: true });
}
await createRequire(join(TOOLS, "x.js"))("esbuild").build({
  entryPoints: [join(HERE, "main.tsx")], outfile: join(TOOLS, "page.js"), bundle: true, jsx: "automatic", logLevel: "warning", define: { "process.env.NODE_ENV": '"production"' },
  alias: { "@get-bb/plugin-sdk/app": join(HERE, "sdk.tsx"), react: own("react"), "react-dom": own("react-dom"), "lucide-react": own("lucide-react") },
});
const css = (p) => join(ROOT, p).replaceAll("\\", "/");
writeFileSync(join(TOOLS, "in.css"), `@import "tailwindcss" source(none);\n@import "tw-animate-css";\n@source "${css("ui")}";\n@source "${css("page.tsx")}";\n${readFileSync(join(HERE, "theme.css"), "utf8")}`);
execFileSync(process.execPath, [own("@tailwindcss/cli/dist/index.mjs"), "-i", "in.css", "-o", "page.css"], { cwd: TOOLS, stdio: "ignore", windowsHide: true });

const kv = new Map(), rpc = {};
plugin({
  settings: { define: () => ({ get: async () => ({ home }) }) }, log: { warn: console.warn, info() {} }, onDispose() {},
  storage: { database: () => new DatabaseSync(":memory:"), migrate: (db, all) => all.forEach((s) => db.exec(s)), kv: { get: async (k) => kv.get(k), set: async (k, v) => kv.set(k, v) } },
  sdk: { threads: { get: async () => null }, plugins: { callRpc: async () => null } }, rpc: { register: (_, handlers) => Object.assign(rpc, handlers) },
});
createServer(async (req, res) => {
  if (req.method === "POST") {
    let body = "";
    for await (const part of req) body += part;
    const r = await Promise.resolve().then(() => rpc[req.url.slice(5)](JSON.parse(body))).then((result) => ({ result }), (e) => ({ error: e.message }));
    return res.end(JSON.stringify(r));
  }
  const file = /^\/(page\.(js|css))$/.exec(req.url)?.[1];
  res.setHeader("content-type", file?.endsWith("css") ? "text/css" : file ? "text/javascript" : "text/html; charset=utf-8");
  res.end(file ? readFileSync(join(TOOLS, file)) : '<!doctype html><meta name="viewport" content="width=device-width"><link rel="stylesheet" href="/page.css"><div id="root"></div><script src="/page.js"></script>');
}).listen(4179, "127.0.0.1", () => console.log(`http://127.0.0.1:4179  (process ${process.pid})`));
