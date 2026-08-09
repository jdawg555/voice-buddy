import i18next from "eslint-plugin-i18next";
import tsParser from "@typescript-eslint/parser";
import tsPlugin from "@typescript-eslint/eslint-plugin";
import reactHooks from "eslint-plugin-react-hooks";

// Desktop lint config (HEL-16 / cleanup WS4). The desktop is a Lane-1 PHI
// surface, so the rules below are about safety first, style second:
//   - no-console: a stray console.log on a briefing/patient screen can leak
//     PHI to devtools / a crash bundle. console.warn/error are allowed
//     because the Sentry PHI canary (sentry_filter.ts) logs a *generic*
//     drop message via console.warn — that path must keep working.
//   - no-explicit-any: `any` erases the types that keep PHI-shaped data in
//     its lane. 206 pre-existing uses are baselined (eslint-suppressions.json)
//     so this gate blocks NEW ones without forcing a big-bang cleanup.
//   - react-hooks: correctness; also registers the rule the codebase already
//     disables inline in FiveTrackBriefing.tsx.
//
// Ratchet model: errors are baselined via `eslint --suppress-all`
// (eslint-suppressions.json, committed). CI runs `eslint src`, which passes
// on suppressed violations and FAILS on any new one. Prune the backlog with
// `bun run lint:fix` / `eslint src --prune-suppressions` over time.
export default [
  {
    files: ["src/**/*.{ts,tsx}"],
    languageOptions: {
      parser: tsParser,
      parserOptions: {
        ecmaFeatures: {
          jsx: true,
        },
      },
    },
    plugins: {
      i18next,
      "@typescript-eslint": tsPlugin,
      "react-hooks": reactHooks,
    },
    rules: {
      // Catch text in JSX that should be translated.
      // "warn" (not "error") at this product phase: the desktop app
      // ships English-only for launch; in-product strings (Hub,
      // onboarding, Flow Bar) are intentionally not in the i18n
      // bundle yet. The sidebar/menu labels that ARE i18n'd are
      // managed via the JSON locale files. Re-enable as "error" once
      // we have a first non-English pilot signed.
      "i18next/no-literal-string": [
        "warn",
        {
          markupOnly: true, // Only check JSX content, not all strings
          ignoreAttribute: [
            "className",
            "style",
            "type",
            "id",
            "name",
            "key",
            "data-*",
            "aria-*",
          ], // Ignore common non-translatable attributes
        },
      ],

      // PHI-surface safety (see header).
      "no-console": ["error", { allow: ["warn", "error"] }],
      "@typescript-eslint/no-explicit-any": "error",

      // React correctness.
      "react-hooks/rules-of-hooks": "error",
      "react-hooks/exhaustive-deps": "warn",
    },
  },
];
