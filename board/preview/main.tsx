// The plugin's own page outside Cloudroom. ?theme=light for the light one; preview/serve.mjs serves it.
import { createRoot } from "react-dom/client";
import setup from "../app";

let Page = () => null as React.ReactNode;
(setup as unknown as (app: unknown) => void)({ slots: { navPanel: (p: { component: typeof Page }) => { Page = p.component; } } });
document.documentElement.classList.toggle("dark", !location.search.includes("light"));
createRoot(document.getElementById("root")!).render(<Page />);
