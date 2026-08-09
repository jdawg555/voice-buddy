// Subtle warm-monochrome breathing field behind hero surfaces.
//
// Previously a pink/cyan/purple blob field (lifted from an old voicebuddy.com
// hero). The website design system (voicebuddy-website/design-system/voicebuddy/
// MASTER.md §3) explicitly bans AI-purple gradients, so the gradient stops
// here are amber + ink at low opacity. The shape and motion stay — the
// "alive but quiet" feel is load-bearing on the empty-state Hub.
//
// CSS lives in App.css under the `.hb-*` namespace.

const HeroBlobs = () => (
  <div className="hb-bg" aria-hidden="true">
    <div className="hb-mesh"></div>
    <svg
      className="hb-svg"
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 1600 900"
      preserveAspectRatio="xMaxYMax slice"
      focusable="false"
    >
      <defs>
        <linearGradient id="hb-blob-a" x1="0%" y1="0%" x2="100%" y2="100%">
          <stop offset="0%" stopColor="#b8956a" stopOpacity="0.14" />
          <stop offset="55%" stopColor="#e8dfc9" stopOpacity="0.08" />
          <stop offset="100%" stopColor="#b8956a" stopOpacity="0" />
        </linearGradient>
        <linearGradient id="hb-blob-b" x1="100%" y1="0%" x2="0%" y2="100%">
          <stop offset="0%" stopColor="#0e0e0e" stopOpacity="0.06" />
          <stop offset="60%" stopColor="#0e0e0e" stopOpacity="0.03" />
          <stop offset="100%" stopColor="#0e0e0e" stopOpacity="0" />
        </linearGradient>
        <linearGradient id="hb-blob-c" x1="50%" y1="0%" x2="50%" y2="100%">
          <stop offset="0%" stopColor="#e8dfc9" stopOpacity="0.18" />
          <stop offset="100%" stopColor="#b8956a" stopOpacity="0.04" />
        </linearGradient>
      </defs>
      <g className="hb-blob-group hb-blob-group--a">
        <ellipse
          cx="1280"
          cy="620"
          rx="340"
          ry="240"
          transform="rotate(-22 1280 620)"
          fill="url(#hb-blob-a)"
        />
      </g>
      <g className="hb-blob-group hb-blob-group--b">
        <ellipse
          cx="1420"
          cy="520"
          rx="260"
          ry="320"
          transform="rotate(18 1420 520)"
          fill="url(#hb-blob-b)"
        />
      </g>
      <g className="hb-blob-group hb-blob-group--c">
        <ellipse
          cx="1180"
          cy="720"
          rx="280"
          ry="200"
          transform="rotate(8 1180 720)"
          fill="url(#hb-blob-c)"
        />
      </g>
    </svg>
    <div className="hb-grid"></div>
    <div className="hb-shimmer"></div>
  </div>
);

export default HeroBlobs;
