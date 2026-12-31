import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

const host = process.env.TAURI_DEV_HOST;

export default defineConfig(async () => ({
  plugins: [react()],
  // KURO_INTERNAL=1 (team builds only): turns on features still kept from testers.
  define: {
    "import.meta.env.VITE_KURO_INTERNAL": JSON.stringify(process.env.KURO_INTERNAL === "1" ? "1" : ""),
  },
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || true,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
}));
