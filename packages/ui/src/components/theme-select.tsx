"use client";

import { fa } from "../i18n/fa";
import { useTheme } from "./theme-provider";

export function ThemeSelect() {
  const { theme, setTheme } = useTheme();

  return (
    <label className="inline-flex items-center gap-2 font-medium">
      <span>{fa.theme}</span>
      <select
        className="rounded-md border border-control bg-surface px-3 py-2 text-fg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
        value={theme}
        onChange={(event) => {
          const value = event.currentTarget.value;
          if (value === "light" || value === "dark" || value === "system")
            setTheme(value);
        }}
      >
        <option value="light">{fa.light}</option>
        <option value="dark">{fa.dark}</option>
        <option value="system">{fa.system}</option>
      </select>
    </label>
  );
}
