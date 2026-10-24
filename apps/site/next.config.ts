import type { NextConfig } from "next";

const config: NextConfig = {
  // Static HTML, CSS and JS only: the site is served from S3 and CloudFront (ADR 0009, 0038).
  output: "export",
  // @atelier/tokens ships TypeScript source (ADR 0026).
  transpilePackages: ["@atelier/tokens"],
  reactStrictMode: true,
  poweredByHeader: false,
};

export default config;
