// Stand-in for `@get-bb/plugin-sdk/app`: the page's calls go to preview/serve.mjs, which runs the plugin's own server.ts.
import * as lucide from "lucide-react";

const rpc = { call: async (method: string, input: unknown) => {
  const r = await (await fetch(`/rpc/${method}`, { method: "POST", body: JSON.stringify(input) })).json();
  if (r.error) throw new Error(r.error);
  return r.result;
} };
const nav = { toThread: (id: string) => { document.title = id; } };
export const useRpc = () => rpc;
export const useBbNavigate = () => nav;
export const experimental_usePluginId = () => "kit";
export const definePluginApp = (setup: unknown) => setup;
// The host's icon names that lucide spells differently.
const ALIAS: Record<string, string> = { Loading: "LoaderCircle", BellDot: "BellDot", AlertTriangle: "TriangleAlert", CircleQuestion: "CircleHelp" };
export function experimental_Icon({ name, ...rest }: { name: string; className?: string }) {
  const Shape = (lucide as unknown as Record<string, typeof lucide.Circle>)[ALIAS[name] ?? name] ?? lucide.Circle;
  return <Shape strokeWidth={1.75} {...rest} />;
}
