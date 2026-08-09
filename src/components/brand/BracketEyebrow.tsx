import React from "react";

// The signature Voice Buddy element: monospace text in literal brackets,
// hot pink, wide tracking, uppercase. Used as the eyebrow above every headline.
const BracketEyebrow = ({
  children,
  className = "",
  tone = "accent",
}: {
  children: React.ReactNode;
  className?: string;
  tone?: "accent" | "quiet";
}) => {
  const color = tone === "accent" ? "text-accent" : "text-ink-quiet";
  return (
    <p
      className={`font-mono text-[0.7rem] font-medium uppercase tracking-[0.22em] ${color} ${className}`}
    >
      [ {children} ]
    </p>
  );
};

export default BracketEyebrow;
