"use client";

import React from "react";

const TWEMOJI_BASE = "https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg";
const TWEMOJI = (cp: string) => `${TWEMOJI_BASE}/${cp}.svg`;

function SmallIcon({ name, size = 12 }: { name: string; size?: number }) {
  const common = {
    width: size,
    height: size,
    viewBox: "0 0 24 24",
    fill: "none",
    stroke: "currentColor",
    strokeWidth: 2,
    strokeLinecap: "round" as const,
    strokeLinejoin: "round" as const,
  };
  if (name === "zap")
    return (
      <svg {...common}>
        <polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2" />
      </svg>
    );
  if (name === "hash")
    return (
      <svg {...common}>
        <line x1="4" y1="9" x2="20" y2="9" />
        <line x1="4" y1="15" x2="20" y2="15" />
        <line x1="10" y1="3" x2="8" y2="21" />
        <line x1="16" y1="3" x2="14" y2="21" />
      </svg>
    );
  if (name === "package")
    return (
      <svg {...common}>
        <path d="M16.5 9.4 7.55 4.24" />
        <path d="M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16z" />
        <polyline points="3.29 7 12 12 20.71 7" />
        <line x1="12" y1="22" x2="12" y2="12" />
      </svg>
    );
  if (name === "terminal")
    return (
      <svg {...common}>
        <polyline points="4 17 10 11 4 5" />
        <line x1="12" y1="19" x2="20" y2="19" />
      </svg>
    );
  if (name === "settings")
    return (
      <svg {...common}>
        <circle cx="12" cy="12" r="3" />
        <path d="M12 1v2M12 21v2M4.22 4.22l1.42 1.42M18.36 18.36l1.42 1.42M1 12h2M21 12h2M4.22 19.78l1.42-1.42M18.36 5.64l1.42-1.42" />
      </svg>
    );
  if (name === "search")
    return (
      <svg {...common}>
        <circle cx="11" cy="11" r="8" />
        <path d="m21 21-4.3-4.3" />
      </svg>
    );
  if (name === "folder")
    return (
      <svg {...common}>
        <path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z" />
      </svg>
    );
  return null;
}

function Toggle({
  on,
  onToggle,
  label,
}: {
  on: boolean;
  onToggle: () => void;
  label: string;
}) {
  return (
    <span className="flex items-center gap-1.5 shrink-0">
      <span className="text-[9px] font-mono tracking-wide text-muted">
        {label}
      </span>
      <button
        type="button"
        aria-pressed={on}
        aria-label={on ? "Trigger on" : "Trigger off"}
        onClick={onToggle}
        className={String.raw`relative h-4 w-7 rounded-full transition-colors ${
          on ? "bg-accent" : "bg-background/70 border border-border"
        }`}
      >
        <span
          className={String.raw`absolute top-0.5 size-3 rounded-full bg-white transition-all ${
            on ? "left-[14px]" : "left-0.5"
          }`}
        />
      </button>
    </span>
  );
}

interface MockTrigger {
  id: string;
  abbr: string;
  label: string;
  body: string;
}

const NAV_ITEMS = [
  { icon: "zap", label: "Triggers", active: true, badge: 4 as number | null },
  { icon: "hash", label: "Variables", active: false, badge: 2 as number | null },
  { icon: "package", label: "Packages", active: false, badge: null as number | null },
  { icon: "terminal", label: "Runner", active: false, badge: null as number | null },
  { icon: "settings", label: "Settings", active: false, badge: null as number | null },
];

const CATEGORIES: { name: string; triggers: MockTrigger[] }[] = [
  {
    name: "General",
    triggers: [
      { id: "sig", abbr: ";sig", label: "Email signature", body: "Best regards,\nJohn Doe" },
      { id: "addr", abbr: ";addr", label: "Home address", body: "123 Main St" },
    ],
  },
  {
    name: "Code",
    triggers: [
      { id: "fn", abbr: ";fn", label: "Arrow function", body: "const name = (args) => { body }" },
      { id: "cl", abbr: ";cl", label: "Console log", body: "console.log()" },
    ],
  },
];

export function AppMockup() {
  const [off, setOff] = React.useState<Record<string, boolean>>({ addr: true });
  const toggle = (id: string) =>
    setOff((prev) => ({ ...prev, [id]: !prev[id] }));

  return (
    <div className="mockup-window w-full max-w-2xl mx-auto">
      <div className="flex min-h-[280px]">
        <aside className="w-36 shrink-0 border-r border-border bg-background/30 hidden sm:flex flex-col">
          <div className="flex items-center gap-1.5 px-2.5 py-2 border-b border-border">
            {/* eslint-disable-next-line @next/next/no-img-element */}
            <img src="/logo.svg" alt="" width={14} height={14} className="size-3.5" />
            <span className="text-[10px] font-semibold tracking-tight text-foreground">trigr</span>
          </div>
          <nav className="flex-1 p-1.5 space-y-0.5">
            {NAV_ITEMS.map((item) => (
              <div
                key={item.label}
                className={String.raw`flex items-center gap-1.5 px-2 py-1 rounded-[4px] text-[11px] transition-colors ${
                  item.active
                    ? "bg-accent-muted text-accent font-medium"
                    : "text-secondary hover:text-foreground hover:bg-card/50"
                }`}
              >
                <span className="flex items-center justify-center shrink-0 text-current">
                  <SmallIcon name={item.icon} size={11} />
                </span>
                {item.label}
                {item.badge !== null && (
                  <span className="ml-auto text-[9px] text-muted bg-background/60 px-1 py-0.5 rounded-full border border-border">
                    {item.badge}
                  </span>
                )}
              </div>
            ))}
          </nav>
          <div className="px-1.5 pb-1.5 border-t border-border pt-1.5">
            <div className="text-[11px] text-secondary px-2 py-1 rounded-[4px] hover:text-foreground hover:bg-card/50 transition-colors cursor-pointer">
              Export
            </div>
            <div className="text-[11px] text-secondary px-2 py-1 rounded-[4px] hover:text-foreground hover:bg-card/50 transition-colors cursor-pointer">
              Import
            </div>
          </div>
        </aside>

        <div className="flex-1 min-w-0 p-3">
          <div className="flex items-center justify-between mb-2.5">
            <div className="flex flex-col">
              <h2 className="text-[12px] font-semibold text-foreground">Triggers</h2>
              <span className="text-[10px] text-muted">
                Manage your text expansion triggers
              </span>
            </div>
            <div className="h-7 px-2.5 rounded-[4px] bg-accent text-white text-[10px] font-medium flex items-center select-none">
              New Trigger
            </div>
          </div>

          <div className="flex items-center justify-between mb-2.5">
            <div className="relative">
              <span className="absolute left-2 top-1/2 -translate-y-1/2 text-muted">
                <SmallIcon name="search" size={10} />
              </span>
              <div className="w-32 h-7 rounded-[4px] bg-card border border-border text-[10px] text-muted pl-7 pr-2.5 flex items-center select-none">
                Search triggers...
              </div>
            </div>
          </div>

          <div className="space-y-2.5">
            {CATEGORIES.map((cat) => (
              <div key={cat.name}>
                <div className="flex items-center gap-1.5 px-0.5 pb-1">
                  <span className="text-muted">
                    <SmallIcon name="folder" size={10} />
                  </span>
                  <span className="text-[10px] font-semibold uppercase tracking-wider text-muted">
                    {cat.name}
                  </span>
                </div>
                <div className="space-y-1.5">
                  {cat.triggers.map((tr) => {
                    const isOn = !off[tr.id];
                    return (
                      <div
                        key={tr.id}
                        className={String.raw`rounded-[8px] border border-border bg-card/70 p-2 hover:border-accent/25 transition-all ${
                          isOn ? "" : "opacity-45"
                        }`}
                      >
                        <div className="flex items-center justify-between">
                          <span className="text-[11px] font-semibold font-mono text-accent bg-accent-muted px-1.5 py-0.5 rounded">
                            {tr.abbr}
                          </span>
                          <Toggle
                            on={isOn}
                            onToggle={() => toggle(tr.id)}
                            label={isOn ? "ON" : "OFF"}
                          />
                        </div>
                        <div className="text-[11px] text-foreground font-medium mt-1">
                          {tr.label}
                        </div>
                        <div className="text-[10px] text-muted font-mono mt-0.5 whitespace-pre-wrap break-words">
                          {tr.body}
                        </div>
                      </div>
                    );
                  })}
                </div>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}

export function PackagesMockup() {
  const pkgs = [
    {
      name: "Date & Time",
      desc: "Current date/time shortcuts and formatting",
      count: "42 triggers",
      version: "1.0.0",
      icon: (
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="text-amber-400">
          <rect x="3" y="4" width="18" height="18" rx="2" ry="2" />
          <line x1="16" y1="2" x2="16" y2="6" />
          <line x1="8" y1="2" x2="8" y2="6" />
          <line x1="3" y1="10" x2="21" y2="10" />
        </svg>
      ),
    },
    {
      name: "Code Snippets",
      desc: "Developer shortcuts for common code patterns",
      count: "95 triggers",
      version: "1.0.0",
      icon: (
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="text-sky-400">
          <polyline points="16 18 22 12 16 6" />
          <polyline points="8 6 2 12 8 18" />
        </svg>
      ),
    },
    {
      name: "Emojis",
      desc: "Type :emoji: anywhere to expand into unicode emojis",
      count: "320 triggers",
      version: "1.0.0",
      twemoji: "1f60a",
      icon: null as React.ReactNode,
    },
    {
      name: "Currency & Money",
      desc: "Currency symbols, amounts, and financial abbreviations",
      count: "68 triggers",
      version: "1.0.0",
      icon: (
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="text-green-400">
          <circle cx="12" cy="12" r="10" />
          <path d="M16 8h-6a2 2 0 1 0 0 4h4a2 2 0 1 1 0 4H8" />
          <path d="M12 6v2M12 16v2" />
        </svg>
      ),
    },
    {
      name: "Lorem Ipsum",
      desc: "Placeholder text and developer templates",
      count: "65 triggers",
      version: "1.0.0",
      icon: (
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="text-violet-400">
          <path d="M17 6.1H3" /><path d="M21 12.1H3" /><path d="M15.1 18H3" />
        </svg>
      ),
    },
    {
      name: "Symbols & Shortcuts",
      desc: "Arrows, math symbols, fractions, and abbreviations",
      count: "140 triggers",
      version: "1.0.0",
      icon: (
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="text-pink-400">
          <polyline points="4 7 4 4 20 4 20 7" />
          <line x1="9" y1="20" x2="15" y2="20" />
          <line x1="12" y1="4" x2="12" y2="20" />
        </svg>
      ),
    },
    {
      name: "Units & Measurements",
      desc: "Measurement units, conversions, and scientific notation",
      count: "120 triggers",
      version: "1.0.0",
      icon: (
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="text-cyan-400">
          <path d="M12 2L2 7l10 5 10-5-10-5z" /><path d="M2 17l10 5 10-5" /><path d="M2 12l10 5 10-5" />
        </svg>
      ),
    },
  ];

  return (
    <div className="mockup-window w-full max-w-2xl mx-auto">
      <aside className="flex items-center gap-2 p-3 border-b border-border bg-background/30">
        {/* eslint-disable-next-line @next/next/no-img-element */}
        <img src="/logo.svg" alt="" width={16} height={16} className="size-4" />
        <span className="text-xs font-semibold tracking-tight text-foreground">trigr</span>
        <span className="text-[11px] text-muted font-mono tracking-tight ml-auto">Package Browser</span>
      </aside>
      <div className="p-4">
        <div className="relative mb-3">
          <span className="absolute left-3 top-1/2 -translate-y-1/2 text-muted">
            <SmallIcon name="search" size={13} />
          </span>
          <div className="w-full h-8 rounded-lg bg-card border border-border text-xs text-muted pl-9 pr-3 flex items-center select-none">
            Search packages...
          </div>
        </div>
        <div className="grid grid-cols-2 gap-2.5">
          {pkgs.slice(0, 6).map((pkg) => (
            <div
              key={pkg.name}
              className="group rounded-xl border border-border bg-card/50 p-3.5 hover:border-accent/25 hover:bg-card transition-all duration-200"
            >
              <div className="flex items-start gap-2.5">
                <div className="size-8 rounded-lg bg-background/40 border border-border flex items-center justify-center shrink-0 overflow-hidden">
                  {pkg.twemoji ? (
                    // eslint-disable-next-line @next/next/no-img-element
                    <img src={TWEMOJI(pkg.twemoji)} alt="" width={20} height={20} className="size-5" loading="lazy" />
                  ) : (
                    pkg.icon
                  )}
                </div>
                <div className="flex-1 min-w-0">
                  <div className="flex items-center gap-1.5 mb-0.5">
                    <span className="text-sm font-medium truncate">{pkg.name}</span>
                    <span className="text-[9px] text-muted/50 font-mono border border-border px-1 rounded shrink-0">v{pkg.version}</span>
                  </div>
                  <p className="text-xs text-muted leading-relaxed line-clamp-2">{pkg.desc}</p>
                </div>
              </div>
              <div className="flex items-center justify-between mt-2.5">
                <span className="text-[10px] text-muted/60">{pkg.count}</span>
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="text-muted/40 group-hover:text-muted transition-colors">
                  <polyline points="9 18 15 12 9 6" />
                </svg>
              </div>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
