"use client";

import { useEffect, useState } from "react";
import Link from "next/link";

const FEED_URL = "/updates.json";
const FALLBACK_URL = "/downloads/trigr_0.1.6_x64-setup.exe";
const FALLBACK_VERSION = "0.1.6";

type UpdatesFeed = {
  version?: string;
  platforms?: Record<string, { url?: string }>;
};

type Release = { version: string; url: string };

type OsInfo = {
  os: string;
  label: string;
  available: boolean;
};

function detectOs(): OsInfo {
  if (typeof navigator === "undefined") {
    return { os: "unknown", label: "Coming soon", available: false };
  }
  const ua = navigator.userAgent || "";
  if (/Android/i.test(ua)) return { os: "android", label: "Coming soon for Android", available: false };
  if (/iPad|iPhone|iPod/i.test(ua)) return { os: "ios", label: "Coming soon for iOS", available: false };
  if (ua.includes("Windows")) return { os: "windows", label: "Download for Windows", available: true };
  if (ua.includes("Mac")) return { os: "mac", label: "Coming soon for Mac", available: false };
  if (ua.includes("Linux")) return { os: "linux", label: "Coming soon for Linux", available: false };
  return { os: "unknown", label: "Coming soon", available: false };
}

/**
 * Version + download URL come from public/updates.json (the same feed the
 * in-app updater and the release CI use). If the feed is missing, malformed,
 * or unreachable, fall back to the 0.1.6 installer served from /downloads.
 */
function releaseFromFeed(feed: UpdatesFeed | null): Release {
  const version = typeof feed?.version === "string" ? feed.version.trim().replace(/^v/, "") : "";
  const url = feed?.platforms?.["windows-x86_64"]?.url?.trim() ?? "";
  if (!version || !url) return { version: FALLBACK_VERSION, url: FALLBACK_URL };
  return { version, url };
}

export function DownloadButton() {
  const [info, setInfo] = useState<OsInfo | null>(null);
  const [release, setRelease] = useState<Release | null>(null);

  useEffect(() => {
    let cancelled = false;
    async function load() {
      const os = detectOs();
      let feed: UpdatesFeed | null = null;
      try {
        const res = await fetch(FEED_URL);
        feed = res.ok ? ((await res.json()) as UpdatesFeed) : null;
      } catch {
        feed = null;
      }
      if (cancelled) return;
      setInfo(os);
      setRelease(releaseFromFeed(feed));
    }
    load();
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <div className="flex flex-col items-center gap-3">
      {!info || !release ? (
        <span className="inline-flex items-center gap-2 px-6 py-3 rounded-xl bg-accent/50 text-white/50 text-sm font-medium animate-pulse" aria-live="polite">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
            <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
            <polyline points="7 10 12 15 17 10" />
            <line x1="12" x2="12" y1="15" y2="3" />
          </svg>
          Detecting...
        </span>
      ) : info.available ? (
        <Link
          href={release.url}
          download
          rel="noreferrer"
          className="inline-flex items-center gap-2 px-6 py-3 rounded-xl bg-accent text-white text-sm font-medium hover:bg-accent-hover transition-colors glow-accent-strong"
        >
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
            <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
            <polyline points="7 10 12 15 17 10" />
            <line x1="12" x2="12" y1="15" y2="3" />
          </svg>
          {info.label}
        </Link>
      ) : (
        <span className="inline-flex items-center gap-2 px-6 py-3 rounded-xl border border-border text-sm text-muted font-medium">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
            <circle cx="12" cy="12" r="10" />
            <polyline points="12 6 12 12 16 14" />
          </svg>
          {info.label}
        </span>
      )}
      <p className="text-xs text-muted mt-1" aria-live="polite">
        {release ? `Trigr v${release.version} for Windows` : "\u00a0"}
      </p>
    </div>
  );
}
