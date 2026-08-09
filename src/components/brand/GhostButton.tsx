import React from "react";

const GhostButton = React.forwardRef<
  HTMLButtonElement,
  React.ButtonHTMLAttributes<HTMLButtonElement>
>(({ className = "", children, ...rest }, ref) => (
  <button
    ref={ref}
    className={[
      "inline-flex items-center gap-[0.6rem] px-[1.4rem] py-[0.8rem]",
      "font-mono text-[0.78rem] font-semibold uppercase tracking-[0.18em] text-ink",
      "border border-border-strong rounded-none bg-transparent",
      "transition duration-200",
      "hover:bg-ink/[0.04] hover:border-ink",
      "disabled:opacity-50 disabled:cursor-not-allowed",
      className,
    ].join(" ")}
    {...rest}
  >
    {children}
  </button>
));
GhostButton.displayName = "GhostButton";
export default GhostButton;
