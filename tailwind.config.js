/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}"],
  theme: {
    extend: {
      colors: {
        ink: "var(--color-ink)",
        "ink-muted": "var(--color-ink-muted)",
        "ink-faint": "var(--color-ink-faint)",
        "ink-quiet": "var(--color-ink-quiet)",
        bg: "var(--color-bg)",
        "bg-elev": "var(--color-bg-elev)",
        "bg-soft": "var(--color-bg-soft)",
        "bg-deep": "var(--color-bg-deep)",
        border: "var(--color-border)",
        "border-subtle": "var(--color-border-subtle)",
        "border-soft": "var(--color-border-soft)",
        "border-strong": "var(--color-border-strong)",
        accent: {
          DEFAULT: "var(--color-accent)",
          hover: "var(--color-accent-hover)",
          soft: "var(--color-accent-soft)",
          muted: "var(--color-accent-muted)",
        },
        text: "var(--color-ink)",
        background: "var(--color-bg)",
        "logo-primary": "var(--color-accent)",
        "logo-stroke": "var(--color-ink)",
        "text-stroke": "var(--color-text-stroke)",
        "mid-gray": "var(--color-mid-gray)",
      },
      fontFamily: {
        display: ["var(--font-display)"],
        sans: ["var(--font-sans)"],
        mono: ["var(--font-mono)"],
      },
      letterSpacing: {
        bracket: "0.22em",
        button: "0.18em",
        tight2: "-0.025em",
        tight3: "-0.035em",
      },
    },
  },
  plugins: [],
};
