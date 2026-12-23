import { bindings, defineConfig, exports } from "cf/config";

export default defineConfig({
  worker: {
    name: "altcha-rs-demo",
    compatibilityDate: "2026-12-19",
    entrypoint: "dist/worker/index.js",
    workersDev: true,
    previewUrls: true,
    observability: { enabled: true },
    exports: {
      Demo: exports.durableObject({ storage: "sqlite" }),
    },
    env: {
      ASSETS: bindings.assets(),
    },
    assets: {
      notFoundHandling: "single-page-application",
      runWorkerFirst: ["/api/*"],
    },
  },
});
