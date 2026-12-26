import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react()],
  server: {
    host: "localhost",
    port: 5173,
    strictPort: true,
    // The server only answers to its own host name.
    proxy: { "/api": { target: `http://127.0.0.1:${process.env.CUTROO_PORT ?? 7788}`, changeOrigin: true } },
  },
  test: { environment: "jsdom", setupFiles: "./src/test-setup.ts", css: false },
});
