/**
 * What a key is called when the keyboard layout is not a Latin one.
 *
 * A shortcut is written in Latin letters, and `KeyboardEvent.key` says what
 * the layout would type: on an Arabic one the F key says "ب", so Ctrl+F
 * reached nobody. The key itself is still the same F to Windows, which is
 * what every other program goes by, and `keyCode` carries it.
 *
 * The event is renamed once, before any listener has read it, so shortcuts,
 * the recorder in Preferences and the viewer windows all see one name.
 */

/** A `keydown`, as far as naming its key goes. */
export interface LayoutKey {
  key: string;
  keyCode: number;
  ctrlKey: boolean;
  metaKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  /** AltGr is down, which types a character of the layout's own. */
  altGraph: boolean;
  /** Typed where text is being written. */
  editable: boolean;
}

/** The keys that are neither letters nor digits: plain, then with Shift. */
const SYMBOLS: Readonly<Record<number, string>> = {
  186: ";:",
  187: "=+",
  188: ",<",
  189: "-_",
  190: ".>",
  191: "/?",
  192: "`~",
  219: "[{",
  220: "\\|",
  221: "]}",
  222: "'\"",
};

const SHIFTED_DIGITS = ")!@#$%^&*(";

/** The Latin name of the key, or `null` when it already goes by the right one. */
export function latinKey(event: LayoutKey): string | null {
  const { key, keyCode } = event;
  const shortcut = event.ctrlKey || event.metaKey;
  if (event.altKey || event.altGraph || (event.editable && !shortcut)) return null;
  // A letter of any Latin alphabet, and every key with a name ("Enter").
  if (/\p{Script=Latin}/u.test(key)) return null;
  const foreign = /[^\0-\x7f]/.test(key);

  if (keyCode >= 65 && keyCode <= 90) {
    // Shift turns some of an Arabic layout's letters into brackets. Typed
    // alone, a bracket is what was meant; with Ctrl it is the letter's key.
    if (!foreign && !shortcut) return null;
    const letter = String.fromCharCode(keyCode);
    return event.shiftKey ? letter : letter.toLowerCase();
  }
  if (!foreign) return null;
  if (keyCode >= 48 && keyCode <= 57) {
    return event.shiftKey ? SHIFTED_DIGITS[keyCode - 48] : String(keyCode - 48);
  }
  return SYMBOLS[keyCode]?.[event.shiftKey ? 1 : 0] ?? null;
}

function isEditable(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  if (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement) {
    // The recorder's field is read-only while it listens for a key.
    return !target.readOnly;
  }
  return target.isContentEditable;
}

let installed = false;

/** Name every key by its Latin letter from here on, in this window. */
export function setupLayoutKeys(): void {
  if (installed) return;
  installed = true;
  window.addEventListener(
    "keydown",
    (event) => {
      const key = latinKey({
        key: event.key,
        keyCode: event.keyCode,
        ctrlKey: event.ctrlKey,
        metaKey: event.metaKey,
        altKey: event.altKey,
        shiftKey: event.shiftKey,
        altGraph: event.getModifierState("AltGraph"),
        editable: isEditable(event.target),
      });
      if (key !== null) Object.defineProperty(event, "key", { value: key });
    },
    { capture: true },
  );
}
