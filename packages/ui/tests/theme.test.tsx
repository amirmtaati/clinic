import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it } from "vitest";
import { ThemeProvider, ThemeSelect } from "../src";
import { fa } from "../src/i18n/fa";
import { setPrefersDark } from "./match-media";

afterEach(() => window.localStorage.clear());

it("follows the system, switches immediately, and remembers a manual choice", async () => {
  const view = render(
    <ThemeProvider>
      <ThemeSelect />
    </ThemeProvider>,
  );
  expect(document.documentElement).toHaveAttribute("data-theme", "light");

  act(() => setPrefersDark(true));
  expect(document.documentElement).toHaveAttribute("data-theme", "dark");

  const select = screen.getByRole("combobox", { name: fa.theme });
  await userEvent.selectOptions(select, "light");
  expect(document.documentElement).toHaveAttribute("data-theme", "light");

  view.unmount();
  const reopened = render(
    <ThemeProvider>
      <ThemeSelect />
    </ThemeProvider>,
  );
  expect(screen.getByRole("combobox")).toHaveValue("light");
  expect(document.documentElement).toHaveAttribute("data-theme", "light");

  await userEvent.selectOptions(screen.getByRole("combobox"), "system");
  expect(document.documentElement).toHaveAttribute("data-theme", "dark");
  reopened.unmount();
  expect(document.documentElement).not.toHaveAttribute("data-theme");
});

it("applies a theme saved by another window after a local choice", async () => {
  render(
    <ThemeProvider>
      <ThemeSelect />
    </ThemeProvider>,
  );

  await userEvent.selectOptions(screen.getByRole("combobox"), "light");

  act(() => {
    window.localStorage.setItem("clinic.theme", "dark");
    window.dispatchEvent(new StorageEvent("storage", { key: "clinic.theme" }));
  });

  expect(screen.getByRole("combobox")).toHaveValue("dark");
  expect(document.documentElement).toHaveAttribute("data-theme", "dark");
});
