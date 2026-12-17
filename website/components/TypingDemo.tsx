"use client";

import { useCallback, useEffect, useState } from "react";

interface Scene {
  where: string;
  typed: string;
  result: string;
}

const TYPE_MS = 85;
const FIRE_DELAY = 480;
const KEEP_MS = 2000;

function liveDate(): string {
  return new Date().toLocaleDateString("en-US", {
    month: "long",
    day: "numeric",
    year: "numeric",
  });
}

const SCENES: Scene[] = [
  {
    where: "the To: field of an email",
    typed: "e.home",
    result: "rubiksking124@gmail.com",
  },
  {
    where: "a standup note",
    typed: ";date",
    result: "",
  },
  {
    where: "signing off",
    typed: ";sig",
    result: "Best regards, R. King",
  },
];

function ScenePlay({ index, next }: { index: number; next: () => void }) {
  const [chars, setChars] = useState(0);
  const [showResult, setShowResult] = useState(false);

  useEffect(() => {
    const typed = SCENES[index].typed;
    let cancelled = false;
    const timers: ReturnType<typeof setTimeout>[] = [];
    let i = 0;
    const interval = setInterval(() => {
      if (cancelled) {
        clearInterval(interval);
        return;
      }
      i += 1;
      setChars(i);
      if (i >= typed.length) clearInterval(interval);
    }, TYPE_MS);

    timers.push(
      setTimeout(() => {
        if (!cancelled) setShowResult(true);
      }, typed.length * TYPE_MS + FIRE_DELAY),
    );
    timers.push(
      setTimeout(() => {
        if (!cancelled) next();
      }, typed.length * TYPE_MS + FIRE_DELAY + KEEP_MS),
    );

    return () => {
      cancelled = true;
      clearInterval(interval);
      timers.forEach((t) => clearTimeout(t));
    };
  }, [index, next]);

  const current = SCENES[index];
  const result = current.typed === ";date" ? liveDate() : current.result;

  return (
    <div className="rounded-2xl border border-border bg-surface/80 p-4 text-left shadow-[0_8px_40px_-16px_rgba(0,0,0,0.6)]">
      <p className="mb-2 font-mono text-[10px] uppercase tracking-widest text-muted">
        {current.where}
      </p>
      {/* Two fixed 23px slots: the typed line and the result line. The result
          slot renders whether or not anything is in it, so nothing below this
          card ever moves when the expansion fires. */}
      <div className="flex flex-col gap-1 font-mono text-sm leading-relaxed">
        <div className="flex h-[23px] items-center">
          <span
            className={
              showResult
                ? "text-muted transition-colors duration-300 line-through decoration-muted/50"
                : "text-foreground"
            }
          >
            {current.typed.slice(0, chars)}
          </span>
          {!showResult && <span className="demo-caret" aria-hidden="true" />}
        </div>
        <div className="flex h-[23px] items-center gap-2" aria-hidden={!showResult}>
          {showResult && (
            <div className="demo-result flex items-center gap-2">
              <svg
                width="12"
                height="12"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2.5"
                strokeLinecap="round"
                strokeLinejoin="round"
                className="shrink-0 text-accent"
                aria-hidden="true"
              >
                <polyline points="9 18 15 12 9 6" />
              </svg>
              <span className="break-all text-accent-hover">{result}</span>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

export function TypingDemo() {
  const [scene, setScene] = useState(0);
  const nextScene = useCallback(
    () => setScene((s) => (s + 1) % SCENES.length),
    [],
  );

  return (
    <div className="mx-auto w-full max-w-md">
      <ScenePlay key={scene} index={scene} next={nextScene} />
      <p className="mt-3 text-center text-xs text-muted">
        What typing a trigger looks like. No clicks, no menus, just text.
      </p>
    </div>
  );
}
