/** English interface text for app windows and exported pages. */
import english from "./strings.json";
type Tree = { [key: string]: string | Tree };
function lookup(tree: Tree, key: string): string | undefined {
  let node: string | Tree | undefined = tree;
  for (const part of key.split(".")) {
    if (typeof node !== "object") return undefined;
    node = node[part];
  }
  return typeof node === "string" ? node : undefined;
}

/** Substitute named values once, keeping missing values visible. */
export function t(key: string, args: Record<string, string> = {}): string {
  const text = lookup(english, key) ?? key;
  return text.replace(/%\{(\w+)\}/g, (whole, name: string) => args[name] ?? whole);
}
