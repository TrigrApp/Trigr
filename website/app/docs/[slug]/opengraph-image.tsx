import { ImageResponse } from "next/og";
import { OgCard } from "@/components/og/OgCard";
import { docs } from "@/lib/docs";

export const alt = "Trigr docs";
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export function generateStaticParams() {
  return docs.map((doc) => ({ slug: doc.slug }));
}

export default async function Image({
  params,
}: {
  params: Promise<{ slug: string }>;
}) {
  const { slug } = await params;
  const doc = docs.find((d) => d.slug === slug);
  if (!doc) return new Response("Not found", { status: 404 });

  return new ImageResponse(
    (
      <OgCard
        title={doc.title}
        subtitle={doc.description}
        footer="docs / trigr.pancake.wtf"
      />
    ),
    { ...size },
  );
}
