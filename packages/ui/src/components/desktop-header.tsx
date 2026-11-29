import { Cross } from "lucide-react";
import { ThemeSelect } from "./theme-select";

export function DesktopHeader({ title }: { title: string }) {
  return (
    <header className="border-b border-line bg-surface">
      <div className="mx-auto flex max-w-7xl flex-wrap items-center justify-between gap-4 px-6 py-4">
        <div className="flex items-center gap-3">
          <span className="grid size-10 shrink-0 place-items-center rounded-md bg-accent text-fg-on-accent">
            <Cross aria-hidden="true" className="size-5" />
          </span>
          <h1 className="text-base font-bold">{title}</h1>
        </div>
        <ThemeSelect />
      </div>
    </header>
  );
}
