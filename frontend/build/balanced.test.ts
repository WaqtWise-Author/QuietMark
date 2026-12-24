import { describe, expect, test } from "vitest";
import { buildBalanced } from "./balanced";

describe("balanced contrast palettes", () => {
  test("keeps white and geometry, while mixing text and both endpoint aliases", () => {
    const normal =
      "--bg: #ffffff; --text: #1f2328; --border: var(--text); --syntax: var(--ink); --ink: #aabbcc; --width: 1px;";
    const high =
      "--bg: #ffffff; --text: #010409; --border: #454c54; --syntax: var(--ink); --ink: #112233; --width: 2px;";
    const css = buildBalanced("light_balanced_contrast", normal, high);
    expect(css).toContain('[data-theme="light_balanced_contrast"]');
    expect(css).toContain("--bg: #ffffff;");
    expect(css).toContain("--width: 1px;");
    expect(css).not.toContain("--width: 2px");
    expect(css).toContain("--text: color-mix(in srgb, #1f2328 50%, #010409 50%)");
    expect(css).toContain("--border: color-mix(in srgb, #1f2328 50%, #454c54 50%)");
    expect(css).toContain("--syntax: var(--ink)");
    expect(css).toContain("--ink: color-mix(in srgb, #aabbcc 50%, #112233 50%)");
  });

  test("handles alpha colours and declines unresolved or cyclic aliases", () => {
    const css = buildBalanced(
      "dark_balanced_contrast",
      "--border: #d1d9e0b3; --cycle: var(--cycle); --missing: var(--absent);",
      "--border: #454c54; --cycle: #000000; --missing: #000000;",
    );
    expect(css).toContain("--border: color-mix(in srgb, #d1d9e0b3 50%, #454c54 50%)");
    expect(css).not.toContain("--cycle: color-mix");
    expect(css).not.toContain("--missing: color-mix");
  });
});
