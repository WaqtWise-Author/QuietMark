/// Keyboard interceptor for QuietMark keybinding system.
///
/// Intercepts keydown events in the bubble phase, skipping:
/// - IME composition events
/// - Editable element focus (input, textarea, contenteditable)
/// - Reserved OS shortcuts (Cmd+Q, Cmd+C/V/X/A)
///
/// Sends normalized key data to Rust via a registered callback.

/** Key event data sent to Rust side. */
export interface KeyEventData {
  key: string;
  modifiers: number;
  repeat: boolean;
  /** Which of the app's own fields the key was typed into, if any. */
  field?: "search" | "palette";
  /** A transient menu existed when Escape was pressed, before Rust dismisses it. */
  overlayOpen?: boolean;
}

type KeydownCallback = (data: KeyEventData) => void;

/** Modifier bit values matching keyboard-types Modifiers. */
const ALT = 0x01;
const CONTROL = 0x08;
const META = 0x40;
const SHIFT = 0x200;

/**
 * Primary-modifier + key combinations reserved for native OS behavior.
 * These must not be intercepted so the system clipboard (C/V/X), select-all
 * (A), and app-quit (Q) keep working normally. The primary modifier is Cmd on
 * macOS and Ctrl on Windows/Linux (see {@link IS_MAC}).
 *
 * A reserved letter is only swallowed when the active keybinding config does
 * NOT bind it as a bare primary+letter chord (see {@link boundPrimaryKeys}) —
 * otherwise chords like the Emacs `Ctrl+x` prefix or `Ctrl+v` would never reach
 * the engine.
 */
const RESERVED_OS_PRIMARY_KEYS = new Set(["q", "c", "v", "x", "a"]);

/**
 * Lowercased single letters the active config binds as a bare primary-modifier
 * chord (Cmd+letter on macOS, Ctrl+letter on Windows/Linux), in any position of
 * any sequence, in any context. Populated from Rust via
 * {@link setReservedKeyOverrides}; these letters are excluded from reserved-key
 * swallowing so bound chords reach the keybinding engine.
 */
let boundPrimaryKeys = new Set<string>();

/** Inputs for {@link shouldSwallowReservedKey} (pure, host-independent). */
export interface ReservedKeyDecision {
  key: string;
  ctrlKey: boolean;
  metaKey: boolean;
  altKey: boolean;
  boundPrimaryKeys: ReadonlySet<string>;
}

/**
 * Decide whether a keydown is an OS-reserved primary+letter chord that must be
 * swallowed (not forwarded to the keybinding engine) to preserve native
 * clipboard / select-all / quit behavior.
 *
 * The reserved gate is per-letter, so the config-aware override is per-letter
 * too: a letter the config binds as a bare primary+letter chord is never
 * swallowed. Only fires for exactly the primary modifier (no secondary/Alt);
 * a Super/Windows key press reads as the secondary modifier off macOS and so is
 * never swallowed.
 */
export function shouldSwallowReservedKey(input: ReservedKeyDecision): boolean {
  const { key, ctrlKey, metaKey, altKey } = input;
  const primaryPressed = ctrlKey;
  const secondaryPressed = metaKey;
  if (!primaryPressed || secondaryPressed || altKey) return false;
  const baseKey = key.toLowerCase();
  if (!RESERVED_OS_PRIMARY_KEYS.has(baseKey)) return false;
  return !input.boundPrimaryKeys.has(baseKey);
}

/** The OS task switcher owns Alt+Tab; never send it to app keybindings. */
export function isTaskSwitcherShortcut(key: string, altKey: boolean): boolean {
  return altKey && key === "Tab";
}

/** Minimum mouse movement (px) to switch from keyboard to mouse mode. */
const MOUSE_MOVE_THRESHOLD_SQ = 5 * 5;

let currentCallback: KeydownCallback | null = null;
let composing = false;
let paused = false;
let isKeyboardMode = false;
let lastMouseX = 0;
let lastMouseY = 0;
let mouseAnchorX = 0;
let mouseAnchorY = 0;
const capturedFullScreenEscapes = new WeakSet<KeyboardEvent>();

function isFullScreenEscape(e: KeyboardEvent): boolean {
  return (
    e.key === "Escape" &&
    !e.ctrlKey &&
    !e.metaKey &&
    !e.altKey &&
    !e.shiftKey &&
    document.querySelector(".main-area.distraction-free") !== null
  );
}

function isEditableElement(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return true;
  if (target.isContentEditable) return true;
  return false;
}

/**
 * Which of the app's own fields the keystroke is in, if any.
 *
 * These two forward their keys to the bindings — the keys that move through a
 * list of results are bindings like any other — and the engine answers a bare
 * key there out of that field's own bindings only, so what is typed stays
 * typing.
 */
function fieldOf(target: EventTarget | null): "search" | "palette" | undefined {
  if (!(target instanceof HTMLElement)) return undefined;
  if (target.classList.contains("search-input")) return "search";
  if (target.classList.contains("palette-input")) return "palette";
  return undefined;
}

function buildModifiers(e: KeyboardEvent): number {
  let mods = 0;
  if (e.altKey) mods |= ALT;
  if (e.ctrlKey) mods |= CONTROL;
  if (e.metaKey) mods |= META;
  if (e.shiftKey) mods |= SHIFT;
  return mods;
}

/**
 * Whether an input method has taken this keystroke, so the keybindings must
 * not also have it.
 *
 * A composition in progress is the clear case, and `compositionstart` is what
 * `composing` tracks. But that event arrives *after* the keydown that began
 * the composition, so the flag is one keystroke late — and that keystroke is
 * the input method's own: SKK's Ctrl+J, its mode letters. `keyCode === 229` is
 * the event saying so a keystroke earlier.
 *
 * Only where there is something to compose into. Some input methods report 229
 * for every key while they are merely *selected*, whatever mode they are in,
 * so reading it over the document would hand an input method every keystroke
 * in the window and leave the reader with no keybindings at all.
 */
export function inputMethodHasKey(e: {
  composing: boolean;
  isComposing: boolean;
  keyCode: number;
  editable: boolean;
}): boolean {
  if (e.composing || e.isComposing) {
    return true;
  }
  return e.editable && e.keyCode === IME_KEY_CODE;
}

/** What a `keydown` reports for a key its input method has taken. */
const IME_KEY_CODE = 229;

function handleKeydown(e: KeyboardEvent): void {
  if (paused && !isFullScreenEscape(e)) return;
  if (!currentCallback) return;
  const editable = isEditableElement(e.target);
  if (inputMethodHasKey({ composing, isComposing: e.isComposing, keyCode: e.keyCode, editable })) {
    return;
  }
  const field = fieldOf(e.target);
  const key = e.key;
  const fullScreenKey = key === "F11" && !e.ctrlKey && !e.metaKey && !e.altKey && !e.shiftKey;
  const fullScreenEscape = isFullScreenEscape(e);
  if (editable && !field && !fullScreenKey && !fullScreenEscape) return;
  // Find navigation belongs to the reader, not WebView2's browser Find UI.
  if (key === "F3" && !e.ctrlKey && !e.metaKey && !e.altKey) {
    e.preventDefault();
  }
  if (fullScreenKey || fullScreenEscape) {
    // The native window owns full screen, including while an input has focus.
    // Do not let WebView2 independently enter its browser full-screen mode.
    e.preventDefault();
  }

  // The full-screen disclosure is a real button: Space/Enter activate it
  // normally. Once the Contents keyboard cursor is on a row, Enter belongs
  // to that row instead, without also clicking the focused disclosure.
  if (
    e.target instanceof Element &&
    e.target.closest(".contents-gutter-toggle") &&
    !e.ctrlKey &&
    !e.metaKey &&
    !e.altKey &&
    !e.shiftKey &&
    (key === "Enter" || key === " ")
  ) {
    if (key !== "Enter" || !document.querySelector(".contents-toc.open .keyboard-focused")) return;
    e.preventDefault();
  }

  // Native buttons own their activation, except the Contents cursor case above.
  const bare = !e.ctrlKey && !e.metaKey && !e.altKey && !e.shiftKey;
  const button = e.target instanceof Element ? e.target.closest("button") : null;
  if (bare && button && (key === "Enter" || key === " ") && !e.defaultPrevented) {
    return;
  }
  // The tab strip and its menu implement their own roving keyboard focus.
  if (button && !e.ctrlKey && !e.metaKey && !e.altKey) {
    if (
      button.matches(".tab-select") &&
      (["ArrowLeft", "ArrowRight", "Home", "End", "ContextMenu"].includes(key) ||
        (key === "F10" && e.shiftKey))
    )
      return;
    if (
      button.matches(".tab-menu-item") &&
      ["ArrowUp", "ArrowDown", "Home", "End", "Escape"].includes(key)
    )
      return;
  }

  // Alt+Tab belongs to the Windows task switcher, not the app keybinding
  // engine. Leave the event untouched so the OS can switch windows.
  if (isTaskSwitcherShortcut(key, e.altKey)) return;

  // Skip modifier-only key presses
  if (key === "Control" || key === "Shift" || key === "Alt" || key === "Meta") {
    return;
  }

  // Skip OS-reserved shortcuts (primary+Q/C/V/X/A) unless the config binds
  // them — handled natively. All other primary+Key combos are processed by the
  // keybinding engine. The primary modifier is Cmd on macOS and Ctrl elsewhere.
  if (
    shouldSwallowReservedKey({
      key,
      ctrlKey: e.ctrlKey,
      metaKey: e.metaKey,
      altKey: e.altKey,
      boundPrimaryKeys,
    })
  ) {
    return;
  }

  const modifiers = buildModifiers(e);

  if (!isKeyboardMode) {
    isKeyboardMode = true;
    mouseAnchorX = lastMouseX;
    mouseAnchorY = lastMouseY;
    document.body.classList.add("keyboard-navigating");
    // Re-show content cursor when switching from mouse to keyboard mode
    window.QuietMark?.contentCursor?.show?.();
  }
  const overlayOpen =
    key === "Escape" &&
    document.querySelector(".context-menu, .breadcrumb-menu, .theme-selector-dropdown") !== null;
  currentCallback({
    key,
    modifiers,
    repeat: e.repeat,
    field,
    ...(overlayOpen ? { overlayOpen: true } : {}),
  });
}

function handleCompositionStart(): void {
  composing = true;
}

function handleCompositionEnd(): void {
  composing = false;
}

/** Register a callback for keydown events. */
export function onKeydown(callback: KeydownCallback): void {
  currentCallback = callback;
}

/**
 * Replace the set of letters the active config binds as a bare primary-modifier
 * chord, excluding them from OS-reserved swallowing (see
 * {@link shouldSwallowReservedKey}).
 *
 * Called from Rust whenever the keybinding config changes. Each entry is a
 * single lowercase letter produced by `reserved_key_overrides` on the Rust side.
 */
export function setReservedKeyOverrides(keys: string[]): void {
  boundPrimaryKeys = new Set(keys.map((k) => k.toLowerCase()));
}

/** Pause interceptor (e.g., during key recording in Preferences). */
export function pause(): void {
  paused = true;
}

/** Resume interceptor after pause. */
export function resume(): void {
  paused = false;
}

/** Set up the keyboard interceptor (call once during init). */
export function setup(): void {
  // A field or popover may stop bubbling. Full-screen Escape must still
  // reach the native window, exactly once, before that happens.
  document.addEventListener(
    "keydown",
    (event) => {
      if (isFullScreenEscape(event)) {
        capturedFullScreenEscapes.add(event);
        handleKeydown(event);
      }
    },
    { capture: true },
  );
  document.addEventListener("keydown", (event) => {
    if (!capturedFullScreenEscapes.has(event)) handleKeydown(event);
  });
  document.addEventListener("compositionstart", handleCompositionStart);
  document.addEventListener("compositionend", handleCompositionEnd);

  // Input mode tracking: switch between keyboard and mouse modes.
  // Keyboard mode: show content cursor, disable hover on interactive blocks.
  // Mouse mode: hide content cursor, enable normal hover behavior.
  // Requires intentional mouse movement (>5px) to avoid accidental switches.
  document.addEventListener(
    "mousemove",
    (e: MouseEvent) => {
      lastMouseX = e.clientX;
      lastMouseY = e.clientY;
      if (!isKeyboardMode) return;
      const dx = e.clientX - mouseAnchorX;
      const dy = e.clientY - mouseAnchorY;
      if (dx * dx + dy * dy < MOUSE_MOVE_THRESHOLD_SQ) return;
      isKeyboardMode = false;
      document.body.classList.remove("keyboard-navigating");
    },
    { passive: true },
  );
}
