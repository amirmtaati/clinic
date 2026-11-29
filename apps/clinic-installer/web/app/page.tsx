import { DesktopHeader, ThemeProvider } from "@clinic/ui";
import { fa } from "@clinic/ui/i18n/fa";

const stages = [
  fa.welcome,
  fa.activateLicense,
  fa.clinicDetails,
  fa.installOptions,
  fa.download,
  fa.installApp,
  fa.finishSetup,
];

export default function Home() {
  return (
    <ThemeProvider>
      <DesktopHeader title={fa.installer} />
      <main className="mx-auto grid max-w-5xl gap-6 px-6 py-12 md:grid-cols-[3fr_2fr]">
        <section
          aria-labelledby="welcome-heading"
          className="rounded-md border border-line bg-accent-soft px-7 py-10 sm:px-10 sm:py-14"
        >
          <h2
            id="welcome-heading"
            className="max-w-lg text-3xl leading-relaxed font-bold"
          >
            {fa.installerWelcome}
          </h2>
          <p className="mt-5 max-w-md text-fg-muted">
            {fa.installerPreviewStatus}
          </p>
        </section>
        <section
          aria-label={fa.installGuide}
          className="self-start rounded-md border border-line bg-surface"
        >
          <details open>
            <summary className="cursor-pointer rounded-md px-6 py-5 font-medium focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus">
              {fa.installGuide}
            </summary>
            <ol className="space-y-3 border-t border-line px-6 py-5 text-sm text-fg-muted">
              {stages.map((stage, index) => (
                <li
                  key={stage}
                  aria-current={index === 0 ? "step" : undefined}
                  className="flex items-center gap-3"
                >
                  <span
                    aria-hidden="true"
                    className={
                      index === 0
                        ? "size-2 rounded-full bg-accent"
                        : "size-2 rounded-full bg-line"
                    }
                  />
                  <span
                    className={index === 0 ? "font-medium text-fg" : undefined}
                  >
                    {stage}
                  </span>
                </li>
              ))}
            </ol>
          </details>
        </section>
      </main>
    </ThemeProvider>
  );
}
