import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, test } from "vitest";
import { t } from "./text";

describe("English text", () => {
  test("always uses bundled English", () => {
    const script = document.createElement("script");
    script.id = "quietmark-i18n";
    script.textContent = JSON.stringify({
      locale: "ja",
      messages: { frontend: { code_copy: { copy_image: "override" } } },
    });
    document.head.append(script);
    try {
      expect(t("frontend.code_copy.copy_image")).toBe("Copy as image");
    } finally {
      script.remove();
    }
  });
  test("substitutes arguments once and preserves missing placeholders", () => {
    expect(t("frontend.zoom.level", { percent: "125" })).toBe("Zoom 125%");
    expect(t("frontend.zoom.level", { percent: "%{percent}" })).toBe("Zoom %{percent}%");
    expect(t("frontend.zoom.level")).toBe("Zoom %{percent}%");
    expect(t("unknown.key")).toBe("unknown.key");
  });
});
describe("English messages", () => {
  function keys(tree: unknown, prefix = ""): string[] {
    return Object.entries(tree as Record<string, unknown>).flatMap(([name, value]) =>
      typeof value === "string" ? [prefix + name] : keys(value, `${prefix}${name}.`),
    );
  }

  function catalog(file: string): unknown {
    return JSON.parse(readFileSync(path.join(import.meta.dirname, file), "utf-8"));
  }

  test("every key the source asks for is in English", () => {
    const english = new Set(keys(catalog("strings.json")));
    const sources = readdirSync(import.meta.dirname).filter(
      (file) => file.endsWith(".ts") && !file.endsWith(".test.ts"),
    );
    const unknown = sources.flatMap((file) => {
      const source = readFileSync(path.join(import.meta.dirname, file), "utf-8");
      return [...source.matchAll(/\bt\("([\w.]+)"/g)]
        .map((match) => match[1])
        .filter((key) => !english.has(key))
        .map((key) => `${file}: ${key}`);
    });
    expect(unknown).toEqual([]);
  });
});
