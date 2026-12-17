import { ImageResponse } from "next/og";
import { OgCard } from "@/components/og/OgCard";
import { packages } from "@/lib/packages";

export const alt = "Trigr packages";
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export function generateStaticParams() {
  return packages.map((pkg) => ({ slug: pkg.slug }));
}

export default async function Image({
  params,
}: {
  params: Promise<{ slug: string }>;
}) {
  const { slug } = await params;
  const pkg = packages.find((p) => p.slug === slug);
  if (!pkg) return new Response("Not found", { status: 404 });

  return new ImageResponse(
    (
      <OgCard
        title={pkg.name}
        subtitle={pkg.description}
        footer="packages / trigr.pancake.wtf"
      />
    ),
    { ...size },
  );
}
