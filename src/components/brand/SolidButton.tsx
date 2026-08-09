import React from "react";

/**
 * Primary CTA. Flat ink-on-cream, hover inverts to outlined.
 *
 * Square corners + hairline border are load-bearing — they enforce the
 * Palantir editorial aesthetic that the website design system mandates
 * (voicebuddy-website/design-system/voicebuddy/MASTER.md §3, §5). Do not bring
 * back the pink/purple/cyan gradient — that variant was explicitly listed
 * as an anti-pattern.
 */
const SolidButton = React.forwardRef<
  HTMLButtonElement,
  React.ButtonHTMLAttributes<HTMLButtonElement>
>(({ className = "", children, ...rest }, ref) => (
  <button
    ref={ref}
    className={[
      "inline-flex items-center gap-[0.6rem] px-[1.6rem] py-[0.85rem]",
      "font-mono text-[0.78rem] font-semibold uppercase tracking-[0.18em]",
      "rounded-none border border-ink bg-ink text-bg",
      "transition-colors duration-200",
      "hover:bg-transparent hover:text-ink",
      "disabled:opacity-50 disabled:cursor-not-allowed disabled:hover:bg-ink disabled:hover:text-bg",
      className,
    ].join(" ")}
    {...rest}
  >
    {children}
  </button>
));
SolidButton.displayName = "SolidButton";
export default SolidButton;
