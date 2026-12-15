"use client";

import React from "react";
import {
  ArrowRight,
  BookOpen,
  ChevronLeft,
  ChevronRight,
  Download,
  Hash,
  Package,
  Pencil,
  Plus,
  Search,
  Settings,
  Terminal,
  Trash2,
  Upload,
  Zap,
} from "lucide-react";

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
  if (name === "search")
    return (
      <svg {...common}>
        <circle cx="11" cy="11" r="8" />
        <path d="m21 21-4.3-4.3" />
      </svg>
    );
  return null;
}

type IconComponent = React.ComponentType<{
  size?: number | string;
  className?: string;
}>;

// 38x22 pill with a sliding 16px knob (widgets.rs `toggle`): violet track +
// white knob when on, #1e1e1e track + dim knob when off.
function Toggle({ on, onToggle }: { on: boolean; onToggle: () => void }) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={on}
      aria-label={on ? "Trigger enabled" : "Trigger disabled"}
      onClick={onToggle}
      className={String.raw`relative h-[22px] w-[38px] shrink-0 cursor-pointer rounded-full border transition-colors ${
        on ? "border-[#8b5cf6] bg-[#8b5cf6]" : "border-[#2a2a2a] bg-[#1e1e1e]"
      }`}
    >
      <span
        className={String.raw`absolute top-1/2 size-4 -translate-y-1/2 rounded-full transition-all duration-200 ${
          on ? "left-[18px] bg-white" : "left-[2px] bg-[#6e6e78]"
        }`}
      />
    </button>
  );
}

// App palette (desktop/src/widgets.rs + brand tokens): window #17171c, panel
// #1a1a1a, cards #1f1f26, border #2a2a2a, input #181818, accent #8b5cf6,
// text #e6e6eb, muted #9a9aa5, dim #6e6e78, tertiary #1e1e1e.

interface MockTrigger {
  id: string;
  abbr: string;
  replacement: string;
  on: boolean;
}

// Nav order from desktop/src/app.rs render_sidebar: Triggers, Global
// Variables, Trill, Script Runner, Packages, Settings. Triggers and Global
// Variables both carry a count badge.
const NAV_ITEMS: { icon: IconComponent; label: string; active?: boolean; badge?: number }[] = [
  { icon: Zap, label: "Triggers", active: true, badge: 11 },
  { icon: Hash, label: "Global Variables", badge: 3 },
  { icon: BookOpen, label: "Trill" },
  { icon: Terminal, label: "Script Runner" },
  { icon: Package, label: "Packages" },
  { icon: Settings, label: "Settings" },
];

const GROUPS: { name: string; open: boolean; triggers: MockTrigger[] }[] = [
  {
    name: "Email",
    open: true,
    triggers: [
      { id: "e-home", abbr: "e.home", replacement: "rubiksking124@gmail.com", on: true },
      {
        id: "e-school",
        abbr: "e.school",
        replacement: "R. King - Northside University - registrar@northside.edu",
        on: false,
      },
      { id: "i-number", abbr: "i.number", replacement: "+1 (555) 014-2298", on: true },
    ],
  },
  {
    name: "Snippets",
    open: false,
    triggers: [
      { id: "t-date", abbr: ";date", replacement: "2026-12-14", on: true },
      { id: "t-addr", abbr: ";addr", replacement: "128 Maple Street, Apt 4B", on: true },
      { id: "t-sig", abbr: ";sig", replacement: "Best regards, R. King", on: true },
      { id: "t-phone", abbr: ";phone", replacement: "+1 (555) 226-0114", on: true },
      { id: "t-link", abbr: ";link", replacement: "https://trigr.app/docs", on: true },
      { id: "t-name", abbr: ";name", replacement: "Rubik King", on: true },
      { id: "t-mail", abbr: ";mail", replacement: "hello@trigr.app", on: true },
      { id: "t-lat", abbr: ";lat", replacement: "40.7128 N, 74.0060 W", on: true },
    ],
  },
];

export function AppMockup() {
  const [open, setOpen] = React.useState<Record<string, boolean>>(() =>
    Object.fromEntries(GROUPS.map((g) => [g.name, g.open])),
  );
  const [off, setOff] = React.useState<Record<string, boolean>>(() =>
    Object.fromEntries(
      GROUPS.flatMap((g) => g.triggers.filter((t) => !t.on).map((t) => [t.id, true])),
    ),
  );
  const toggleGroup = (name: string) =>
    setOpen((prev) => ({ ...prev, [name]: !prev[name] }));
  const toggleTrigger = (id: string) =>
    setOff((prev) => ({ ...prev, [id]: !prev[id] }));

  return (
    <div
      className="mockup-window w-full max-w-2xl mx-auto"
      style={{ background: "#17171c", borderColor: "#2a2a2a" }}
    >
      {/* Slim title strip: logo mark 18px + lowercase wordmark */}
      <div className="flex h-[34px] items-center gap-2 border-b border-[#2a2a2a] bg-[#131318] px-3">
        {/* eslint-disable-next-line @next/next/no-img-element */}
        <img src="/logo.svg" alt="" width={18} height={18} className="size-[18px] shrink-0" />
        <span className="text-xs font-medium tracking-tight text-[#e6e6eb]">trigr</span>
      </div>

      <div className="flex min-h-[360px]">
        {/* Sidebar: 220px, panel bg slightly darker than content */}
        <aside className="hidden w-[220px] shrink-0 flex-col border-r border-[#2a2a2a] bg-[#1a1a1a] sm:flex">
          {/* Header row: logo + wordmark left, collapse chevron right (app.rs sidebar header) */}
          <div className="flex items-center justify-between gap-2 px-3 pb-2.5 pt-3.5">
            <div className="flex min-w-0 items-center gap-2">
              {/* eslint-disable-next-line @next/next/no-img-element */}
              <img src="/logo.svg" alt="" width={26} height={26} className="size-[26px] shrink-0" />
              <span className="text-[15px] font-medium tracking-tight text-[#e6e6eb]">trigr</span>
            </div>
            <span className="flex h-[26px] w-[26px] shrink-0 cursor-pointer items-center justify-center rounded-[6px] text-[#6e6e78] transition-colors hover:bg-[#1e1e1e] hover:text-[#9a9aa5]">
              <ChevronLeft size={14} />
            </span>
          </div>

          <nav className="mt-1.5 flex-1 space-y-0.5 px-2">
            {NAV_ITEMS.map((item) => (
              <div
                key={item.label}
                className={
                  item.active
                    ? "relative flex cursor-pointer items-center gap-3 rounded-[6px] bg-[#8b5cf6]/15 px-[11px] py-[9px] text-sm text-[#e6e6eb]"
                    : "flex cursor-pointer items-center gap-3 rounded-[6px] px-[11px] py-[9px] text-sm text-[#9a9aa5] transition-colors hover:bg-[#1e1e1e] hover:text-[#e6e6eb]"
                }
              >
                {item.active && (
                  <span className="absolute left-0 top-1/2 h-[14px] w-[2.5px] -translate-y-1/2 rounded-full bg-[#8b5cf6]" />
                )}
                <span className="flex w-4 shrink-0 justify-center">
                  <item.icon
                    size={16}
                    className={item.active ? "text-[#8b5cf6]" : "text-[#6e6e78]"}
                  />
                </span>
                <span className="min-w-0 flex-1 truncate">{item.label}</span>
                {item.badge !== undefined && (
                  <span
                    className={
                      item.active
                        ? "shrink-0 rounded-[12px] bg-[#8b5cf6]/30 px-1.5 py-px text-xs text-[#a78bfa]"
                        : "shrink-0 rounded-[12px] bg-[#1e1e1e] px-1.5 py-px text-xs text-[#6e6e78]"
                    }
                  >
                    {item.badge}
                  </span>
                )}
              </div>
            ))}
          </nav>

          {/* Footer: Export/Import entries like app.rs render_sidebar_footer */}
          <div className="mt-auto space-y-0.5 px-2 pb-3">
            <div className="flex cursor-pointer items-center gap-2.5 rounded-[6px] px-[11px] py-2 text-sm text-[#9a9aa5] transition-colors hover:bg-[#1e1e1e]">
              <Download size={14} className="shrink-0" />
              Export
            </div>
            <div className="flex cursor-pointer items-center gap-2.5 rounded-[6px] px-[11px] py-2 text-sm text-[#9a9aa5] transition-colors hover:bg-[#1e1e1e]">
              <Upload size={14} className="shrink-0" />
              Import
            </div>
          </div>
        </aside>

        {/* Main content: triggers view */}
        <div className="min-w-0 flex-1 p-5">
          {/* View header: icon + title + subtitle, actions right */}
          <div className="mb-4 flex items-start justify-between">
            <div className="min-w-0 flex-1">
              <div className="flex items-center gap-2.5">
                <Zap size={18} className="shrink-0 text-[#8b5cf6]" />
                <h3 className="truncate text-xl text-[#e6e6eb]">Triggers</h3>
              </div>
              <p className="mt-[2px] text-sm text-[#9a9aa5]">
                Manage your text expansion triggers
              </p>
            </div>
            <button
              type="button"
              className="ml-4 flex shrink-0 cursor-pointer items-center gap-[7px] rounded-[10px] bg-[#8b5cf6] px-[17px] py-2 text-sm text-white transition-colors hover:bg-[#a885f8]"
            >
              New Trigger
              <Plus size={14} />
            </button>
          </div>

          {/* Search input: #181818 shell, radius 10, magnifier left */}
          <div className="mb-3.5">
            <div className="flex h-10 w-full select-none items-center gap-2 rounded-[10px] border border-[#2a2a2a] bg-[#181818] px-3.5 text-sm text-[#6e6e78]">
              <Search size={14} className="shrink-0" />
              <span className="truncate">Search triggers...</span>
            </div>
          </div>

          {/* Collapsible category groups */}
          <div className="space-y-2">
            {GROUPS.map((g) => (
              <div key={g.name}>
                <button
                  type="button"
                  onClick={() => toggleGroup(g.name)}
                  className="flex cursor-pointer items-center gap-2 rounded px-1 py-1.5 text-sm text-[#9a9aa5] transition-colors hover:text-[#e6e6eb]"
                  aria-expanded={open[g.name]}
                >
                  <ChevronRight
                    size={14}
                    className={
                      "shrink-0 text-[#6e6e78] transition-transform duration-200 " +
                      (open[g.name] ? "rotate-90" : "")
                    }
                  />
                  <span>{g.name}</span>
                  <span className="shrink-0 rounded-[12px] bg-[#1e1e1e] px-1.5 py-px text-xs text-[#6e6e78]">
                    {g.triggers.length}
                  </span>
                </button>

                {open[g.name] && (
                  <div className="mt-2 space-y-2">
                    {g.triggers.map((t) => {
                      const on = !off[t.id];
                      return (
                        <div
                          key={t.id}
                          className={
                            "rounded-[14px] border border-[#2a2a2a] bg-[#1a1a1a] px-3 py-2.5 transition-colors hover:bg-[#252525] " +
                            (on ? "" : "opacity-45")
                          }
                        >
                          <div className="flex items-center gap-2">
                            <span className="min-w-0 max-w-[260px] truncate rounded-[12px] bg-[#8b5cf6]/15 px-[7px] py-[2px] font-mono text-[13px] text-[#8b5cf6]">
                              {t.abbr}
                            </span>
                            <span className="flex-1" />
                            <Toggle on={on} onToggle={() => toggleTrigger(t.id)} />
                            <span className="flex size-7 shrink-0 items-center justify-center rounded-[6px] bg-[#252525] text-[#9a9aa5]">
                              <Pencil size={14} />
                            </span>
                            <span className="flex size-7 shrink-0 items-center justify-center rounded-[6px] bg-[#3a2020] text-[#ef4444]">
                              <Trash2 size={14} />
                            </span>
                          </div>
                          <div className="mt-1.5 flex items-center gap-1.5">
                            <ArrowRight size={12} className="shrink-0 text-[#6e6e78]" />
                            <span className="min-w-0 flex-1 truncate text-sm text-[#9a9aa5]">
                              {t.replacement}
                            </span>
                            <span className="shrink-0 text-[10px] text-[#6e6e78]">{g.name}</span>
                          </div>
                        </div>
                      );
                    })}
                  </div>
                )}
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
