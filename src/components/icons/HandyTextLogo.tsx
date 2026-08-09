import React from "react";

// Kept the export name `HandyTextLogo` for upstream-import compatibility.
// Visually this is the Voice Buddy word mark.
const HandyTextLogo = ({
  width,
  height,
  className,
}: {
  width?: number;
  height?: number;
  className?: string;
}) => {
  const w = width ?? 240;
  const h = height ?? Math.round(w * 0.32);
  return (
    <div
      className={className}
      style={{
        width: w,
        height: h,
        display: "inline-flex",
        flexDirection: "column",
        alignItems: "flex-start",
        justifyContent: "center",
        lineHeight: 1,
      }}
    >
      <span
        style={{
          fontFamily:
            'ui-sans-serif, -apple-system, BlinkMacSystemFont, "Inter", "Helvetica Neue", sans-serif',
          fontWeight: 600,
          fontSize: Math.round(w * 0.21),
          letterSpacing: "-0.02em",
          color: "currentColor",
        }}
      >
        Voice Buddy
      </span>
    </div>
  );
};

export default HandyTextLogo;
