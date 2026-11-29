import type { ReactNode } from "react";
import { ThemeProvider } from "./theme-provider";
import { ThemeSelect } from "./theme-select";

type DesktopShellProps = {
  title: string;
  introduction?: string;
  children?: ReactNode;
};

export function DesktopShell({
  title,
  introduction,
  children,
}: DesktopShellProps) {
  return (
    <ThemeProvider>
      <main className="mx-auto flex min-h-screen max-w-4xl items-center px-8 py-12">
        <section
          aria-labelledby="desktop-heading"
          className="w-full rounded-md border border-control bg-surface p-10"
        >
          <h1 id="desktop-heading" className="text-3xl font-bold">
            {title}
          </h1>
          {introduction && <p className="mt-3 text-lg">{introduction}</p>}
          <div className="mt-8 flex flex-wrap items-center gap-4">
            <ThemeSelect />
            {children}
          </div>
        </section>
      </main>
    </ThemeProvider>
  );
}
