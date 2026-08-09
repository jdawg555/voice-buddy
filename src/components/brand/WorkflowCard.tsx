import React from "react";

// Signature Voice Buddy workflow card: white surface, hairline border, two
// pink corner ticks (top-left + bottom-right), deep low-opacity shadow.
const WorkflowCard = ({
  children,
  className = "",
}: {
  children: React.ReactNode;
  className?: string;
}) => (
  <div
    className={[
      "relative bg-bg border border-border rounded-2xl",
      "shadow-[0_18px_44px_rgba(15,24,38,0.07)]",
      "p-6",
      className,
    ].join(" ")}
  >
    <span
      aria-hidden="true"
      className="absolute -top-px -left-px w-[22px] h-[22px] border-t-2 border-l-2 border-accent rounded-tl-2xl pointer-events-none"
    />
    <span
      aria-hidden="true"
      className="absolute -bottom-px -right-px w-[22px] h-[22px] border-b-2 border-r-2 border-accent rounded-br-2xl pointer-events-none"
    />
    {children}
  </div>
);

export default WorkflowCard;
