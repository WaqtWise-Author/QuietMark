import { parse } from "postcss";

function declarations(body: string): Map<string, string> {
  const tokens = new Map<string, string>();
  parse(`:root {${body}}`).walkDecls((decl) => {
    tokens.set(decl.prop, decl.value);
  });
  return tokens;
}

/** Resolve endpoint aliases before mixing, so an alias does not accidentally
 * read an already-mixed value from the new theme. Non-colour values are left
 * to the original theme (dimensions, shadows, timing and typography). */
function colour(
  value: string,
  tokens: Map<string, string>,
  seen = new Set<string>(),
): string | undefined {
  if (
    /^#(?:[\da-f]{3}|[\da-f]{4}|[\da-f]{6}|[\da-f]{8})$/i.test(value) ||
    /^rgba?\([\d\s.,/%]+\)$/i.test(value) ||
    value === "transparent"
  )
    return value;
  const alias = /^var\((--[\w-]+)\)$/.exec(value)?.[1];
  if (!alias || seen.has(alias)) return undefined;
  seen.add(alias);
  const resolved = tokens.get(alias);
  return resolved === undefined ? undefined : colour(resolved, tokens, seen);
}

/** The actual midpoint of the two installed Primer palettes. Keeping this at
 * build time avoids a second hand-maintained list of text, border and syntax
 * colours. Original endpoint blocks are never changed. */
export function buildBalancedLight(defaultBody: string, highContrastBody: string): string {
  const regular = declarations(defaultBody),
    high = declarations(highContrastBody);
  const overrides: string[] = [];
  for (const [key, value] of regular) {
    const other = high.get(key);
    if (other === undefined || other === value) continue;
    const from = colour(value, regular),
      to = colour(other, high);
    if (from !== undefined && to !== undefined) {
      overrides.push(`  ${key}: color-mix(in srgb, ${from} 50%, ${to} 50%);`);
    }
  }
  return `[data-theme="light_balanced_contrast"] {${defaultBody}\n${overrides.join("\n")}\n}`;
}
