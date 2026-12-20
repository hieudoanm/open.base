import type { NextConfig } from 'next';

const nextConfig: NextConfig = {
  turbopack: {
    rules: {
      '*.css': {
        loaders: ['@tailwindcss/turbopack'],
      },
      '*.wasm': {
        type: 'wasm',
      },
    },
  },
};

export default nextConfig;
