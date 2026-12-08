import javascript from '@eslint/js';
import angular from 'angular-eslint';
import { defineConfig } from 'eslint/config';
import typescript from 'typescript-eslint';

export default defineConfig(
  { ignores: ['dist', 'node_modules', '.home', '.angular', 'out-tsc', '*.js', '*.mjs'] },
  {
    files: ['src/**/*.ts'],
    extends: [
      javascript.configs.recommended,
      ...typescript.configs.strictTypeChecked,
      ...typescript.configs.stylisticTypeChecked,
      ...angular.configs.tsRecommended,
    ],
    languageOptions: {
      parserOptions: { projectService: true, tsconfigRootDir: import.meta.dirname },
    },
    processor: angular.processInlineTemplates,
    rules: {
      '@angular-eslint/component-selector': [
        'error',
        { type: ['element', 'attribute'], prefix: 'crisol', style: 'kebab-case' },
      ],
      '@angular-eslint/directive-selector': ['error', { type: 'attribute', prefix: 'crisol', style: 'camelCase' }],
      '@angular-eslint/prefer-on-push-component-change-detection': 'error',
      '@angular-eslint/prefer-signals': 'error',
      '@angular-eslint/no-host-metadata-property': 'off',
      '@typescript-eslint/consistent-type-assertions': ['error', { assertionStyle: 'never' }],
      '@typescript-eslint/restrict-template-expressions': ['error', { allowNumber: true }],
      // Behaviour lives in classes (no loose functions), so a class may hold only static methods.
      '@typescript-eslint/no-extraneous-class': ['error', { allowWithDecorator: true, allowStaticOnly: true }],
      '@typescript-eslint/prefer-nullish-coalescing': ['error', { ignorePrimitives: { string: true } }],
      // Angular and CDK take configuration classes (DialogConfig, ...) that are meant to be passed as literals.
      '@typescript-eslint/no-unsafe-class-instance-assignment': 'off',
    },
  },
  // Imports point down the layers only: core ← design ← views ← shell ← addons ← pages and the app; an addon never
  // imports another (add each new addon here).
  ...[
    ['core', ['design', 'views', 'shell', 'addons', 'pages']],
    ['design', ['views', 'shell', 'addons', 'pages']],
    ['views', ['shell', 'addons', 'pages']],
    ['shell', ['addons', 'pages']],
    ['addons/base', ['pages', 'addons/mail']],
    ['addons/mail', ['pages', 'addons/base']],
  ].map(([layer, above]) => ({
    files: [`src/app/${layer}/**/*.ts`],
    rules: {
      'no-restricted-imports': [
        'error',
        {
          patterns: above.map((name) => ({
            group: [`**/${name}/**`],
            message: `${layer} must not import ${name}: imports point down the layers (web/README.md).`,
          })),
        },
      ],
    },
  })),
  {
    files: ['e2e/**/*.ts', 'playwright.config.ts'],
    extends: [
      javascript.configs.recommended,
      ...typescript.configs.strictTypeChecked,
      ...typescript.configs.stylisticTypeChecked,
    ],
    languageOptions: {
      parserOptions: { projectService: true, tsconfigRootDir: import.meta.dirname },
    },
    rules: {
      '@typescript-eslint/consistent-type-assertions': ['error', { assertionStyle: 'never' }],
    },
  },
  {
    files: ['src/app/core/api/serverJson.ts'],
    rules: {
      '@typescript-eslint/consistent-type-assertions': 'off',
      '@typescript-eslint/no-unnecessary-type-parameters': 'off',
    },
  },
  {
    files: ['src/**/*.html'],
    extends: [...angular.configs.templateRecommended, ...angular.configs.templateAccessibility],
    rules: {
      '@angular-eslint/template/prefer-control-flow': 'error',
      '@angular-eslint/template/prefer-self-closing-tags': 'error',
      // Icon buttons get their accessible name from the `label` input (aria-label on the host).
      '@angular-eslint/template/elements-content': ['error', { allowList: ['label'] }],
    },
  },
);
