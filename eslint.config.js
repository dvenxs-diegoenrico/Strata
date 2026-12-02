import js from '@eslint/js';
import tseslint from 'typescript-eslint';

const FORBIDDEN_MATH = [
  'random',
  'sin',
  'cos',
  'tan',
  'asin',
  'acos',
  'atan',
  'atan2',
  'sinh',
  'cosh',
  'tanh',
  'asinh',
  'acosh',
  'atanh',
  'exp',
  'expm1',
  'log',
  'log2',
  'log10',
  'log1p',
  'pow',
  'hypot',
  'cbrt',
];

export const simPurityRules = {
  'no-restricted-globals': [
    'error',
    ...[
      'Date',
      'performance',
      'process',
      'window',
      'document',
      'navigator',
      'setTimeout',
      'setInterval',
      'setImmediate',
      'queueMicrotask',
      'requestAnimationFrame',
      'fetch',
      'localStorage',
      'sessionStorage',
      'Buffer',
      'require',
      'crypto',
    ].map((name) => ({
      name,
      message: `'${name}' is forbidden in packages/sim (purity rule, see CLAUDE.md).`,
    })),
  ],
  'no-restricted-properties': [
    'error',
    ...FORBIDDEN_MATH.map((property) => ({
      object: 'Math',
      property,
      message: `Math.${property} is forbidden in packages/sim (non-deterministic across engines).`,
    })),
    { object: 'globalThis', property: 'Date', message: 'No wall-clock in sim.' },
    { object: 'globalThis', property: 'performance', message: 'No wall-clock in sim.' },
  ],
  'no-restricted-imports': [
    'error',
    {
      patterns: [
        { group: ['node:*'], message: 'No Node built-ins in packages/sim.' },
        {
          group: ['@strata/cli', '@strata/cli/*', '**/packages/cli/**'],
          message: 'sim must not depend on cli.',
        },
      ],
    },
  ],
  'no-restricted-syntax': [
    'error',
    {
      selector: 'ForInStatement',
      message: 'for...in has unordered/prototype semantics; iterate sorted keys.',
    },
    { selector: 'NewExpression[callee.name="Date"]', message: 'No wall-clock in sim.' },
  ],
  '@typescript-eslint/require-array-sort-compare': 'error',
};

export default tseslint.config(
  // tools/ holds the Python art pipeline and the zero-build Three.js viewer: separate toolchain, not TS workspace.
  { ignores: ['node_modules/**', '**/dist/**', 'coverage/**', 'tools/**', 'assets/**'] },
  js.configs.recommended,
  ...tseslint.configs.strictTypeChecked,
  {
    languageOptions: {
      parserOptions: {
        projectService: { allowDefaultProject: ['eslint.config.js', 'vitest.config.ts'] },
        tsconfigRootDir: import.meta.dirname,
      },
    },
    rules: {
      '@typescript-eslint/no-explicit-any': 'error',
      '@typescript-eslint/consistent-type-imports': 'error',
      '@typescript-eslint/restrict-template-expressions': ['error', { allowNumber: true }],
      '@typescript-eslint/no-unnecessary-condition': 'error',
      '@typescript-eslint/no-confusing-void-expression': [
        'error',
        { ignoreArrowShorthand: true, ignoreVoidOperator: true },
      ],
      // Token-typed generic APIs (store<S>(token), get<K>(col)) intentionally use single-use type parameters.
      '@typescript-eslint/no-unnecessary-type-parameters': 'off',
    },
  },
  { files: ['eslint.config.js', 'vitest.config.ts'], ...tseslint.configs.disableTypeChecked },
  { files: ['packages/sim/**/*.ts'], rules: simPurityRules },
  {
    // Typed-array indexing under noUncheckedIndexedAccess requires assertions in the kernel.
    files: [
      'packages/sim/src/kernel/**/*.ts',
      'packages/sim/src/demo/**/*.ts',
      'packages/sim/src/economy/**/*.ts',
      'packages/sim/src/world/**/*.ts',
      'packages/sim/src/mind/**/*.ts',
      'packages/sim/src/lifecycle/**/*.ts',
    ],
    rules: { '@typescript-eslint/no-non-null-assertion': 'off' },
  },
  {
    files: ['**/*.test.ts', 'tests/**/*.ts'],
    rules: {
      '@typescript-eslint/no-non-null-assertion': 'off',
      '@typescript-eslint/no-unnecessary-condition': 'off',
    },
  },
);
