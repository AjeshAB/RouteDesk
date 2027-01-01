import type { NextConfig } from "next";

const apiUrl = process.env.API_URL ?? "http://127.0.0.1:8080";

const nextConfig: NextConfig = {
  poweredByHeader: false,
  // The Docker image needs only the files that are really used. `npm start` does
  // not work with such a build, so it has to be asked for.
  output: process.env.BUILD_STANDALONE === "true" ? "standalone" : undefined,
  experimental: {
    // Without this, uploads above 10 MB are cut off on their way to the API. A
    // little more than the API accepts, so that the API can explain its limit.
    proxyClientMaxBodySize: "25mb",
  },
  /**
   * The browser only ever talks to this server, which passes API calls on. That
   * keeps the session cookie on one site and makes CORS unnecessary.
   */
  async rewrites() {
    return [{ source: "/api/:path*", destination: `${apiUrl}/api/:path*` }];
  },
  async headers() {
    return [
      {
        source: "/:path*",
        headers: [
          { key: "X-Frame-Options", value: "DENY" },
          { key: "X-Content-Type-Options", value: "nosniff" },
          { key: "Referrer-Policy", value: "strict-origin-when-cross-origin" },
        ],
      },
    ];
  },
};

export default nextConfig;
