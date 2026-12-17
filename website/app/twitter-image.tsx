import { ImageResponse } from "next/og";
import { OgCard } from "@/components/og/OgCard";

export const alt = "Trigr, the native Windows text expander";
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export default function Image() {
  return new ImageResponse(
    (
      <OgCard
        title="Trigr"
        subtitle="The native Windows text expander"
        footer="trigr.pancake.wtf"
      />
    ),
    { ...size },
  );
}
