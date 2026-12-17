import type { MetadataRoute } from "next";
import { docNav } from "@/lib/docs";

export default function sitemap(): MetadataRoute.Sitemap {
  const base = "https://trigr.pancake.wtf";
  return [
    {
      url: base,
      lastModified: new Date(),
      changeFrequency: "monthly",
      priority: 1,
    },
    {
      url: `${base}/docs`,
      lastModified: new Date(),
      changeFrequency: "monthly",
      priority: 0.8,
    },
    ...docNav.map((doc) => ({
      url: `${base}/docs/${doc.slug}`,
      lastModified: new Date(),
      changeFrequency: "monthly" as const,
      priority: 0.7,
    })),
    {
      url: `${base}/packages`,
      lastModified: new Date(),
      changeFrequency: "monthly",
      priority: 0.6,
    },
  ];
}
