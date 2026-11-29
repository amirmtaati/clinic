"use client";

import { DirectionProvider } from "@radix-ui/react-direction";
import {
  createContext,
  useContext,
  useLayoutEffect,
  useState,
  useSyncExternalStore,
  type ReactNode,
} from "react";

const STORAGE_KEY = "clinic.theme";
const THEME_CHANGED = "clinic-theme-changed";
const DARK_QUERY = "(prefers-color-scheme: dark)";

type Theme = "light" | "dark" | "system";

const ThemeContext = createContext<{
  theme: Theme;
  setTheme: (theme: Theme) => void;
} | null>(null);

function readStoredTheme(): Theme {
  try {
    const saved = window.localStorage.getItem(STORAGE_KEY);
    if (saved === "light" || saved === "dark") return saved;
  } catch {
    // Theme switching still works for the current session when storage is unavailable.
  }

  return "system";
}

function subscribeToStoredTheme(onChange: () => void) {
  window.addEventListener("storage", onChange);
  window.addEventListener(THEME_CHANGED, onChange);
  return () => {
    window.removeEventListener("storage", onChange);
    window.removeEventListener(THEME_CHANGED, onChange);
  };
}

function subscribeToColorScheme(onChange: () => void) {
  const media = window.matchMedia(DARK_QUERY);
  media.addEventListener("change", onChange);
  return () => media.removeEventListener("change", onChange);
}

export function ThemeProvider({ children }: { children: ReactNode }) {
  const storedTheme = useSyncExternalStore<Theme>(
    subscribeToStoredTheme,
    readStoredTheme,
    () => "system",
  );
  const [sessionTheme, setSessionTheme] = useState<Theme>();
  const theme = sessionTheme ?? storedTheme;
  const prefersDark = useSyncExternalStore(
    subscribeToColorScheme,
    () => window.matchMedia(DARK_QUERY).matches,
    () => false,
  );
  const resolved =
    theme === "system" ? (prefersDark ? "dark" : "light") : theme;

  useLayoutEffect(() => {
    const root = document.documentElement;
    const previous = root.getAttribute("data-theme");
    root.setAttribute("data-theme", resolved);

    return () => {
      if (previous === null) root.removeAttribute("data-theme");
      else root.setAttribute("data-theme", previous);
    };
  }, [resolved]);

  function setTheme(next: Theme) {
    try {
      window.localStorage.setItem(STORAGE_KEY, next);
      setSessionTheme(undefined);
      window.dispatchEvent(new Event(THEME_CHANGED));
    } catch {
      setSessionTheme(next);
    }
  }

  return (
    <DirectionProvider dir="rtl">
      <ThemeContext.Provider value={{ theme, setTheme }}>
        {children}
      </ThemeContext.Provider>
    </DirectionProvider>
  );
}

export function useTheme() {
  const value = useContext(ThemeContext);
  if (!value)
    throw new Error("ThemeSelect must be rendered inside ThemeProvider");
  return value;
}
