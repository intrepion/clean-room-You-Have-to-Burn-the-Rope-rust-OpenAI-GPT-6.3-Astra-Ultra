import { defineConfig } from "astro/config";

export default defineConfig({
  base: process.env.BELLWAKE_BASE || "/",
  devToolbar: { enabled: false },
});
