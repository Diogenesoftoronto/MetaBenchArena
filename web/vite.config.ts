import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";
import { fileURLToPath } from "node:url";
import { dirname, resolve } from "node:path";

const root = dirname(fileURLToPath(import.meta.url));

export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: {
      "@": resolve(root, "src"),
      "@bench": resolve(root, ".."),
    },
  },
  server: {
    port: 5180,
    host: "127.0.0.1",
    fs: {
      // Allow importing JSON fixtures and schemas from the Rust workspace root.
      allow: [resolve(root, ".."), resolve(root, "../..")],
    },
  },
  build: {
    target: "es2022",
    sourcemap: true,
    outDir: "dist",
  },
});
