import { defineConfig } from "vite";

export default defineConfig({
  publicDir: false,
  server: {
    host: "127.0.0.1",
    port: 5173,
    strictPort: true,
    cors: {
      origin: ["http://127.0.0.1:3000", "http://localhost:3000"],
    },
  },
  build: {
    outDir: "assets",
    emptyOutDir: false, // Keep other files in assets like images
    rollupOptions: {
      input: {
        app: "resources/js/app.ts",
      },
      output: {
        entryFileNames: "js/[name].js",
        chunkFileNames: "js/[name].js",
        assetFileNames: (assetInfo) => {
          if (assetInfo.name && assetInfo.name.endsWith(".css")) {
            return "css/[name][extname]";
          }
          return "assets/[name]-[hash][extname]";
        },
      },
    },
  },
});
