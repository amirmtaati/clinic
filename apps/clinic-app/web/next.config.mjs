/** @type {import("next").NextConfig} */
const nextConfig = {
  output: "export",
  devIndicators: false,
  trailingSlash: true,
  images: { unoptimized: true },
  transpilePackages: ["@clinic/ui"],
};

export default nextConfig;
