/**
 * Controllable `window.matchMedia` stub for jsdom, which does not implement it.
 * Only the two `prefers-color-scheme` queries are modelled, which is all the
 * ThemeProvider needs.
 */

type ChangeListener = (event: MediaQueryListEvent) => void;

const listeners = new Set<ChangeListener>();
let prefersDark = false;

function matchesQuery(query: string): boolean {
  const normalized = query.replace(/\s+/g, "").toLowerCase();
  if (normalized.includes("prefers-color-scheme:dark")) return prefersDark;
  if (normalized.includes("prefers-color-scheme:light")) return !prefersDark;
  return false;
}

export function setPrefersDark(value: boolean): void {
  prefersDark = value;
  const event = {
    matches: value,
    media: "(prefers-color-scheme: dark)",
  } as MediaQueryListEvent;
  for (const listener of listeners) listener(event);
}

export function resetPrefersDark(): void {
  prefersDark = false;
  listeners.clear();
}

export function installMatchMedia(): void {
  window.matchMedia = (query: string): MediaQueryList => {
    const mediaQueryList = {
      get matches() {
        return matchesQuery(query);
      },
      media: query,
      onchange: null,
      addEventListener: (_type: string, listener: ChangeListener | null) => {
        if (listener) listeners.add(listener);
      },
      removeEventListener: (_type: string, listener: ChangeListener | null) => {
        if (listener) listeners.delete(listener);
      },
      addListener: (listener: ChangeListener) => listeners.add(listener),
      removeListener: (listener: ChangeListener) => listeners.delete(listener),
      dispatchEvent: () => true,
    };
    return mediaQueryList as unknown as MediaQueryList;
  };
}
