import { defineConfig, type Plugin } from "vite";
import path from "path";
import fs from "fs";

import icons from "./icons.json" with { type: "json" };
import { writeIfChanged } from "./build/write-if-changed.ts";
import { buildReadingThemes } from "./build/reading-themes.ts";
import { buildBalancedLight } from "./build/balanced-light.ts";

function iconSpritePlugin(): Plugin {
  return {
    name: "icon-sprite-generator",
    buildStart() {
      const outlineDir = path.join(import.meta.dirname, "node_modules/@tabler/icons/icons/outline");
      const filledDir = path.join(import.meta.dirname, "node_modules/@tabler/icons/icons/filled");

      const outputPath = path.join(import.meta.dirname, "public/icons/tabler-sprite.svg");
      const symbols = icons
        .map((name) => {
          // Check if this is a filled icon (e.g., "star-filled" -> filled/star.svg)
          const isFilled = name.endsWith("-filled");
          const iconName = isFilled ? name.replace(/-filled$/, "") : name;
          const iconsDir = isFilled ? filledDir : outlineDir;

          const svgPath = path.join(iconsDir, `${iconName}.svg`);
          const svg = fs.readFileSync(svgPath, "utf-8");
          const content = svg
            .replace(/<svg[^>]*>/, "")
            .replace(/<\/svg>/, "")
            .trim();

          // Filled icons need fill & stroke attributes (lost when stripping <svg> wrapper)
          const attrs = isFilled ? ` fill="currentColor" stroke="none" stroke-width="0"` : "";

          return `  <symbol id="tabler-${name}" viewBox="0 0 24 24"${attrs}>${content}</symbol>`;
        })
        .join("\n");

      const sprite = `<svg xmlns="http://www.w3.org/2000/svg" style="display: none">${symbols}</svg>`;

      writeIfChanged(outputPath, sprite);
    },
  };
}

/**
 * Re-scope Primer's theme token files onto QuietMark's `data-theme` attribute.
 *
 * Upstream each theme is keyed by the pair GitHub's own markup carries —
 * `[data-color-mode="dark"][data-dark-theme="dark_dimmed"]` and an `auto`
 * variant guarded by `prefers-color-scheme`. QuietMark resolves `auto` itself and
 * names the theme it wants outright, and a light theme has to be selectable
 * as the dark-mode theme (GitHub allows that too), which those selectors
 * cannot express: `light.css` only ever matches `data-light-theme`. So the
 * first block of each file is lifted onto `[data-theme="<name>"]` and the
 * `prefers-color-scheme` duplicate is dropped.
 *
 * Every theme a user can choose is emitted, so the set the app offers is
 * decided by the Rust side alone.
 */
export function primerThemesPlugin(): Plugin {
  return {
    name: "primer-theme-generator",
    buildStart() {
      writePrimerThemes();
    },
  };
}

const themesDir = path.join(
  import.meta.dirname,
  "node_modules/@primer/primitives/dist/css/functional/themes",
);

/** Where the generated stylesheet lands; `style/main.css` imports it. */
const primerThemesPath = path.join(import.meta.dirname, "style/generated/primer-themes.css");

/** Generate the stylesheet and write it, leaving an unchanged file untouched. */
export function writePrimerThemes(): string {
  const css = buildPrimerThemes();
  writeIfChanged(primerThemesPath, css);
  return css;
}

function buildPrimerThemes(): string {
  const blocks = fs
    .readdirSync(themesDir)
    .filter((file) => file.endsWith(".css"))
    .map((file) => [path.basename(file, ".css").replace(/-/g, "_"), file] as const)
    .filter(([name]) => !isForcedContrastPairing(name))
    .sort()
    .map(([name, file]) => {
      const css = fs.readFileSync(path.join(themesDir, file), "utf-8");
      // The attribute is named on `<html>`, so this one selector reaches the
      // root — whose own tokens the page scrollbar and the canvas behind the
      // document resolve against — and everything below inherits.
      const selectors = [`[data-theme="${name}"]`];
      // `light` doubles as the fallback for markup that names no theme. The
      // `:not()` is what makes it a fallback: the attribute is on the root
      // element, so a bare `:root` would match the very element a theme block
      // is meant to paint, at the same specificity, and the blocks that sort
      // after it would win over the theme actually named.
      if (name === "light") selectors.unshift(":root:not([data-theme])");
      return `${selectors.join(",\n")} {${firstBlockBody(css, file)}}`;
    });

  const reading = buildReadingThemes((base) => {
    const file = `${base}.css`;
    return firstBlockBody(fs.readFileSync(path.join(themesDir, file), "utf-8"), file);
  });
  const primerBody = (file: string): string =>
    firstBlockBody(fs.readFileSync(path.join(themesDir, file), "utf-8"), file);
  const balanced = buildBalancedLight(
    primerBody("light.css"),
    primerBody("light-high-contrast.css"),
  );
  return blocks.join("\n\n") + "\n\n" + reading + "\n\n" + balanced + "\n";
}

/**
 * Whether a theme is one GitHub swaps in for another when the operating
 * system asks for more contrast (`dark_dimmed_high_contrast` and the
 * colour-vision pairings) rather than one a user picks. QuietMark never names one,
 * so its tokens would be dead weight in the bundle.
 */
function isForcedContrastPairing(name: string): boolean {
  return (
    name.endsWith("_high_contrast") &&
    name !== "light_high_contrast" &&
    name !== "dark_high_contrast"
  );
}

/** The declarations of a stylesheet's first rule, braces excluded. */
function firstBlockBody(css: string, file: string): string {
  const start = css.indexOf("{");
  if (start === -1) throw new Error(`${file}: no rule to re-scope`);

  let depth = 0;
  for (let i = start; i < css.length; i++) {
    if (css[i] === "{") depth++;
    else if (css[i] === "}" && --depth === 0) return css.slice(start + 1, i);
  }
  throw new Error(`${file}: unterminated rule`);
}

/**
 * Copy the finished bundle into the crates that embed it.
 *
 * The Rust side cannot read the bundle from `dist/` directly: Dioxus'
 * `asset!()` refuses paths outside its own crate, and a crate published to
 * crates.io cannot ship files from outside its directory either. So every
 * consumer keeps its own copy under `assets/frontend/`, and this plugin
 * refreshes those copies after each build, including every rebuild in watch
 * mode, so `dx serve` picks the change up.
 *
 * A production build replaces the copies wholesale so nothing stale ships; a
 * development build only overwrites, matching `emptyOutDir` below.
 */
interface BundleConsumer {
  /** Directory that receives the copy. */
  dir: string;
  /** Files to copy from `dist/`; everything when omitted. */
  files?: string[];
}

/**
 * A bundle is built per environment and the environments run one after
 * another, so this hook fires once per build with only that build's output in
 * `dist/`. A file a later build has yet to write is skipped rather than
 * copied, and a production run empties each consumer first — once, before the
 * first build's copy — so nothing an environment stopped emitting survives
 * there. A name that is never emitted therefore goes missing rather than
 * going stale, and the Rust side, which embeds these by name, fails to
 * compile.
 */
function syncBundlePlugin(consumers: BundleConsumer[], replace: boolean): Plugin {
  let outDir = "";
  const emptied = new Set<string>();
  return {
    name: "sync-bundle-to-consumers",
    apply: "build",
    configResolved(config) {
      outDir = path.resolve(config.root, config.build.outDir);
    },
    closeBundle() {
      for (const { dir, files } of consumers) {
        if (replace && !emptied.has(dir)) {
          fs.rmSync(dir, { recursive: true, force: true });
          emptied.add(dir);
        }
        fs.mkdirSync(dir, { recursive: true });
        if (files) {
          for (const file of files) {
            const source = path.join(outDir, file);
            if (!fs.existsSync(source)) {
              continue;
            }
            const destination = path.join(dir, file);
            // A listed file may sit in a subdirectory of its own (the icon
            // sprite does), which `replace` above has just removed.
            fs.mkdirSync(path.dirname(destination), { recursive: true });
            fs.copyFileSync(source, destination);
          }
        } else {
          fs.cpSync(outDir, dir, { recursive: true });
        }
      }
    },
  };
}

/** Crates that embed the bundle. */
const bundleConsumers: BundleConsumer[] = [
  // The app compiles in the ES module and the stylesheet and serves them from
  // its own protocol; the sprite it writes into each window's document. Naming
  // these three keeps the page's bundles, listed below, out of a binary that
  // already carries everything they hold.
  {
    dir: path.resolve(import.meta.dirname, "../crates/quietmark/assets/frontend"),
    files: ["main.js", "main.css", "icons/tabler-sprite.svg"],
  },
];

export default defineConfig(({ mode }) => {
  // An explicit output directory disables copying into desktop assets.
  const outDir = process.env.VITE_OUT_DIR || path.resolve(import.meta.dirname, "dist");
  const consumers = process.env.VITE_OUT_DIR ? [] : bundleConsumers;
  const production = mode === "production";

  return {
    base: "/assets/frontend/",
    root: ".",
    plugins: [iconSpritePlugin(), primerThemesPlugin(), syncBundlePlugin(consumers, production)],
    build: {
      lib: {
        entry: path.resolve(import.meta.dirname, "src/main.ts"),
        formats: ["es"],
        fileName: () => "main.js",
      },
      outDir,
      // In dev mode, keep existing files for incremental updates
      // In production, clean the directory to avoid shipping stale artifacts
      emptyOutDir: production,
      cssCodeSplit: false,
      rollupOptions: {
        output: {
          // The desktop embeds a single self-contained JavaScript bundle.
          codeSplitting: false,
          assetFileNames: ({ names }) => {
            if (names.some((n) => n.endsWith(".css"))) return "main.css";
            return "[name][extname]";
          },
        },
      },
    },
  };
});
