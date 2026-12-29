import type { Colors } from "../platform/backend.ts";

// What Grist chooses from for text without a colour of its own, from light to dark.
const SHADES = ["#e8e8e8", "#bfbfbf", "#959595", "#70707d", "#44444c", "#242428", "#000000"];
// Grist stops at the first shade that is this easy to read.
const ENOUGH = 7;

const luminance = (color: string) => {
  const part = (start: number) => {
    const value = Number.parseInt(color.slice(start, start + 2), 16) / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * part(1) + 0.7152 * part(3) + 0.0722 * part(5);
};

const contrast = (one: string, other: string) => {
  const [dark = 0, light = 0] = [luminance(one), luminance(other)].toSorted((a, b) => a - b);
  return (light + 0.05) / (dark + 0.05);
};

/** The shade for text on a background, chosen like Grist does. */
const readableOn = (fill: string) => {
  const enough = SHADES.find((shade) => contrast(fill, shade) > ENOUGH);
  return (
    enough ??
    SHADES.reduce((best, shade) => (contrast(fill, shade) > contrast(fill, best) ? shade : best))
  );
};

/** The colours that Grist shows. */
export const shown = ({ fill, text }: Colors) => ({
  fill: fill ?? "var(--choice)",
  text: text ?? (fill === null ? "var(--choice-foreground)" : readableOn(fill)),
});
