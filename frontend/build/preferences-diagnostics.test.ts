import { readFileSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

const script = readFileSync(
  "../crates/quietmark/src/components/preferences_window/diagnostics.js",
  "utf8",
);
const globals = window as unknown as {
  interpreter: { run_from_bytes: (...args: unknown[]) => unknown };
  __quietmarkPreferencesDiagnostics?: { dispose: () => void };
};
let reports: Record<string, unknown>[];
let send: ReturnType<typeof vi.fn>;
function install() {
  new Function("dioxus", script)({ send });
}
function rect(height: number) {
  return { width: 880, height, top: 0, left: 0 } as DOMRect;
}

beforeEach(() => {
  vi.useFakeTimers();
  document.body.innerHTML = `<main class="preferences-window"><section class="preferences-page"><div class="preferences-page-body"><nav class="preferences-nav"><button class="nav-tab active"><span>Reading</span></button></nav><div class="preferences-settings"><input value="PRIVATE-SETTING"></div></div></section></main>`;
  document.querySelector(".preferences-window")!.getBoundingClientRect = () => rect(innerHeight);
  document.querySelector(".preferences-page-body")!.getBoundingClientRect = () => rect(innerHeight);
  reports = [];
  send = vi.fn((report) => reports.push(report));
  globals.interpreter = { run_from_bytes: vi.fn(() => "unchanged") };
});
afterEach(() => {
  globals.__quietmarkPreferencesDiagnostics?.dispose();
  vi.useRealTimers();
  document.body.innerHTML = "";
});

describe("Preferences diagnostic isolation", () => {
  test("reports full geometry and detects clipping and a removed root", () => {
    install();
    vi.advanceTimersByTime(20);
    expect(reports[0]).toMatchObject({ event: "mounted", anomaly: false, tabs: 1, controls: 1 });
    document.querySelector(".preferences-page-body")!.getBoundingClientRect = () => rect(100);
    document.dispatchEvent(new Event("change"));
    vi.advanceTimersByTime(1200);
    expect(reports[reports.length - 1]).toMatchObject({
      anomaly: true,
      event: "after-edit-settled",
    });
    document.body.innerHTML = "";
    window.dispatchEvent(new Event("resize"));
    vi.advanceTimersByTime(1200);
    expect(reports[reports.length - 1]).toMatchObject({ root: null, body: null, anomaly: true });
  });
  test("never copies exception text, local paths, URLs or field values", () => {
    const error = new TypeError(
      "Cannot read properties of null: PRIVATE-SETTING C:\\Users\\Private\\file.md",
    );
    error.stack =
      "TypeError: PRIVATE-SETTING\n at functionWithPrivateText (file:///C:/Users/Private/file.md:7:99)\n at https://private.example/token:10:2";
    globals.interpreter.run_from_bytes = () => {
      throw error;
    };
    install();
    expect(() => globals.interpreter.run_from_bytes()).toThrow(error);
    expect(reports[0]).toMatchObject({
      error: {
        name: "TypeError",
        kind: "null-property",
        frames: [
          { line: 7, column: 99 },
          { line: 10, column: 2 },
        ],
      },
    });
    expect(JSON.stringify(reports)).not.toMatch(
      /PRIVATE|Private|private|file:|https:|functionWith/,
    );
    expect(JSON.stringify(reports)).not.toContain("PRIVATE-SETTING");
  });
  test("preserves successful results, receiver and the original thrown object when logging fails", () => {
    const original = new Error("original");
    const run = vi.fn(function (this: unknown, ...args: unknown[]) {
      expect(this).toBe(globals.interpreter);
      if (args[0] === "throw") throw original;
      return args[0];
    });
    globals.interpreter.run_from_bytes = run;
    install();
    send.mockImplementation(() => {
      throw new Error("closed channel");
    });
    expect(globals.interpreter.run_from_bytes(42)).toBe(42);
    try {
      globals.interpreter.run_from_bytes("throw");
      throw new Error("did not throw");
    } catch (error) {
      expect(error).toBe(original);
    }
    expect(() => vi.advanceTimersByTime(20)).not.toThrow();
  });
  test("ignores arbitrary rejection values and throwing exception getters safely", () => {
    install();
    const reason = {
      toString() {
        throw new Error("must not stringify");
      },
    };
    const rejection = new Event("unhandledrejection");
    Object.defineProperty(rejection, "reason", { value: reason });
    window.dispatchEvent(rejection);
    expect(reports[0]).toMatchObject({
      error: { name: "UnknownError", kind: "other", frames: [] },
    });
    let reads = 0;
    const changingName = new Event("unhandledrejection");
    Object.defineProperty(changingName, "reason", {
      value: {
        get name() {
          return reads++ === 0 ? "Error" : "PRIVATE-SETTING";
        },
      },
    });
    window.dispatchEvent(changingName);
    expect(reports[1]).toMatchObject({ error: { name: "Error" } });
    expect(JSON.stringify(reports)).not.toContain("PRIVATE-SETTING");
    Object.defineProperty(reason, "name", {
      get() {
        throw reason;
      },
    });
    expect(() => window.dispatchEvent(rejection)).not.toThrow();
  });
  test("reinstallation removes old listeners, timers and wrappers", () => {
    const run = globals.interpreter.run_from_bytes;
    install();
    install();
    vi.advanceTimersByTime(20);
    expect(reports).toHaveLength(1);
    for (let i = 0; i < 4; i++) document.dispatchEvent(new Event("input"));
    vi.advanceTimersByTime(1200);
    expect(reports.map((report) => report.event)).toEqual([
      "mounted",
      "after-edit",
      "after-edit-settled",
    ]);
    globals.__quietmarkPreferencesDiagnostics!.dispose();
    expect(globals.interpreter.run_from_bytes).toBe(run);
    document.dispatchEvent(new Event("input"));
    vi.advanceTimersByTime(1200);
    expect(reports).toHaveLength(3);
  });
});
