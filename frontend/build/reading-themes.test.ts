import { describe, expect, test } from "vitest";
import palettes from "./reading-palettes.json" with { type: "json" };
import { contrast, readingThemeTokens } from "./reading-themes";

describe("reading palette accessibility", () => {
  test.each(palettes)("$name keeps normal text, links, controls and code readable", (palette) => {
    const t = readingThemeTokens(palette);
    const surfaces = [
      "bgColor-default",
      "bgColor-muted",
      "bgColor-inset",
      "control-bgColor-hover",
      "control-bgColor-active",
    ];
    const inks = ["fgColor-default", "fgColor-muted", "fgColor-accent"];
    for (const surface of surfaces)
      for (const ink of inks) {
        expect(contrast(t[ink], t[surface]), `${ink} on ${surface}`).toBeGreaterThanOrEqual(4.5);
      }
    expect(contrast(t["fgColor-onEmphasis"], t["bgColor-accent-emphasis"])).toBeGreaterThanOrEqual(
      4.5,
    );
    for (const role of ["accent", "success", "attention", "danger", "done", "severe", "sponsors"]) {
      expect(
        contrast(t[`fgColor-${role}`], t[`bgColor-${role}-muted`]),
        role,
      ).toBeGreaterThanOrEqual(4.5);
    }
    for (const [name, color] of Object.entries(t)) {
      if (name.startsWith("color-prettylights-syntax-") && !name.endsWith("-bg")) {
        expect(contrast(color, t["bgColor-muted"]), name).toBeGreaterThanOrEqual(4.5);
      }
    }
    expect(contrast(t["focus-outline-color"], t["bgColor-default"])).toBeGreaterThanOrEqual(3);
    expect(
      contrast(t["control-borderColor-rest"], t["control-bgColor-rest"]),
    ).toBeGreaterThanOrEqual(3);
  });
});
