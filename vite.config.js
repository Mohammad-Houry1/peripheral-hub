import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    // Cargo locks build outputs on Windows; watching them crashes Vite with EBUSY.
    watch: { ignored: ["**/src-tauri/**"] },
  },
});
