interface OgCardProps {
  title: string;
  subtitle: string;
  footer: string;
}

// Discord/OG card in the app's own colors: #181818 window, violet accents,
// the bolt mark, no fake screenshots.
export function OgCard({ title, subtitle, footer }: OgCardProps) {
  return (
    <div
      style={{
        width: "100%",
        height: "100%",
        display: "flex",
        flexDirection: "column",
        alignItems: "center",
        justifyContent: "center",
        position: "relative",
        background: "#181818",
        fontFamily: "system-ui, -apple-system, sans-serif",
        padding: 64,
      }}
    >
      <div
        style={{
          position: "absolute",
          inset: 0,
          backgroundImage:
            "linear-gradient(rgba(138, 92, 246, 0.07) 1px, transparent 1px), linear-gradient(90deg, rgba(138, 92, 246, 0.07) 1px, transparent 1px)",
          backgroundSize: "48px 48px",
        }}
      />
      <div
        style={{
          position: "absolute",
          inset: 0,
          background:
            "radial-gradient(circle at 50% 55%, rgba(139, 92, 246, 0.16) 0%, rgba(139, 92, 246, 0) 60%)",
        }}
      />
      <div
        style={{
          position: "absolute",
          top: 0,
          left: 0,
          right: 0,
          height: 3,
          background: "#8b5cf6",
        }}
      />
      <div
        style={{
          position: "absolute",
          bottom: 0,
          left: 0,
          right: 0,
          height: 3,
          background: "#8b5cf6",
        }}
      />

      <div
        style={{
          display: "flex",
          flexDirection: "column",
          alignItems: "center",
          maxWidth: 980,
          width: "100%",
        }}
      >
        <svg
          width="128"
          height="128"
          viewBox="0 0 64 64"
          style={{ marginBottom: 24 }}
        >
          <rect x="2" y="2" width="60" height="60" rx="14" fill="#1e1e1e" />
          <rect
            x="3"
            y="3"
            width="58"
            height="58"
            rx="13"
            fill="none"
            stroke="#8b5cf6"
            strokeOpacity="0.35"
            strokeWidth="2"
          />
          <path
            d="M37 9 L17 38 L28.5 38 L25.5 55 L47 27 L34.5 27 Z"
            fill="#a78bfa"
          />
        </svg>
        <div
          style={{
            fontSize: 96,
            fontWeight: 700,
            lineHeight: 1.05,
            color: "#f5f5f5",
            letterSpacing: "-0.02em",
            textAlign: "center",
            display: "flex",
          }}
        >
          {title}
        </div>
        <div
          style={{
            fontSize: 32,
            lineHeight: 1.3,
            color: "#a0a0a0",
            marginTop: 20,
            maxWidth: 860,
            textAlign: "center",
            display: "flex",
          }}
        >
          {subtitle}
        </div>
      </div>

      <div
        style={{
          position: "absolute",
          bottom: 40,
          left: 0,
          right: 0,
          display: "flex",
          justifyContent: "center",
        }}
      >
        <div
          style={{
            fontSize: 18,
            color: "#666666",
            letterSpacing: "0.08em",
            display: "flex",
          }}
        >
          {footer}
        </div>
      </div>
    </div>
  );
}
