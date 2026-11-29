"use client";

import { fa } from "../i18n/fa";
import { Button } from "./button";
import { DesktopShell } from "./desktop-shell";

export function DesktopError({ reset }: { reset: () => void }) {
  return (
    <html lang="fa" dir="rtl">
      <head>
        <title>{fa.unexpectedError}</title>
      </head>
      <body>
        <DesktopShell title={fa.unexpectedError}>
          <Button onClick={reset}>{fa.tryAgain}</Button>
        </DesktopShell>
      </body>
    </html>
  );
}
