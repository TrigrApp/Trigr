import type { Metadata, Viewport } from "next";
import Link from "next/link";
import { Geist, Geist_Mono } from "next/font/google";
import { Nav } from "@/components/Nav";
import updates from "@/public/updates.json";
import "./globals.css";

const geistSans = Geist({
  variable: "--font-geist-sans",
  subsets: ["latin"],
});

const geistMono = Geist_Mono({
  variable: "--font-geist-mono",
  subsets: ["latin"],
});

const siteUrl = "https://trigr.pancake.wtf";
const title = "Trigr: the native Windows text expander";
const description =
  "Trigr is a native Windows text expander. Type a short trigger and the full text lands in any app. One exe, Trill scripting, signed updates, free and open source.";

export const metadata: Metadata = {
  metadataBase: new URL(siteUrl),
  title: {
    default: title,
    template: "%s | Trigr",
  },
  description,
  applicationName: "Trigr",
  authors: [{ name: "TrigrApp", url: "https://github.com/TrigrApp" }],
  creator: "TrigrApp",
  publisher: "TrigrApp",
  category: "productivity",
  keywords: [
    "text expander",
    "windows",
    "trill",
    "snippets",
    "text expansion",
    "productivity",
    "Trigr",
  ],
  robots: {
    index: true,
    follow: true,
    googleBot: {
      index: true,
      follow: true,
      "max-image-preview": "large",
      "max-snippet": -1,
      "max-video-preview": -1,
    },
  },
  openGraph: {
    title,
    description,
    url: siteUrl,
    siteName: "Trigr",
    locale: "en_US",
    type: "website",
  },
  twitter: {
    card: "summary_large_image",
    title,
    description,
  },
};

export const viewport: Viewport = {
  themeColor: "#8b5cf6",
  colorScheme: "dark",
};

const downloadUrl = updates.platforms["windows-x86_64"].url;

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en" className={`${geistSans.variable} ${geistMono.variable}`}>
      <head>
        <script
          type="application/ld+json"
          dangerouslySetInnerHTML={{
            __html: JSON.stringify({
              "@context": "https://schema.org",
              "@graph": [
              {
                "@type": "SoftwareApplication",
                "@id": `${siteUrl}/#app`,
                name: "Trigr",
                applicationCategory: "UtilityApplication",
                operatingSystem: "Windows 10+",
                description,
                version: updates.version,
                url: siteUrl,
                downloadUrl,
                author: {
                  "@type": "Organization",
                  name: "TrigrApp",
                  url: "https://github.com/TrigrApp",
                },
                offers: {
                  "@type": "Offer",
                  price: "0",
                  priceCurrency: "USD",
                },
              },
              {
                "@type": "WebSite",
                "@id": `${siteUrl}/#website`,
                name: "Trigr",
                url: siteUrl,
                description,
                inLanguage: "en-US",
                publisher: { "@id": `${siteUrl}/#app` },
              },
            ],
          }),
        }}
        />
      </head>
      <body className="bg-background text-foreground font-sans">
        <Nav />
        {children}
        <Footer />
      </body>
    </html>
  );
}

function Footer() {
  return (
    <footer className="border-t border-border bg-card/30">
      <div className="max-w-6xl mx-auto px-6 py-14">
        <div className="grid grid-cols-2 sm:grid-cols-4 gap-8">
          <div>
            <div className="flex items-center gap-2 mb-4">
              {/* eslint-disable-next-line @next/next/no-img-element */}
              <img src="/logo.svg" alt="Trigr logo" width={18} height={18} className="size-[18px]" />
              <span className="text-sm font-semibold">Trigr</span>
            </div>
            <p className="text-xs text-muted/60 leading-relaxed max-w-[180px]">
              A native Windows text expander. Free and open source.
            </p>
          </div>
          <div>
            <h4 className="text-xs font-semibold text-foreground mb-3 uppercase tracking-wider">Product</h4>
            <div className="space-y-2">
              <Link href="/" className="block text-xs text-muted hover:text-foreground transition-colors">Home</Link>
              <Link href="/#download" className="block text-xs text-muted hover:text-foreground transition-colors">Download</Link>
            </div>
          </div>
          <div>
            <h4 className="text-xs font-semibold text-foreground mb-3 uppercase tracking-wider">Resources</h4>
            <div className="space-y-2">
              <Link href="/docs" className="block text-xs text-muted hover:text-foreground transition-colors">Documentation</Link>
              <Link href="/packages" className="block text-xs text-muted hover:text-foreground transition-colors">Packages</Link>
            </div>
          </div>
          <div>
            <h4 className="text-xs font-semibold text-foreground mb-3 uppercase tracking-wider">Connect</h4>
            <div className="space-y-2">
              <Link href="https://github.com/TrigrApp" target="_blank" rel="noopener noreferrer" className="block text-xs text-muted hover:text-foreground transition-colors">GitHub</Link>
              <Link href="https://github.com/TrigrApp/Trigr" target="_blank" rel="noopener noreferrer" className="block text-xs text-muted hover:text-foreground transition-colors">Source code</Link>
            </div>
          </div>
        </div>
      </div>
      <div className="border-t border-border">
        <div className="max-w-6xl mx-auto px-6 py-4 flex items-center justify-between">
          <p className="text-xs text-muted/60">Free and open source</p>
          <p className="text-xs text-muted/60">v{updates.version}</p>
        </div>
      </div>
    </footer>
  );
}
