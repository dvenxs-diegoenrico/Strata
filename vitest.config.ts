import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  // Same file the workspace link resolves to (packages/sim exports ./src/index.ts); lets tests import apps/demo code,
  // which is not a workspace package and resolves @strata/sim by alias, like apps/demo/build.mjs.
  resolve: {
    alias: {
      '@strata/sim': fileURLToPath(new URL('./packages/sim/src/index.ts', import.meta.url)),
    },
  },
  test: {
    include: ['packages/*/src/**/*.test.ts', 'apps/*/src/**/*.test.ts', 'tests/**/*.test.ts'],
    testTimeout: 60_000,
  },
});
