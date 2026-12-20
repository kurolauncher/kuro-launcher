// Team-only build: `npm run dev:internal` / `npm run build:internal`.
// Sets KURO_INTERNAL=1 for both the web UI (vite.config.ts) and Rust
// (option_env! in src-tauri/src/build_kind.rs), then runs `tauri dev|build`.
import { spawn } from "node:child_process";

const mode = process.argv[2] === "build" ? "build" : "dev";
const child = spawn("npm", ["run", "tauri", "--", mode], {
  stdio: "inherit",
  shell: true,
  env: { ...process.env, KURO_INTERNAL: "1" },
});
child.on("exit", (code) => process.exit(code ?? 1));
