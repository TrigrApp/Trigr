import type { Metadata } from "next";
import Link from "next/link";
import {
  ArrowRight,
  BarChart3,
  BellOff,
  BookOpen,
  Braces,
  ChevronRight,
  Code2,
  Command,
  CornerDownRight,
  Cpu,
  Gamepad2,
  Image as ImageIcon,
  Keyboard,
  Link2,
  Monitor,
  Package,
  ShieldCheck,
  Terminal,
  Wand2,
  Zap,
} from "lucide-react";
import { ScrollReveal } from "@/components/ScrollReveal";
import { AppMockup, PackagesMockup } from "@/components/ClientMockup";
import { DownloadButton } from "@/components/DownloadButton";
import { TypingDemo } from "@/components/TypingDemo";
import updates from "@/public/updates.json";

const whatsNew = [
  {
    icon: Zap,
    tag: "shipped in 0.2.0",
    title: "The native client",
    description:
      "The webview app is gone. 0.2 is a GPUI client in Rust: one small exe, no Node, no browser engine anywhere in it.",
  },
  {
    icon: Command,
    tag: "new",
    title: "Quick-pick launcher",
    description:
      "A global hotkey opens a fuzzy picker over the whole trigger list. A few letters, Enter, expanded.",
  },
  {
    icon: Wand2,
    tag: "new",
    title: "Rules",
    description:
      "Call a rule after a message and every link inside it gets rewritten. x.com turns into fixup.com.",
  },
  {
    icon: BellOff,
    tag: "new",
    title: "Per-app quiet rules",
    description:
      "Some apps should never rewrite your typing. One quiet rule and Trigr leaves them alone.",
  },
  {
    icon: BarChart3,
    tag: "new",
    title: "Usage stats",
    description:
      "Every expansion counts as one, so you can see which triggers earn their keep.",
  },
  {
    icon: CornerDownRight,
    tag: "new",
    title: "Tab-stop placeholders",
    description:
      "Snippets can leave blanks behind. After the expansion, Tab walks you through them.",
  },
  {
    icon: ImageIcon,
    tag: "new",
    title: "Image snippets",
    description:
      "Triggers can expand into images as well as text.",
  },
  {
    icon: Gamepad2,
    tag: "new",
    title: "Trainer mode",
    description:
      "A game mode that drills your triggers until your fingers know them cold.",
  },
  {
    icon: Link2,
    tag: "new",
    title: "Packages from a URL",
    description:
      "Paste a package URL and the whole collection installs into your list.",
  },
];

const features = [
  {
    icon: Cpu,
    title: "Native to Windows",
    description:
      "One GPUI app in Rust, about 18 MB on disk, zero webview. It starts in your tray and stays out of the way.",
  },
  {
    icon: Keyboard,
    title: "Expands where you type",
    description:
      "A system-wide keyboard hook watches for trigger ends and swaps in the real text, in editors, browsers and chats alike.",
  },
  {
    icon: Braces,
    title: "Arguments, captured live",
    description:
      "Args-mode triggers collect what comes after the trigger and feed it straight into the replacement.",
  },
  {
    icon: Code2,
    title: "Trill for the tricky parts",
    description:
      "Dates, conditionals, joins and picks go inside {{...}}. The replacement can compute itself.",
  },
  {
    icon: Package,
    title: "Packages with categories",
    description:
      "Collections install in one click and stay sorted by category. Global variables are shared across every trigger.",
  },
  {
    icon: Terminal,
    title: "Runner shows its work",
    description:
      "Paste a Trill expression in the Runner and watch the live output while you edit it.",
  },
];

const facts = [
  {
    icon: BookOpen,
    title: "Docs built in",
    description:
      "Every view carries a short guide, and the full Trill reference reads inside the app.",
  },
  {
    icon: ShieldCheck,
    title: "Signed releases",
    description:
      "Every release is minisign-signed, and the in-app updater checks the signature before installing anything.",
  },
  {
    icon: Monitor,
    title: "Windows first",
    description:
      "Windows 10 and up. Free, and open source on GitHub.",
  },
];

const faqs = [
  {
    q: "Is Trigr free?",
    a: "Yes. The app costs nothing and the source is public on GitHub under TrigrApp/Trigr.",
  },
  {
    q: "Where does my typing go?",
    a: "Nowhere. Matching and expansion run locally on your machine, in memory, against your own trigger list. Nothing is uploaded.",
  },
  {
    q: "Does expansion work in every app?",
    a: "The keyboard hook is system-wide, so yes: editors, browsers, chat, terminals. When an app should stay untouched, add a quiet rule for it.",
  },
  {
    q: "Can a trigger do more than paste text?",
    a: "It can capture arguments, leave tab-stop blanks for you to fill, expand into an image, or run a Trill expression that builds the text on the fly.",
  },
  {
    q: "How rough is the move from 0.1?",
    a: "Not rough at all. 0.1.x and 0.2 read the same data folder, so triggers, variables, settings and installed packages are all still there. Install 0.2.0 over 0.1.6 and carry on.",
  },
  {
    q: "What about Mac or Linux?",
    a: "Windows today, Windows 10 and up. The other platforms are not shipping yet.",
  },
];

export const metadata: Metadata = {
  title: "Trigr: the native Windows text expander",
  description:
    "Trigr is a native Windows text expander. Type a short trigger and the full text lands in any app. One exe, Trill scripting, signed updates, free and open source.",
  alternates: {
    canonical: "/",
  },
  openGraph: {
    title: "Trigr: the native Windows text expander",
    description:
      "Type a short trigger and the full text lands in any app. One exe, Trill scripting, signed updates, free and open source.",
    url: "https://trigr.pancake.wtf",
    siteName: "Trigr",
    type: "website",
  },
  twitter: {
    card: "summary_large_image",
    title: "Trigr: the native Windows text expander",
    description:
      "Type a short trigger and the full text lands in any app. One exe, Trill scripting, signed updates, free and open source.",
  },
};

function SectionLabel({ children }: { children: string }) {
  return (
    <span className="mb-3 inline-block font-mono text-xs tracking-widest text-accent">
      {children}
    </span>
  );
}

export default function Home() {
  return (
    <div className="min-h-screen flex flex-col">
      <main className="flex-1">
        <section className="relative px-6 pt-28 pb-24 max-w-5xl mx-auto text-center overflow-hidden">
          <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 size-[800px] bg-accent/3 rounded-full blur-3xl pointer-events-none" />
          <div className="absolute inset-x-0 top-0 h-[480px] bg-grid pointer-events-none" />

          <ScrollReveal delay={0}>
            <h1 className="text-4xl sm:text-6xl lg:text-7xl font-semibold tracking-tight leading-[1.05]">
              Built for people who
              <br />
              <span className="text-gradient">type for a living.</span>
            </h1>
          </ScrollReveal>

          <ScrollReveal delay={200}>
            <p className="text-base sm:text-lg text-secondary max-w-xl mx-auto mb-8 leading-relaxed">
              Trigr is a native Windows text expander. Type a short trigger and
              the full text lands where your cursor is, in any app. One exe, no
              webview, scriptable with Trill when plain text tops out.
            </p>
          </ScrollReveal>

          <ScrollReveal delay={300}>
            <div className="flex flex-col items-center gap-4">
              <DownloadButton />
              <div className="flex flex-wrap items-center justify-center gap-2">
                {["Free and open source", "One small exe, about 18 MB", "Windows 10+"].map(
                  (chip) => (
                    <span
                      key={chip}
                      className="rounded-md border border-border bg-background/50 px-2 py-0.5 font-mono text-[10px] text-muted"
                    >
                      {chip}
                    </span>
                  ),
                )}
              </div>
            </div>
          </ScrollReveal>

          <ScrollReveal delay={400}>
            <div className="mt-16">
              <TypingDemo />
            </div>
          </ScrollReveal>

          <ScrollReveal delay={200}>
            <div className="mx-auto mt-16 w-full max-w-[760px]">
              <AppMockup />
              <p className="mt-4 text-center text-xs text-muted">
                The real client, shrunk down. Click the sidebar to jump between
                Triggers, the Runner and Settings.
              </p>
            </div>
          </ScrollReveal>
        </section>

        <section className="px-6 pb-24 max-w-5xl mx-auto">
          <ScrollReveal>
            <div className="rounded-3xl border border-accent/15 bg-gradient-to-b from-accent-muted/40 to-transparent p-6 sm:p-10">
              <SectionLabel>new in 0.2</SectionLabel>
              <h2 className="text-3xl sm:text-4xl font-semibold tracking-tight mb-3">
                The 0.2 line keeps moving
              </h2>
              <p className="text-sm sm:text-base text-secondary max-w-xl leading-relaxed mb-8">
                0.2 started the sprint by replacing the webview app with a
                native GPUI client, one exe and a rewritten matching engine.
                Everything below is landing in the same line.
              </p>

              <div className="grid sm:grid-cols-2 gap-x-8 gap-y-5">
                {whatsNew.map((item) => (
                  <div key={item.title} className="flex gap-3.5">
                    <div className="size-9 rounded-lg bg-accent-muted border border-accent/20 flex items-center justify-center shrink-0">
                      <item.icon size={16} className="text-accent" />
                    </div>
                    <div className="min-w-0">
                      <div className="flex items-center gap-2 mb-0.5">
                        <h3 className="font-semibold text-sm">{item.title}</h3>
                        <span
                          className={
                            item.tag === "new"
                              ? "shrink-0 rounded-full bg-accent/20 px-1.5 py-px font-mono text-[9px] text-accent-hover"
                              : "shrink-0 rounded-full bg-border/60 px-1.5 py-px font-mono text-[9px] text-muted"
                          }
                        >
                          {item.tag}
                        </span>
                      </div>
                      <p className="text-xs text-secondary leading-relaxed">
                        {item.description}
                      </p>
                    </div>
                  </div>
                ))}
              </div>
            </div>
          </ScrollReveal>
        </section>

        <section className="px-6 pb-24 max-w-5xl mx-auto border-t border-border pt-20">
          <div className="text-center mb-12">
            <SectionLabel>what it does</SectionLabel>
            <h2 className="text-3xl sm:text-4xl font-semibold tracking-tight mb-3">
              The parts that matter
            </h2>
            <p className="text-sm sm:text-base text-secondary max-w-xl mx-auto">
              Everything here exists in the app today. A short list of parts,
              a long list of keystrokes saved.
            </p>
          </div>

          <div className="grid sm:grid-cols-2 lg:grid-cols-3 gap-3">
            {features.map((f, i) => (
              <ScrollReveal key={f.title} delay={100 + i * 60}>
                <div className="group rounded-xl border border-border bg-card/50 p-5 card-hover flex flex-col h-full">
                  <div className="size-9 rounded-lg bg-accent-muted flex items-center justify-center mb-3 text-accent shrink-0">
                    <f.icon size={16} />
                  </div>
                  <h3 className="font-semibold text-sm mb-1.5 shrink-0">{f.title}</h3>
                  <p className="text-xs text-secondary leading-relaxed grow">
                    {f.description}
                  </p>
                </div>
              </ScrollReveal>
            ))}
          </div>

          <div className="grid sm:grid-cols-3 gap-3 mt-3">
            {facts.map((f) => (
              <div key={f.title} className="rounded-xl border border-border/60 bg-background/40 p-5">
                <div className="flex items-center gap-2 mb-1.5">
                  <f.icon size={14} className="text-accent" />
                  <h3 className="font-semibold text-sm">{f.title}</h3>
                </div>
                <p className="text-xs text-secondary leading-relaxed">{f.description}</p>
              </div>
            ))}
          </div>

          <ScrollReveal>
            <div className="grid lg:grid-cols-5 gap-8 items-center mt-20">
              <div className="lg:col-span-3 order-2 lg:order-1">
                <PackagesMockup />
              </div>
              <div className="lg:col-span-2 order-1 lg:order-2 lg:pl-4">
                <SectionLabel>packages</SectionLabel>
                <h3 className="text-2xl sm:text-3xl font-semibold tracking-tight mb-3">
                  A whole package in one click
                </h3>
                <p className="text-sm text-secondary leading-relaxed">
                  Browse the list, click install, and the triggers appear in
                  yours, grouped by category and ready to use. Your global
                  variables are shared with them too, so one fix there updates
                  every trigger that leans on it.
                </p>
                <Link
                  href="/packages"
                  className="inline-flex items-center gap-1.5 mt-4 text-sm font-medium text-accent hover:text-accent-hover transition-colors"
                >
                  Browse packages
                  <ArrowRight size={14} />
                </Link>
              </div>
            </div>
          </ScrollReveal>
        </section>

        <section className="px-6 pb-24 max-w-5xl mx-auto border-t border-border pt-20">
          <div className="text-center mb-12">
            <SectionLabel>how it works</SectionLabel>
            <h2 className="text-3xl sm:text-4xl font-semibold tracking-tight mb-3">
              From trigger to expansion
            </h2>
            <p className="text-sm sm:text-base text-secondary max-w-xl mx-auto">
              Three beats, over in less time than it takes to read this
              heading.
            </p>
          </div>

          <div className="grid md:grid-cols-[1fr_auto_1fr_auto_1fr] gap-4 items-stretch">
            <div className="rounded-xl border border-border bg-card/50 p-5">
              <span className="font-mono text-xs text-muted">01</span>
              <h3 className="font-semibold text-sm mt-1 mb-2">Type the trigger</h3>
              <p className="text-xs text-secondary leading-relaxed mb-4">
                You keep writing like always: an email, a ticket, a chat. The
                trigger is just text until it is complete.
              </p>
              <div className="rounded-lg border border-border bg-surface px-3 py-2.5 font-mono text-xs">
                <span className="text-secondary">ping me at </span>
                <span className="text-foreground">e.home</span>
                <span className="demo-caret" aria-hidden="true" />
              </div>
            </div>

            <div className="hidden md:flex items-center text-muted/50">
              <ArrowRight size={16} />
            </div>

            <div className="rounded-xl border border-border bg-card/50 p-5">
              <span className="font-mono text-xs text-muted">02</span>
              <h3 className="font-semibold text-sm mt-1 mb-2">The engine fires</h3>
              <p className="text-xs text-secondary leading-relaxed mb-4">
                The end of your typing matches a trigger. Trigr steps back over
                the trigger text and gets the replacement ready.
              </p>
              <div className="rounded-lg border border-border bg-surface px-3 py-2.5 font-mono text-xs flex items-center gap-2">
                <span className="text-muted line-through">e.home</span>
                <ArrowRight size={12} className="text-muted/60" />
                <Zap size={12} className="text-accent" />
              </div>
            </div>

            <div className="hidden md:flex items-center text-muted/50">
              <ArrowRight size={16} />
            </div>

            <div className="rounded-xl border border-border bg-card/50 p-5">
              <span className="font-mono text-xs text-muted">03</span>
              <h3 className="font-semibold text-sm mt-1 mb-2">The text lands</h3>
              <p className="text-xs text-secondary leading-relaxed mb-4">
                Plain text, or whatever Trill evaluates to, is typed at your
                cursor. Then you keep going.
              </p>
              <div className="rounded-lg border border-border bg-surface px-3 py-2.5 font-mono text-xs">
                <span className="text-secondary">ping me at </span>
                <span className="text-accent-hover">rubiksking124@gmail.com</span>
              </div>
            </div>
          </div>
        </section>

        <section className="px-6 pb-24 max-w-5xl mx-auto border-t border-border pt-20">
          <div className="grid lg:grid-cols-5 gap-10 items-center">
            <div className="lg:col-span-2">
              <SectionLabel>scripting</SectionLabel>
              <h2 className="text-3xl sm:text-4xl font-semibold tracking-tight mb-3">
                When plain text tops out, write Trill
              </h2>
              <p className="text-sm sm:text-base text-secondary leading-relaxed mb-6">
                Trill is a small expression language that lives inside your
                replacements. Everything between {"{{"} and {"}}"} is evaluated
                when the trigger fires: dates, conditionals, string shaping,
                picks from a list. The Runner tries an expression before you
                trust it with a trigger.
              </p>
              <div className="flex flex-wrap gap-3 items-center">
                <Link
                  href="/docs/trill-scripting"
                  className="inline-flex items-center gap-1.5 text-sm font-medium text-accent hover:text-accent-hover transition-colors"
                >
                  Read the Trill reference
                  <ArrowRight size={14} />
                </Link>
                <span className="text-xs text-muted">
                  The same reference is built into the app.
                </span>
              </div>
            </div>

            <div className="lg:col-span-3">
              <div
                className="mockup-window"
                style={{ background: "#1f1f26", borderColor: "#2a2a2a" }}
              >
                <div className="mockup-header" style={{ background: "#1a1a1a" }}>
                  <span className="rounded-[12px] bg-[#8b5cf6]/20 px-[10px] py-[2px] font-mono text-[12px] text-[#a78bfa]">
                    ;thanks
                  </span>
                  <span className="text-[10px] text-[#6e6e78] font-mono ml-1">
                    args mode on
                  </span>
                  <span className="ml-auto font-mono text-[10px] uppercase tracking-widest text-[#6e6e78]">
                    Trill
                  </span>
                </div>
                <div className="overflow-x-auto px-5 py-4 font-mono text-[13px] leading-[1.7]">
                  <p className="mb-2 text-[11px] font-mono uppercase tracking-widest text-[#6e6e78]">
                    replacement
                  </p>
                  <div>
                    <span style={{ color: "#9a9aa5" }}>{"{{"}</span>
                    <span style={{ color: "#a78bfa" }}>let</span>
                    <span style={{ color: "#e6e6eb" }}> who = upper(args[0])</span>
                  </div>
                  <div>
                    <span style={{ color: "#7ee787" }}>&quot;Thanks, &quot;</span>
                    <span style={{ color: "#9a9aa5" }}>+</span>
                    <span style={{ color: "#e6e6eb" }}> who </span>
                    <span style={{ color: "#9a9aa5" }}>+</span>
                  </div>
                  <div>
                    <span style={{ color: "#7ee787" }}>
                      &quot;. That saved me real time.&quot;
                    </span>
                    <span style={{ color: "#9a9aa5" }}>{"}}"}</span>
                  </div>
                </div>
                <div
                  className="px-5 py-4 border-t"
                  style={{ borderColor: "#2a2a2a", background: "#191920" }}
                >
                  <p className="font-mono text-[10px] uppercase tracking-widest text-[#6e6e78] mb-1.5">
                    expands to
                  </p>
                  <p className="text-sm leading-relaxed">
                    <span className="text-[#9a9aa5]">Type </span>
                    <span className="font-mono text-[#a78bfa]">;thanks Pancake</span>
                    <span className="text-[#9a9aa5]"> and get: </span>
                    <span className="text-[#e6e6eb]">Thanks, PANCAKE. That saved me real time.</span>
                  </p>
                </div>
              </div>
            </div>
          </div>
        </section>

        <section className="px-6 pb-24 max-w-5xl mx-auto border-t border-border pt-20">
          <div className="grid lg:grid-cols-5 gap-10 items-center">
            <div className="lg:col-span-3 order-2 lg:order-1">
              <div
                className="mockup-window"
                style={{ background: "#17171c", borderColor: "#2a2a2a" }}
              >
                <div className="mockup-header" style={{ background: "#131318" }}>
                  {/* eslint-disable-next-line @next/next/no-img-element */}
                  <img
                    src="/logo.svg"
                    alt=""
                    width={14}
                    height={14}
                    className="size-[14px]"
                  />
                  <span className="text-[10px] font-mono uppercase tracking-widest text-[#6e6e78]">
                    message
                  </span>
                  <span className="ml-auto rounded-full bg-accent/20 px-1.5 py-px font-mono text-[9px] text-accent-hover">
                    new
                  </span>
                </div>
                <div className="overflow-x-auto px-5 py-4 font-mono text-xs leading-loose">
                  <p className="text-[#9a9aa5]">
                    caught the stream?{" "}
                    <span className="text-[#e6e6eb]">x.com/demoacct/status/1201</span>
                  </p>
                  <p className="text-[#9a9aa5]">
                    same talk, clipped:{" "}
                    <span className="text-[#e6e6eb]">x.com/demoacct/highlights/58</span>
                  </p>
                  <p className="text-[#9a9aa5]">
                    ...and it ends here:{" "}
                    <span className="text-accent">i.fix</span>
                    <span className="demo-caret" aria-hidden="true" />
                  </p>
                  <div className="my-3 h-px bg-[#2a2a2a]" />
                  <p className="text-[#9a9aa5]">
                    caught the stream?{" "}
                    <span className="text-[#7ee787]">fixup.com/demoacct/status/1201</span>
                  </p>
                  <p className="text-[#9a9aa5]">
                    same talk, clipped:{" "}
                    <span className="text-[#7ee787]">fixup.com/demoacct/highlights/58</span>
                  </p>
                </div>
              </div>
              <p className="mt-3 text-center text-xs text-muted">
                Pattern in, pattern out. Rules are defined once and called
                whenever.
              </p>
            </div>

            <div className="lg:col-span-2 order-1 lg:order-2">
              <SectionLabel>rules</SectionLabel>
              <h2 className="text-3xl sm:text-4xl font-semibold tracking-tight mb-3">
                Fix a message after the fact
              </h2>
              <p className="text-sm sm:text-base text-secondary leading-relaxed mb-4">
                You paste a message. It is full of x.com links. You type
                i.fix at the end and Trigr rewrites every link in it at once.
                Same words, fixed links, nothing retyped.
              </p>
              <p className="text-sm text-secondary leading-relaxed">
                Rules run on text you already wrote, which makes them the
                cleanup pass for messages that were never worth opening a
                search-and-replace box for.
              </p>
            </div>
          </div>
        </section>

        <section id="download" className="px-6 pb-24 max-w-5xl mx-auto border-t border-border pt-20">
          <ScrollReveal>
            <div className="rounded-3xl border border-accent/20 bg-gradient-to-b from-accent-muted/30 to-transparent p-8 sm:p-12 text-center">
              <SectionLabel>download</SectionLabel>
              <h2 className="text-3xl sm:text-4xl font-semibold tracking-tight mb-3">
                Get Trigr for Windows
              </h2>
              <p className="text-sm sm:text-base text-secondary max-w-md mx-auto mb-8">
                The feed behind this button powers the in-app updater too.
                Install over 0.1.x and your data follows you in.
              </p>
              <DownloadButton />
              <div className="flex flex-wrap items-center justify-center gap-2 mt-6">
                <span className="rounded-md border border-accent/25 bg-accent-muted px-2 py-0.5 font-mono text-[10px] text-accent">
                  v{updates.version}
                </span>
                {[
                  "one exe, about 18 MB",
                  "Windows 10+",
                  "free and open source",
                ].map((chip) => (
                  <span
                    key={chip}
                    className="rounded-md border border-border bg-background/50 px-2 py-0.5 font-mono text-[10px] text-muted"
                  >
                    {chip}
                  </span>
                ))}
              </div>
              <p className="flex items-center justify-center gap-1.5 mt-6 text-xs text-muted">
                <ShieldCheck size={13} className="text-accent" />
                Releases are signed with minisign. The in-app updater verifies
                the signature before installing anything.
              </p>
            </div>
          </ScrollReveal>
        </section>

        <section className="px-6 pb-28 max-w-3xl mx-auto border-t border-border pt-20">
          <div className="text-center mb-10">
            <SectionLabel>faq</SectionLabel>
            <h2 className="text-3xl sm:text-4xl font-semibold tracking-tight">
              Straight answers
            </h2>
          </div>
          <div className="border-t border-border">
            {faqs.map((faq) => (
              <details key={faq.q} className="faq-item">
                <summary>
                  <span>{faq.q}</span>
                  <ChevronRight size={15} className="faq-chev shrink-0" />
                </summary>
                <p>{faq.a}</p>
              </details>
            ))}
          </div>
          <script
            type="application/ld+json"
            dangerouslySetInnerHTML={{
              __html: JSON.stringify({
                "@context": "https://schema.org",
                "@type": "FAQPage",
                mainEntity: faqs.map((faq) => ({
                  "@type": "Question",
                  name: faq.q,
                  acceptedAnswer: { "@type": "Answer", text: faq.a },
                })),
              }),
            }}
          />
        </section>
      </main>
    </div>
  );
}
