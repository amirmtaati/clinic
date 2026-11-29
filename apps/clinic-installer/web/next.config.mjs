/** @type {import("next").NextConfig} */
const nextConfig = {
  output: "export",
  devIndicators: false,
  agentRules: false,
  trailingSlash: true,
  images: { unoptimized: true },
  transpilePackages: ["@clinic/ui"],
};

export default nextConfig;
