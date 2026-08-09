import React from "react";

/** Intentionally blank — no Voice Buddy mark. App name lives in the OS title/Dock. */
const Wordmark = ({
  className = "",
  size: _size = "lg",
}: {
  className?: string;
  size?: "sm" | "md" | "lg";
}) => {
  return <div className={`min-h-[1.25rem] ${className}`} aria-hidden="true" />;
};

export default Wordmark;
