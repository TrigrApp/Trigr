import type { Metadata } from "next";
import Link from "next/link";
import { ScrollReveal } from "@/components/ScrollReveal";
import { AppMockup, PackagesMockup } from "@/components/AppMockup";
import { DownloadButton } from "@/components/DownloadButton";

const features = [
  {
    letter: "T",
    title: "Text Triggers",
    description:
      "Short trigger text that expands as you type. Group triggers into categories, toggle each one on or off, and collect arguments when a trigger needs input.",
  },
  {
    letter: "S",
    title: "Trill Scripting",
    description:
      "A small expression language for dynamic text: dates, conditionals, string formatting, random picks, and more.",
  },
  {
    letter: "V",
    title: "Global Variables",
    description:
      "Define a Trill expression once and reuse it in any trigger through {{varname}} syntax.",
  },
  {
    letter: "P",
    title: "Packages",
    description:
      "Install ready-made trigger collections for dates, code snippets, symbols, and everyday text with one click.",
  },
  {
    letter: "E",
    title: "Export / Import",
    description:
      "Back up your triggers and variables to one JSON file through the native file dialogs, and restore them later.",
  },
  {
    letter: "C",
    title: "Customizable",
    description:
      "Theme color, font size, ender character, interface language, and autostart. All in a native app that runs in the tray.",
  },
];

export const metadata: Metadata = {
  title: "trigr: text expansion at your fingertips",
  description:
    "A desktop text expander for Windows. Type a short trigger and trigr replaces it with full text anywhere you type. Free and open source.",
  openGraph: {
    title: "trigr: text expansion at your fingertips",
    description:
      "A desktop text expander for Windows. Type a short trigger and trigr replaces it with full text anywhere you type.",
    url: "https://trigr.pancake.wtf",
    siteName: "trigr",
    type: "website",
  },
  twitter: {
    card: "summary_large_image",
    title: "trigr: text expansion at your fingertips",
    description:
      "A desktop text expander for Windows. Type a short trigger and trigr replaces it with full text anywhere you type.",
  },
};

export default function Home() {
  return (
    <div className="min-h-screen flex flex-col">
      <main className="flex-1">
        <section className="relative px-6 pt-32 pb-28 max-w-4xl mx-auto text-center overflow-hidden">
          <div className="absolute inset-0 pointer-events-none" />
          <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 size-[800px] bg-accent/3 rounded-full blur-3xl pointer-events-none" />

          <ScrollReveal delay={100}>
            <h1 className="text-5xl sm:text-7xl font-semibold tracking-tight leading-[1.05] mb-6">
              Text expansion at
              <br />
              <span className="text-gradient">your fingertips</span>
            </h1>
          </ScrollReveal>

          <ScrollReveal delay={200}>
            <p className="text-base sm:text-lg text-secondary max-w-lg mx-auto mb-10 leading-relaxed">
              A desktop text expander for Windows. Type a short trigger and
              trigr replaces it with full text, in any app.
            </p>
          </ScrollReveal>

          <ScrollReveal delay={300}>
            <DownloadButton />
          </ScrollReveal>

          <ScrollReveal delay={400}>
            <p className="text-xs text-muted mt-4">
              Free and open source
            </p>
          </ScrollReveal>
        </section>

        <section className="px-6 pb-28 max-w-5xl mx-auto">
          <div className="space-y-24">
            <ScrollReveal delay={100}>
              <div className="grid lg:grid-cols-5 gap-8 items-center">
                <div className="lg:col-span-2 lg:pr-4">
                  <span className="text-[10px] font-semibold text-muted uppercase tracking-widest">
                    01
                  </span>
                  <h2 className="text-2xl sm:text-3xl font-semibold tracking-tight mt-3 mb-3">
                    Trigger Manager
                  </h2>
                  <p className="text-sm text-secondary leading-relaxed">
                    Your triggers live in one searchable list. Group them into
                    categories, flip each one on or off, and see your recent
                    expansions. Plain triggers expand the moment you finish
                    typing them.
                  </p>
                </div>
                <div className="lg:col-span-3">
                  <AppMockup />
                </div>
              </div>
            </ScrollReveal>

            <ScrollReveal delay={200}>
              <div className="grid lg:grid-cols-5 gap-8 items-center">
                <div className="lg:col-span-3 lg:order-first">
                  <PackagesMockup />
                </div>
                <div className="lg:col-span-2 lg:pl-4">
                  <span className="text-[10px] font-semibold text-muted uppercase tracking-widest">
                    02
                  </span>
                  <h2 className="text-2xl sm:text-3xl font-semibold tracking-tight mt-3 mb-3">
                    Package Browser
                  </h2>
                  <p className="text-sm text-secondary leading-relaxed">
                    Discover and install ready-made trigger collections: date
                    formatters, code snippets, symbols. One click and the
                    triggers are in your list.
                  </p>
                </div>
              </div>
            </ScrollReveal>
          </div>
        </section>

        <section className="px-6 pb-28 max-w-5xl mx-auto">
          <div className="border-t border-border pt-16">
            <div className="text-center mb-12">
              <h2 className="text-2xl sm:text-3xl font-semibold tracking-tight mb-3">
                Everything you need
              </h2>
              <p className="text-sm text-secondary max-w-md mx-auto">
                Stop typing the same things over and over. trigr expands your
                shortcuts instantly.
              </p>
            </div>

            <div className="grid sm:grid-cols-2 lg:grid-cols-3 gap-3">
              {features.map((f, i) => (
                <ScrollReveal key={f.title} delay={100 + i * 60}>
                  <div className="group rounded-xl border border-border bg-card/50 p-5 card-hover flex flex-col h-full">
                    <div className="size-9 rounded-lg bg-accent-muted flex items-center justify-center mb-3 text-accent text-sm font-mono font-bold shrink-0">
                      {f.letter}
                    </div>
                    <h3 className="font-semibold text-sm mb-1.5 shrink-0">{f.title}</h3>
                    <p className="text-xs text-secondary leading-relaxed grow">
                      {f.description}
                    </p>
                  </div>
                </ScrollReveal>
              ))}
            </div>
          </div>
        </section>

        <section className="px-6 pb-28 max-w-5xl mx-auto">
          <div className="border-t border-border pt-16">
            <div className="grid sm:grid-cols-3 gap-3">
              <Link
                href="/docs"
                className="group rounded-xl border border-border bg-card/50 p-6 card-hover"
              >
                <span className="text-xs font-mono text-accent mb-2 block">
                  docs
                </span>
                <h3 className="font-semibold text-sm mb-1.5 group-hover:text-accent transition-colors">
                  Documentation
                </h3>
                <p className="text-xs text-secondary leading-relaxed mb-3">
                  Learn how to use trigr, from your first trigger to Trill
                  scripting, plus what changed in 0.2.
                </p>
                <span className="text-xs text-accent font-medium">
                  Browse docs →
                </span>
              </Link>

              <Link
                href="/packages"
                className="group rounded-xl border border-border bg-card/50 p-6 card-hover"
              >
                <span className="text-xs font-mono text-accent mb-2 block">
                  packages
                </span>
                <h3 className="font-semibold text-sm mb-1.5 group-hover:text-accent transition-colors">
                  Packages
                </h3>
                <p className="text-xs text-secondary leading-relaxed mb-3">
                  Ready-made trigger collections. Date formatters, code
                  snippets, symbols, and more.
                </p>
                <span className="text-xs text-accent font-medium">
                  Browse packages →
                </span>
              </Link>

              <div className="rounded-xl border border-border bg-card/50 p-6">
                <span className="text-xs font-mono text-muted mb-2 block">
                  stack
                </span>
                <h3 className="font-semibold text-sm mb-1.5">
                  Built with Rust
                </h3>
                <p className="text-xs text-secondary leading-relaxed mb-3">
                  One small native binary, no webview. It runs in your tray and
                  expands text everywhere.
                </p>
                <div className="flex flex-wrap gap-1.5">
                  {["Rust", "GPUI", "Windows 10+"].map((tech) => (
                    <span
                      key={tech}
                      className="px-2 py-0.5 rounded-md border border-border text-[10px] text-muted bg-background/50"
                    >
                      {tech}
                    </span>
                  ))}
                </div>
              </div>
            </div>
          </div>
        </section>
      </main>
    </div>
  );
}
