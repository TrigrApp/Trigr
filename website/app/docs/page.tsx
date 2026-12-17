import type { Metadata } from "next";
import Link from "next/link";
import {
  BookOpen,
  BookMarked,
  Code,
  Download,
  Package,
  Sparkles,
  ScrollText,
  Terminal,
  Wand,
  Variable,
  Zap,
} from "lucide-react";
import { docNav } from "@/lib/docs";

export const metadata: Metadata = {
  title: "Docs",
  description:
    "Guides for triggers, Trill scripting, the Runner, rules, global variables, packages, and the 0.2 native rewrite.",
};

const iconMap: Record<string, typeof BookOpen> = {
  "getting-started": Zap,
  "whats-new-in-0.2": Sparkles,
  triggers: BookOpen,
  "trill-scripting": Code,
  "trill-functions": BookMarked,
  runner: Terminal,
  "global-variables": Variable,
  rules: Wand,
  "export-import": Download,
  packages: Package,
  customization: ScrollText,
};

export default function DocsPage() {
  return (
    <div className="min-h-screen flex flex-col">
      <main className="flex-1">
        <section className="relative px-6 pt-28 pb-20 max-w-4xl mx-auto">
          <div className="text-center mb-16">
            <div className="inline-flex items-center gap-2 px-4 py-1.5 rounded-full border border-accent/20 bg-accent-muted text-sm text-accent mb-6">
              <BookOpen size={14} />
              Documentation
            </div>
            <h1 className="text-4xl sm:text-5xl font-semibold tracking-tight mb-4">
              Every feature, explained
            </h1>
            <p className="text-lg text-secondary max-w-lg mx-auto">
              Short guides for your first trigger, Trill scripting, packages,
              and the 0.2 rewrite.
            </p>
          </div>

          <div className="grid sm:grid-cols-2 gap-4">
            {docNav.map((doc) => {
              const Icon = iconMap[doc.slug] || BookOpen;
              return (
                <Link
                  key={doc.slug}
                  href={`/docs/${doc.slug}`}
                  className="group rounded-2xl border border-border bg-card p-6 hover:border-accent/40 transition-colors"
                >
                  <div className="size-10 rounded-xl bg-accent-muted flex items-center justify-center mb-3 group-hover:scale-110 transition-transform duration-300">
                    <Icon size={18} className="text-accent" />
                  </div>
                  <h2 className="font-semibold mb-1.5">{doc.title}</h2>
                  <p className="text-sm text-secondary leading-relaxed line-clamp-2">
                    {doc.description || "Learn how to use Trigr."}
                  </p>
                </Link>
              );
            })}
          </div>
        </section>
      </main>
    </div>
  );
}
