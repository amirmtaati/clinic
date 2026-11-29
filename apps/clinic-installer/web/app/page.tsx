import { DesktopShell } from "@clinic/ui";
import { fa } from "@clinic/ui/i18n/fa";

export default function Home() {
  return (
    <DesktopShell title={fa.installer} introduction={fa.installerWelcome} />
  );
}
