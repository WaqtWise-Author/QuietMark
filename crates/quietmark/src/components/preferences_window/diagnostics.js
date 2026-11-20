// Preferences-only diagnostics. Never serialize field values, document text,
// HTML, raw exception messages/stacks, URLs or filesystem paths.
(() => {
  window.__quietmarkPreferencesDiagnostics?.dispose();
  const listeners = [];
  let settled, later, mounted;
  const listen = (target, name, handler, capture = false) => {
    target.addEventListener(name, handler, capture);
    listeners.push(() => target.removeEventListener(name, handler, capture));
  };
  const rect = (selector) => {
    const element = document.querySelector(selector);
    if (!element) return null;
    const box = element.getBoundingClientRect();
    return {
      width: box.width,
      height: box.height,
      top: box.top,
      left: box.left,
      scrollHeight: element.scrollHeight,
      clientHeight: element.clientHeight,
    };
  };
  const errorMetadata = (error) => {
    const knownNames = [
      "Error",
      "TypeError",
      "ReferenceError",
      "RangeError",
      "SyntaxError",
      "DOMException",
      "SecurityError",
      "NotFoundError",
      "HierarchyRequestError",
    ];
    const rawName = error?.name;
    const name = knownNames.includes(rawName) ? rawName : "UnknownError";
    // Classification is a fixed label; arbitrary rejection values never pass
    // through String() and no text from the exception is sent to Rust.
    const rawMessage = error?.message;
    const message = typeof rawMessage === "string" ? rawMessage : "";
    const kinds = [
      ["Cannot read properties of null", "null-property"],
      ["Cannot read properties of undefined", "undefined-property"],
      ["is not a function", "not-callable"],
      ["insertBefore", "insert-before"],
      ["removeChild", "remove-child"],
      ["appendChild", "append-child"],
    ];
    const kind = kinds.find(([fragment]) => message.includes(fragment))?.[1] ?? "other";
    // Numeric source coordinates are enough to identify minified bundle code.
    // Never retain the frame's function name, path, URL or original text.
    const rawStack = error?.stack;
    const frames =
      typeof rawStack === "string"
        ? rawStack
            .split("\n")
            .slice(1, 9)
            .flatMap((line) => {
              const match = line.match(/:(\d+):(\d+)\)?$/);
              return match ? [{ line: Number(match[1]), column: Number(match[2]) }] : [];
            })
        : [];
    return { name, kind, frames };
  };
  const report = (event, error) => {
    // Instrumentation must never change the interpreter's failure or prevent
    // an input/resize handler from completing, even if the channel is closed.
    try {
      const root = rect(".preferences-window");
      const body = rect(".preferences-page-body");
      dioxus.send({
        event,
        error: error == null ? null : errorMetadata(error),
        viewport: {
          width: innerWidth,
          height: innerHeight,
          scale: devicePixelRatio,
          visualHeight: window.visualViewport?.height ?? null,
        },
        root,
        body,
        nav: rect(".preferences-nav"),
        pane: rect(".preferences-settings"),
        tabs: document.querySelectorAll(".nav-tab").length,
        controls: document.querySelectorAll(".preferences-page input, .preferences-page select")
          .length,
        anomaly: !root || !body || body.height < innerHeight * 0.8,
        ready: document.readyState,
      });
    } catch {
      /* The original application behavior takes priority. */
    }
  };
  listen(window, "error", (event) => report("javascript-error", event.error));
  listen(window, "unhandledrejection", (event) => report("promise-error", event.reason));
  const interpreter = window.interpreter;
  const run = interpreter?.run_from_bytes;
  let wrapped;
  if (typeof run === "function") {
    wrapped = function (...args) {
      try {
        return run.apply(this, args);
      } catch (error) {
        report("mutation-error", error);
        throw error;
      }
    };
    interpreter.run_from_bytes = wrapped;
  }
  const afterEdit = () => {
    clearTimeout(settled);
    clearTimeout(later);
    settled = setTimeout(() => report("after-edit"), 350);
    later = setTimeout(() => report("after-edit-settled"), 1200);
  };
  listen(document, "input", afterEdit, true);
  listen(document, "change", afterEdit, true);
  listen(window, "resize", afterEdit);
  mounted = requestAnimationFrame(() => report("mounted"));
  window.__quietmarkPreferencesDiagnostics = {
    dispose() {
      listeners.forEach((remove) => remove());
      clearTimeout(settled);
      clearTimeout(later);
      cancelAnimationFrame(mounted);
      if (interpreter?.run_from_bytes === wrapped) interpreter.run_from_bytes = run;
      delete window.__quietmarkPreferencesDiagnostics;
    },
  };
})();
