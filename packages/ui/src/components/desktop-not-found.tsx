import { fa } from "../i18n/fa";
import { Button } from "./button";
import { DesktopShell } from "./desktop-shell";

export function DesktopNotFound() {
  return (
    <DesktopShell title={fa.pageNotFound}>
      <Button asChild>
        <a href="/">{fa.returnHome}</a>
      </Button>
    </DesktopShell>
  );
}
