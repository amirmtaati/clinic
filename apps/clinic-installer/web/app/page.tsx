import {
  ChevronDown,
  Stethoscope,
  ThemeProvider,
  ThemeSelect,
} from "@clinic/ui";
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
      <main className="grid min-h-dvh lg:grid-cols-[minmax(28rem,9fr)_11fr]">
        <div className="flex flex-col">
          <header className="flex flex-wrap items-center justify-between gap-3 px-5 py-5 sm:px-8">
            <div className="flex items-center gap-3">
              <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-accent text-fg-on-accent">
                <Stethoscope aria-hidden="true" className="size-5" />
              </span>
              <h1 className="text-sm font-bold">{fa.installer}</h1>
            </div>
            <ThemeSelect />
          </header>
          <div className="flex flex-1 items-center px-5 py-10 sm:px-8">
            <section
              aria-labelledby="welcome-heading"
              className="mx-auto w-full max-w-lg rounded-xl border border-line bg-surface p-6 shadow-sm sm:p-8"
            >
              <h2
                id="welcome-heading"
                className="text-2xl leading-relaxed font-bold"
              >
                {fa.installerWelcome}
              </h2>
              <p className="mt-3 text-sm text-fg-muted">
                {fa.installerPreviewStatus}
              </p>
              <details open className="group mt-5 border-t border-line pt-4">
                <summary className="flex cursor-pointer items-center justify-between gap-3 rounded-md py-2 font-bold focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus [&::-webkit-details-marker]:hidden">
                  {fa.installGuide}
                  <ChevronDown
                    className="size-4 group-open:rotate-180"
                    aria-hidden="true"
                  />
                </summary>
                <ol className="mt-2 space-y-1 text-sm text-fg-muted">
                  {stages.map((stage, index) => (
                    <li
                      key={stage}
                      aria-current={index === 0 ? "step" : undefined}
                      className={
                        index === 0
                          ? "flex items-center gap-3 rounded-md bg-accent-soft px-3 py-2 font-medium text-accent"
                          : "flex items-center gap-3 px-3 py-2"
                      }
                    >
                      <span
                        aria-hidden="true"
                        className={
                          index === 0
                            ? "size-2 rounded-full bg-accent"
                            : "size-2 rounded-full border border-control"
                        }
                      />
                      {stage}
                    </li>
                  ))}
                </ol>
              </details>
            </section>
          </div>
        </div>
        <div className="relative isolate hidden items-end overflow-hidden bg-sidebar p-10 text-hero-text lg:flex">
          <img
            src="/clinic-operatory.webp"
            alt=""
            className="absolute inset-0 -z-20 size-full object-cover"
          />
          <div
            aria-hidden="true"
            className="absolute inset-0 -z-10 bg-linear-to-t from-sidebar via-sidebar/55 to-sidebar/30"
          />
          <p className="text-3xl font-bold">{fa.clinicApp}</p>
        </div>
      </main>
    </ThemeProvider>
  );
}
