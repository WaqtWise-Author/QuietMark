import palettes from "./reading-palettes.json" with { type: "json" };

type RGB = [number, number, number];
const rgb = (hex: string): RGB => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)) as RGB;
const hex = (color: RGB): string =>
  `#${color.map((v) => Math.round(v).toString(16).padStart(2, "0")).join("")}`;
const mix = (a: string, b: string, amount: number): string => {
  const first = rgb(a),
    second = rgb(b);
  return hex(first.map((v, i) => v * (1 - amount) + second[i] * amount) as RGB);
};

/** WCAG relative luminance, shared by build-time adaptation and its tests. */
export function contrast(a: string, b: string): number {
  const luminance = (color: string): number => {
    const [r, g, b] = rgb(color).map((v) => {
      const s = v / 255;
      return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const first = luminance(a),
    second = luminance(b);
  return (Math.max(first, second) + 0.05) / (Math.min(first, second) + 0.05);
}

/** Preserve the source hue, increasing ink contrast only as far as needed, so
 * a colour chosen for a glow still reads as a small label. */
function readable(ink: string, backgrounds: string[], dark: boolean, minimum = 4.5): string {
  const target = dark ? "#ffffff" : "#000000";
  for (let amount = 0; amount <= 100; amount++) {
    const candidate = mix(ink, target, amount / 100);
    if (backgrounds.every((bg) => contrast(candidate, bg) >= minimum)) return candidate;
  }
  throw new Error(`Cannot adapt ${ink} to contrast ${minimum}`);
}

/** Beam's tokens. Primer supplies unused structural/fallback roles; this
 * adapter owns surfaces, text, controls, semantic hues and code colours, and
 * the palette's own `tokens` have the last word — the `--beam-*` ones are what
 * the interface is drawn from. */
export function readingThemeTokens(p: (typeof palettes)[number]): Record<string, string> {
  const dark = p.name.startsWith("dark");
  const hover = mix(p.canvas, p.text, 0.06);
  const active = mix(p.canvas, p.text, 0.1);
  const backgrounds = [
    p.canvas,
    p.surface,
    hover,
    active,
    ...[p.accent, p.green, p.yellow, p.red, p.purple, p.orange, p.pink].map((color) =>
      mix(p.canvas, color, 0.12),
    ),
  ];
  const ink = (color: string): string => readable(color, backgrounds, dark);
  const accent = ink(p.accent);
  const tokens: Record<string, string> = {
    "bgColor-default": p.canvas,
    "bgColor-muted": p.surface,
    "bgColor-inset": p.surface,
    "bgColor-emphasis": ink(p.text),
    "bgColor-neutral-muted": hover,
    "bgColor-neutral-emphasis": ink(p.muted),
    "bgColor-transparent": "transparent",
    "fgColor-default": ink(p.text),
    "fgColor-muted": ink(p.muted),
    "fgColor-onEmphasis": p.canvas,
    "fgColor-disabled": p.muted,
    "borderColor-default": readable(p.border, backgrounds, dark, 3),
    "borderColor-muted": mix(p.canvas, p.border, 0.6),
    "borderColor-emphasis": readable(p.border, backgrounds, dark, 3),
    "borderColor-neutral-emphasis": readable(p.border, backgrounds, dark, 3),
    "control-bgColor-rest": p.surface,
    "control-bgColor-hover": hover,
    "control-bgColor-active": active,
    "control-bgColor-disabled": p.surface,
    "control-borderColor-rest": readable(p.border, backgrounds, dark, 3),
    "control-borderColor-hover": readable(p.border, backgrounds, dark, 3),
    "control-borderColor-active": accent,
    "focus-outline-color": accent,
    "selection-bgColor": mix(p.canvas, accent, 0.2),
    "reading-highlight-opacity": "18%",
  };
  const semantic = {
    accent: p.accent,
    success: p.green,
    attention: p.yellow,
    danger: p.red,
    done: p.purple,
    severe: p.orange,
    sponsors: p.pink,
  };
  for (const [role, color] of Object.entries(semantic)) {
    const fg = ink(color);
    tokens[`fgColor-${role}`] = fg;
    tokens[`bgColor-${role}-emphasis`] = fg;
    tokens[`bgColor-${role}-muted`] = mix(p.canvas, color, 0.12);
    tokens[`borderColor-${role}-emphasis`] = fg;
    tokens[`borderColor-${role}-muted`] = mix(p.canvas, color, 0.4);
  }
  const data = {
    blue: p.accent,
    green: p.green,
    lemon: p.yellow,
    orange: p.orange,
    pink: p.pink,
    purple: p.purple,
  };
  for (const [role, color] of Object.entries(data))
    tokens[`data-${role}-color-emphasis`] = ink(color);
  const syntax: Record<string, string> = {
    comment: ink(p.muted),
    constant: ink(p.cyan),
    entity: ink(p.purple),
    "entity-tag": ink(p.green),
    keyword: ink(p.red),
    string: ink(p.green),
    variable: ink(p.orange),
    "storage-modifier-import": ink(p.text),
    "markup-heading": accent,
    "markup-list": ink(p.orange),
    "markup-italic": ink(p.text),
    "markup-bold": ink(p.text),
    "markup-inserted-text": ink(p.green),
    "markup-inserted-bg": tokens["bgColor-success-muted"],
    "markup-deleted-text": ink(p.red),
    "markup-deleted-bg": tokens["bgColor-danger-muted"],
  };
  for (const [role, color] of Object.entries(syntax))
    tokens[`color-prettylights-syntax-${role}`] = color;
  return Object.assign(tokens, p.tokens);
}

export function buildReadingThemes(primerBody: (base: "light" | "dark") => string): string {
  return palettes
    .map((p) => {
      const base = p.name.startsWith("dark") ? "dark" : "light";
      const tokens = Object.entries(readingThemeTokens(p))
        .map(([key, value]) => `  --${key}: ${value};`)
        .join("\n");
      // A single rule also lets standalone page exports remove unused themes.
      return `[data-theme="${p.name}"] {${primerBody(base)}\n${tokens}\n}`;
    })
    .join("\n\n");
}
