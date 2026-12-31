import { defineConfig } from "@hey-api/openapi-ts";

/** Generates the typed API client from the backend's own description. */
export default defineConfig({
  input: "./openapi.json",
  output: { path: "./src/lib/api/generated" },
  plugins: ["@hey-api/client-fetch", "@hey-api/typescript", "@hey-api/sdk"],
});
