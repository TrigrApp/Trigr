"use client";

import { useState } from "react";
import {
  ArrowRight,
  BookOpen,
  ChevronLeft,
  Download,
  Hash,
  Package,
  Pencil,
  Play,
  Plus,
  Search,
  Settings,
  Terminal,
  Trash2,
  Upload,
  Wand,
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

// App palette, pixel-true to the client: window #181818 with #2a2a2a borders
// and 10px radii, cards #1a1a1a that brighten to #252525 on hover, sidebar
// rail #151515, tertiary #1e1e1e, code card #1f1f26, text #f5f5f5, secondary
// #a0a0a0, muted #666666, accent #8b5cf6 with a #a78bfa tilt. Trill token
// colors from desktop/src/docs.rs: keywords and builtins both violet
// #a78bfa, strings warm green #7ee787, numbers cyan #79c0ff, punctuation
// #9a9aa5.
const C = {
  app: "#181818",
  rail: "#151515",
  titlebar: "#131313",
  border: "#2a2a2a",
  card: "#1a1a1a",
  cardHover: "#252525",
  tertiary: "#1e1e1e",
  input: "#181818",
  code: "#1f1f26",
  accent: "#8b5cf6",
  accentSoft: "#a78bfa",
  text: "#f5f5f5",
  text2: "#a0a0a0",
  muted: "#666666",
  danger: "#ef4444",
};

// 38x22 pill with a 16px knob in the on/off position (widgets.rs `toggle`).
// The knob snaps between states on purpose — no transition means nothing
// animates and nothing shifts.
function Toggle({ on }: { on: boolean }) {
  return (
    <span
      aria-hidden="true"
      className={`relative h-[22px] w-[38px] shrink-0 rounded-full border ${
        on ? "border-[#8b5cf6] bg-[#8b5cf6]" : "border-[#2a2a2a] bg-[#1e1e1e]"
      }`}
    >
      <span
        className={`absolute top-1/2 size-4 -translate-y-1/2 rounded-full ${
          on ? "left-[18px] bg-white" : "left-[2px] bg-[#666666]"
        }`}
      />
    </span>
  );
}

// The window is one app shell with three panels reachable from the sidebar.
// Nav items without a view are honest decoration: they exist in the real
// client but this mockup stops at Triggers, the Runner and Settings.
type View = "triggers" | "runner" | "settings";

const NAV_ITEMS: { icon: typeof Zap; label: string; view?: View; badge?: number }[] = [
  { icon: Zap, label: "Triggers", view: "triggers" },
  { icon: Hash, label: "Variables" },
  { icon: Package, label: "Packages" },
  { icon: Wand, label: "Rules", badge: 4 },
  { icon: Terminal, label: "Runner", view: "runner" },
  { icon: BookOpen, label: "Docs" },
  { icon: Settings, label: "Settings", view: "settings" },
];

function LogoTile({ size = 22 }: { size?: number }) {
  return (
    // eslint-disable-next-line @next/next/no-img-element
    <img
      src="/logo.svg"
      alt=""
      width={size}
      height={size}
      className="shrink-0 rounded-[6px]"
      style={{ width: size, height: size }}
    />
  );
}

// Title strip: the window title "Trigr" centered, window control dots top
// right, like the client's title bar area.
function TitleBar() {
  return (
    <div
      className="relative flex h-9 items-center border-b px-3"
      style={{ borderColor: C.border, background: C.titlebar }}
    >
      <span className="pointer-events-none absolute inset-0 flex items-center justify-center text-xs font-medium tracking-tight text-[#a0a0a0]">
        Trigr
      </span>
      <span className="ml-auto flex items-center gap-1.5">
        <span className="size-2 rounded-full bg-[#4a4a52]" />
        <span className="size-2 rounded-full bg-[#4a4a52]" />
        <span className="size-2 rounded-full bg-[#4a4a52]" />
      </span>
    </div>
  );
}

// Sidebar rows: views are real buttons wired to the panel switch; everything
// else keeps the exact same look but no click affordance.
function NavRow({
  item,
  active,
  onSelect,
}: {
  item: (typeof NAV_ITEMS)[number];
  active: boolean;
  onSelect: (view: View) => void;
}) {
  const Icon = item.icon;
  const inactive = item.view
    ? "cursor-pointer text-[#a0a0a0] hover:bg-[#1e1e1e] hover:text-[#f5f5f5]"
    : "cursor-default text-[#a0a0a0] hover:bg-[#1e1e1e]";
  const className = `relative rounded-[6px] px-[10px] py-[7px] text-left transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-[#8b5cf6]/70 ${
    active ? "bg-[#8b5cf6]/15 text-[#f5f5f5]" : inactive
  }`;

  const content = (
    <>
      {active && (
        <span className="absolute left-0 top-1/2 h-[14px] w-[2.5px] -translate-y-1/2 rounded-full bg-[#8b5cf6]" />
      )}
      <span className="flex w-4 shrink-0 justify-center">
        <Icon size={15} className={active ? "text-[#8b5cf6]" : "text-[#666666]"} />
      </span>
      <span className="min-w-0 flex-1 truncate text-sm">{item.label}</span>
      {item.badge !== undefined && (
        <span
          className="shrink-0 rounded-[12px] px-1.5 py-px text-[10px] leading-4"
          style={{ background: C.tertiary, color: C.muted }}
        >
          {item.badge}
        </span>
      )}
    </>
  );

  if (item.view) {
    return (
      <button
        type="button"
        aria-label={`Open the ${item.label} view`}
        aria-current={active ? "true" : undefined}
        onClick={() => onSelect(item.view as View)}
        className={`flex w-full cursor-pointer items-center gap-3 ${className}`}
      >
        {content}
      </button>
    );
  }
  return <span className={`flex items-center gap-3 ${className}`}>{content}</span>;
}

// Expanded sidebar: 220px panel, logo tile and collapse chevron on top, nav
// list, Export/Import footer, straight from the client's sidebar. Hidden
// below sm where the RailNav takes over.
function Sidebar({
  active,
  onSelect,
}: {
  active: View;
  onSelect: (view: View) => void;
}) {
  return (
    <aside
      className="hidden w-[220px] shrink-0 flex-col border-r sm:flex"
      style={{ borderColor: C.border, background: C.rail }}
    >
      <div className="flex items-center justify-between gap-2 px-3 pb-2 pt-3.5">
        <LogoTile />
        <span className="flex h-[26px] w-[26px] cursor-default items-center justify-center rounded-[6px] text-[#666666] transition-colors hover:bg-[#1e1e1e]">
          <ChevronLeft size={14} />
        </span>
      </div>

      <nav className="mt-1 flex-1 space-y-0.5 px-2" aria-label="App views">
        {NAV_ITEMS.map((item) => (
          <NavRow
            key={item.label}
            item={item}
            active={item.view === active}
            onSelect={onSelect}
          />
        ))}
      </nav>

      <div className="mt-auto space-y-0.5 px-2 pb-3">
        <div className="flex cursor-default items-center gap-2.5 rounded-[6px] px-[10px] py-1.5 text-sm text-[#a0a0a0] transition-colors hover:bg-[#1e1e1e]">
          <Download size={14} className="shrink-0" />
          Export
        </div>
        <div className="flex cursor-default items-center gap-2.5 rounded-[6px] px-[10px] py-1.5 text-sm text-[#a0a0a0] transition-colors hover:bg-[#1e1e1e]">
          <Upload size={14} className="shrink-0" />
          Import
        </div>
      </div>
    </aside>
  );
}

// Collapsed rail, the client's 64px sidebar, shown below sm: the same nav
// as icon-only buttons, so the window stays navigable on a phone.
function RailNav({
  active,
  onSelect,
}: {
  active: View;
  onSelect: (view: View) => void;
}) {
  return (
    <aside
      className="flex w-16 shrink-0 flex-col items-center border-r py-3 sm:hidden"
      style={{ borderColor: C.border, background: C.rail }}
      aria-label="App views"
    >
      <LogoTile size={24} />
      <div className="mt-3 flex flex-1 flex-col items-center gap-1">
        {NAV_ITEMS.map((item) => {
          const Icon = item.icon;
          const activeItem = item.view === active;
          const base = `flex h-8 w-8 items-center justify-center rounded-[6px] transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-[#8b5cf6]/70 ${
            activeItem
              ? "bg-[#8b5cf6]/15"
              : item.view
                ? "cursor-pointer hover:bg-[#1e1e1e]"
                : "cursor-default hover:bg-[#1e1e1e]"
          }`;
          const iconEl = (
            <Icon size={15} className={activeItem ? "text-[#8b5cf6]" : "text-[#666666]"} />
          );
          return item.view ? (
            <button
              key={item.label}
              type="button"
              aria-label={`Open the ${item.label} view`}
              aria-current={activeItem ? "true" : undefined}
              onClick={() => onSelect(item.view as View)}
              className={base}
            >
              {iconEl}
            </button>
          ) : (
            <span key={item.label} className={base}>
              {iconEl}
            </span>
          );
        })}
      </div>
    </aside>
  );
}

interface MockTrigger {
  id: string;
  text: string;
  mode: "text" | "args";
  category: string;
  description: string;
  preview: string;
  on: boolean;
}

// Sample cards stand in for the live list. Card anatomy mirrors the client:
// a violet mono pill for the trigger text, expand mode + ender + category
// chips, a one-line description, and a small expand preview in mono text.
// The mode chip always shows; category and ender chips drop below sm so a
// card still fits next to the 64px rail at 360px viewport width.
const TRIGGERS: MockTrigger[] = [
  {
    id: "e-home",
    text: "e.home",
    mode: "text",
    category: "Email",
    description: "Personal email for forms and sign-offs",
    preview: "rubiksking124@gmail.com",
    on: true,
  },
  {
    id: "thanks",
    text: ";thanks",
    mode: "args",
    category: "Snippets",
    description: "Says thanks with a name, shaped by a line of Trill",
    preview: "Thanks, PANCAKE. That saved me real time.",
    on: true,
  },
  {
    id: "date",
    text: ";date",
    mode: "text",
    category: "Snippets",
    description: "Today's date in long form",
    preview: "Tuesday, December 15, 2026",
    on: true,
  },
  {
    id: "addr",
    text: ";addr",
    mode: "text",
    category: "Snippets",
    description: "Street address for the day's errands",
    preview: "128 Maple Street, Apt 4B",
    on: false,
  },
];

function Chip({
  children,
  accent,
  className = "",
}: {
  children: React.ReactNode;
  accent?: boolean;
  className?: string;
}) {
  return (
    <span
      className={`shrink-0 rounded-[6px] px-1.5 py-px font-mono text-[10px] leading-4 ${
        accent ? "bg-[#8b5cf6]/15 text-[#a78bfa]" : "bg-[#1e1e1e] text-[#666666]"
      } ${className}`}
    >
      {children}
    </span>
  );
}

function TriggerCard({ t }: { t: MockTrigger }) {
  return (
    <div
      className="rounded-[10px] border px-3 py-2.5 transition-colors hover:bg-[#252525]"
      style={{
        borderColor: C.border,
        background: C.card,
        opacity: t.on ? 1 : 0.55,
      }}
    >
      <div className="flex items-center gap-1.5">
        <span className="min-w-0 max-w-[220px] truncate rounded-[12px] bg-[#8b5cf6]/15 px-2 py-0.5 font-mono text-[12.5px] text-[#a78bfa]">
          {t.text}
        </span>
        <Chip accent={t.mode === "args"}>{t.mode}</Chip>
        <Chip className="hidden sm:inline-flex">!</Chip>
        <Chip className="hidden sm:inline-flex">{t.category}</Chip>
        <span className="flex-1" />
        <Toggle on={t.on} />
        <span className="flex size-7 shrink-0 items-center justify-center rounded-[6px] bg-[#252525] text-[#a0a0a0]">
          <Pencil size={13} />
        </span>
        <span
          className="flex size-7 shrink-0 items-center justify-center rounded-[6px] bg-[#3a2020]"
          style={{ color: C.danger }}
        >
          <Trash2 size={13} />
        </span>
      </div>
      <div className="mt-1.5 flex min-w-0 items-center gap-1.5">
        <ArrowRight size={11} className="shrink-0 text-[#666666]" />
        <span className="min-w-0 flex-1 truncate text-[12.5px] text-[#a0a0a0]">
          {t.description}
        </span>
      </div>
      <div
        className="mt-1.5 flex min-w-0 items-center gap-2 rounded-[6px] border px-2 py-1 font-mono text-[11px] text-[#e6e6eb]"
        style={{ borderColor: C.border, background: C.input }}
      >
        <span className="shrink-0 text-[9px] uppercase tracking-widest text-[#666666]">
          expands to
        </span>
        <span className="min-w-0 flex-1 truncate">{t.preview}</span>
      </div>
    </div>
  );
}

// Trill tokens for the Runner card, colored the way the client highlights
// code: keyword and builtin calls violet, strings warm green, numbers cyan,
// punctuation #9a9aa5, plain text #e6e6eb.
function K({ children }: { children: React.ReactNode }) {
  return <span style={{ color: "#a78bfa" }}>{children}</span>;
}
function S({ children }: { children: React.ReactNode }) {
  return <span style={{ color: "#7ee787" }}>{children}</span>;
}
function N({ children }: { children: React.ReactNode }) {
  return <span style={{ color: "#79c0ff" }}>{children}</span>;
}
function P({ children }: { children: React.ReactNode }) {
  return <span style={{ color: "#9a9aa5" }}>{children}</span>;
}

// Runner view: header with Run and Docs, the syntax-highlighted code input
// card (#1f1f26, Consolas-style mono), and the output card below. The code
// card scrolls horizontally on its own so a narrow phone never pushes the
// page sideways.
function RunnerPanel() {
  return (
    <div className="min-w-0 p-4">
      <div className="mb-3 flex items-start justify-between gap-3">
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <Terminal size={15} className="shrink-0 text-[#8b5cf6]" />
            <h3 className="truncate text-[15px] font-medium text-[#f5f5f5]">Runner</h3>
          </div>
          <p className="mt-px text-xs text-[#a0a0a0]">
            Test and experiment with Trill expressions in real time
          </p>
        </div>
        <div className="flex shrink-0 items-center gap-1.5">
          <span className="flex cursor-pointer items-center gap-1 rounded-[10px] bg-[#8b5cf6] px-2.5 py-1.5 text-[12px] text-white transition-colors hover:bg-[#a78bfa]">
            <Play size={11} />
            Run
          </span>
          <span
            className="flex cursor-pointer items-center gap-1 rounded-[10px] border px-2.5 py-1.5 text-[12px] text-[#a0a0a0] transition-colors hover:bg-[#1e1e1e]"
            style={{ borderColor: C.border }}
          >
            <BookOpen size={11} />
            Docs
          </span>
        </div>
      </div>

      <div
        className="overflow-x-auto rounded-[10px] border px-3 py-2 font-mono text-[10.5px] leading-[1.8]"
        style={{ borderColor: C.border, background: C.code }}
      >
        <div className="whitespace-pre text-[#e6e6eb]">
          <K>let</K> tag <P>=</P> <K>upper</K>
          <P>(</P>args<P>[</P>
          <N>0</N>
          <P>]);</P>
        </div>
        <div className="whitespace-pre text-[#e6e6eb]">
          <K>match</K> tag <P>{"{"}</P>
        </div>
        <div className="whitespace-pre text-[#e6e6eb]">
          {"  "}
          <S>&quot;BUG&quot;</S> <P>=&gt;</P> <K>join_list</K>
          <P>([</P>
          <S>&quot;fix&quot;</S>
          <P>,</P> <S>&quot;now&quot;</S>
          <P>],</P> <S>&quot;-&quot;</S>
          <P>),</P>
        </div>
        <div className="whitespace-pre text-[#e6e6eb]">
          {"  "}
          <P>_</P> <P>=&gt;</P> <S>&quot;clean&quot;</S>
          <P>,</P>
        </div>
        <div className="whitespace-pre text-[#e6e6eb]">
          <P>{"}"}</P>
          <span className="ml-0.5 inline-block h-[12px] w-[2px] translate-y-[2px] bg-[#8b5cf6]" />
        </div>
      </div>

      <div
        className="mt-3 rounded-[10px] border p-3 font-mono text-[11px] leading-[1.75]"
        style={{ borderColor: C.border, background: C.card }}
      >
        <p className="mb-1.5 text-[9px] uppercase tracking-widest text-[#666666]">output</p>
        <p style={{ color: "#7ee787" }}>fix-now</p>
      </div>
    </div>
  );
}

function TriggersPanel() {
  return (
    <div className="min-w-0 p-4">
      <div className="mb-3 flex items-start justify-between gap-3">
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <Zap size={15} className="shrink-0 text-[#8b5cf6]" />
            <h3 className="truncate text-[15px] font-medium text-[#f5f5f5]">Triggers</h3>
          </div>
          <p className="mt-px text-xs text-[#a0a0a0]">
            Manage your text expansion triggers
          </p>
        </div>
        <span className="flex shrink-0 cursor-pointer items-center gap-1.5 rounded-[10px] bg-[#8b5cf6] px-3 py-1.5 text-[12.5px] text-white transition-colors hover:bg-[#a78bfa]">
          New Trigger
          <Plus size={13} />
        </span>
      </div>

      <div
        className="mb-3 flex h-9 w-full cursor-default select-none items-center gap-2 rounded-[10px] border px-3 text-[12.5px]"
        style={{ borderColor: C.border, background: C.input, color: C.muted }}
      >
        <Search size={13} className="shrink-0" />
        <span className="truncate">Search triggers...</span>
      </div>

      <div className="space-y-1.5">
        {TRIGGERS.map((t) => (
          <TriggerCard key={t.id} t={t} />
        ))}
      </div>
    </div>
  );
}

// Settings-lite: a small static panel so a third sidebar stop exists without
// dragging in the real settings screen.
const SETTINGS_ROWS = [
  {
    id: "autostart",
    label: "Start with Windows",
    desc: "Trigr sits in the tray from the moment you log in.",
    on: true,
  },
  {
    id: "stats",
    label: "Usage stats",
    desc: "Counts every expansion, so the list can be sorted by what earns its keep.",
    on: true,
  },
  {
    id: "sound",
    label: "A tick on expansion",
    desc: "A soft sound when a trigger fires. Off by default, easy to tire of.",
    on: false,
  },
];

function SettingsPanel() {
  return (
    <div className="min-w-0 p-4">
      <div className="mb-3">
        <div className="flex items-center gap-2">
          <Settings size={15} className="shrink-0 text-[#8b5cf6]" />
          <h3 className="text-[15px] font-medium text-[#f5f5f5]">Settings</h3>
        </div>
        <p className="mt-px text-xs text-[#a0a0a0]">
          The small stuff: startup, stats and sounds
        </p>
      </div>

      <div className="space-y-1.5">
        {SETTINGS_ROWS.map((row) => (
          <div
            key={row.id}
            className="flex items-center justify-between gap-3 rounded-[10px] border px-3 py-2.5"
            style={{ borderColor: C.border, background: C.card }}
          >
            <div className="min-w-0">
              <p className="truncate text-[13px] text-[#f5f5f5]">{row.label}</p>
              <p className="mt-px text-[11px] leading-snug text-[#a0a0a0]">{row.desc}</p>
            </div>
            <Toggle on={row.on} />
          </div>
        ))}
      </div>
    </div>
  );
}

// The whole app window, wired up: expanded sidebar from sm up, 64px icon
// rail below sm, and all three panels stacked in one grid cell. Inactive
// panels hide with opacity + translate only (150ms) — the grid keeps the
// height of the tallest panel, so switching views never resizes anything.
export function AppMockup() {
  const [view, setView] = useState<View>("triggers");
  const panes: { view: View; panel: React.ReactNode }[] = [
    { view: "triggers", panel: <TriggersPanel /> },
    { view: "runner", panel: <RunnerPanel /> },
    { view: "settings", panel: <SettingsPanel /> },
  ];

  return (
    <div
      className="mockup-window w-full text-left"
      style={{ background: C.app, borderColor: C.border, borderRadius: 10 }}
    >
      <TitleBar />
      <div className="flex">
        <Sidebar active={view} onSelect={setView} />
        <RailNav active={view} onSelect={setView} />
        <div className="min-w-0 flex-1">
          <div className="grid">
            {panes.map((pane) => {
              const active = pane.view === view;
              return (
                <div
                  key={pane.view}
                  className={`col-start-1 row-start-1 flex min-w-0 flex-col justify-center transition-[opacity,transform] duration-150 ease-out ${
                    active
                      ? "opacity-100 translate-x-0"
                      : "pointer-events-none opacity-0 translate-x-3"
                  }`}
                  aria-hidden={!active}
                  inert={!active}
                >
                  {pane.panel}
                </div>
              );
            })}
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
        <LogoTile size={16} />
        <span className="text-xs font-semibold tracking-tight text-foreground">Trigr</span>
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
              className="group rounded-xl border border-border bg-card/50 p-3.5 hover:border-accent/25 hover:bg-card transition-colors duration-200"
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
