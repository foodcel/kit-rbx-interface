// The board of kit: one page, "Studio" in the sidebar.
import { definePluginApp } from "@get-bb/plugin-sdk/app";
import { BoardPage } from "./page";

export default definePluginApp((app) => {
  app.slots.navPanel({ id: "kit", title: "Studio", icon: "Layers", path: "kit", component: BoardPage });
});
