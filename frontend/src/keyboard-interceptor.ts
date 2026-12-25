/// Keyboard interceptor for QuietMark's shortcuts.
///
/// Hears keydown events in the bubble phase, skipping:
/// - IME composition events
/// - Editable element focus (input, textarea, contenteditable)
/// - The clipboard and select-all keys (Ctrl+C/V/X/A)
///
/// Sends normalized key data to Rust via a registered callback; which keys
/// are shortcuts, and what each does, is decided there.

/** Key event data sent to Rust side. */
export interface KeyEventData {
  key: string;
  modifiers: number;
  repeat: boolean;
  /** Whether the key was typed into the search field. */
  inSearchField: boolean;
}

type KeydownCallback = (data: KeyEventData) => void;

/** Modifier bit values matching keyboard-types Modifiers. */
const ALT = 0x01;
const CONTROL = 0x08;
const META = 0x40;
const SHIFT = 0x200;

const EDITING_KEYS = new Set(["c", "v", "x", "a"]);

/** Whether this is Ctrl+C, V, X or A, which the browser itself carries out. */
export function isEditingShortcut(
  e: Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "altKey">,
): boolean {
  return e.ctrlKey && !e.metaKey && !e.altKey && EDITING_KEYS.has(e.key.toLowerCase());
}

/** Minimum mouse movement (px) to switch from keyboard to mouse mode. */
const MOUSE_MOVE_THRESHOLD_SQ = 5 * 5;

let currentCallback: KeydownCallback | null = null;
let composing = false;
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
 * Whether the keystroke is in the search field, the one field that has
 * shortcuts of its own: Enter moves through what it found.
 */
function isSearchField(target: EventTarget | null): boolean {
  return target instanceof HTMLElement && target.classList.contains("search-input");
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
 * Whether an input method has taken this keystroke, so the shortcuts must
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
 * in the window and leave the reader with no shortcuts at all.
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
  // Windows owns task switching, including reverse and persistent switching.
  // If WebView2 delivers the chord, leave it untouched and out of the shortcuts.
  if (e.altKey && (e.key === "Tab" || e.code === "Tab")) return;
  if (!currentCallback) return;
  const editable = isEditableElement(e.target);
  if (inputMethodHasKey({ composing, isComposing: e.isComposing, keyCode: e.keyCode, editable })) {
    return;
  }
  const inSearchField = isSearchField(e.target);
  const key = e.key;
  const fullScreenKey = key === "F11" && !e.ctrlKey && !e.metaKey && !e.altKey && !e.shiftKey;
  const fullScreenEscape = isFullScreenEscape(e);
  if (editable && !inSearchField && !fullScreenKey && !fullScreenEscape) return;
  if (fullScreenKey || fullScreenEscape) {
    // The native window owns full screen, including while an input has focus.
    // Do not let WebView2 independently enter its browser full-screen mode.
    e.preventDefault();
  }

  // Native buttons own their activation.
  const bare = !e.ctrlKey && !e.metaKey && !e.altKey && !e.shiftKey;
  const button = e.target instanceof Element ? e.target.closest("button") : null;
  if (bare && button && (key === "Enter" || key === " ")) {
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

  // Skip modifier-only key presses
  if (key === "Control" || key === "Shift" || key === "Alt" || key === "Meta") {
    return;
  }

  if (isEditingShortcut(e)) return;

  const modifiers = buildModifiers(e);

  if (!isKeyboardMode) {
    isKeyboardMode = true;
    mouseAnchorX = lastMouseX;
    mouseAnchorY = lastMouseY;
    document.body.classList.add("keyboard-navigating");
  }
  currentCallback({ key, modifiers, repeat: e.repeat, inSearchField });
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

  // A window switch may move the matching compositionend to another surface.
  window.addEventListener("blur", () => {
    composing = false;
  });

  // Input mode tracking: switch between keyboard and mouse modes.
  // Keyboard mode: disable hover on interactive blocks.
  // Mouse mode: enable normal hover behavior.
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
