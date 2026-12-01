"use client";

import { Button, CalendarDays, Settings, ThemeSelect } from "@clinic/ui";
import { fa } from "@clinic/ui/i18n/fa";
import { weekdays, type CalendarPreferences } from "./calendar-preferences";

export function ClinicSettings({
  preferences,
  onPreferencesChange,
  onEditLayout,
}: {
  preferences: CalendarPreferences;
  onPreferencesChange: (preferences: CalendarPreferences) => void;
  onEditLayout: () => void;
}) {
  return (
    <>
      <h2 id="workspace-heading" tabIndex={-1} className="text-2xl font-bold">
        {fa.settings}
      </h2>
      <div className="grid items-start gap-5 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
        <section
          aria-labelledby="appearance-heading"
          className="space-y-4 rounded-xl border border-line bg-surface p-5 shadow-xs"
        >
          <h3
            id="appearance-heading"
            className="flex items-center gap-3 font-bold"
          >
            <Settings className="size-5 text-accent" aria-hidden="true" />
            {fa.appearance}
          </h3>
          <ThemeSelect />
          <div className="border-t border-line pt-4">
            <Button variant="secondary" onClick={onEditLayout}>
              {fa.dashboardLayout}
            </Button>
          </div>
        </section>
        <section
          aria-labelledby="calendar-settings-heading"
          className="space-y-4 rounded-xl border border-line bg-surface p-5 shadow-xs"
        >
          <h3
            id="calendar-settings-heading"
            className="flex items-center gap-3 font-bold"
          >
            <CalendarDays className="size-5 text-accent" aria-hidden="true" />
            {fa.calendarSettings}
          </h3>
          <p className="text-sm text-fg-muted">
            {fa.calendarPreferencesDescription}
          </p>
          <fieldset>
            <legend className="mb-2 text-sm font-bold">{fa.workingDays}</legend>
            <div className="grid gap-2 sm:grid-cols-2 xl:grid-cols-3">
              {weekdays.map(({ day, label }) => (
                <label
                  key={day}
                  className="flex min-h-10 items-center gap-3 rounded-md border border-line px-3 text-sm has-checked:bg-accent-soft"
                >
                  <input
                    type="checkbox"
                    className="size-4 shrink-0 accent-accent"
                    checked={preferences.workingDays.includes(day)}
                    onChange={(event) =>
                      onPreferencesChange({
                        ...preferences,
                        workingDays: event.currentTarget.checked
                          ? [...preferences.workingDays, day]
                          : preferences.workingDays.filter(
                              (value) => value !== day,
                            ),
                      })
                    }
                  />
                  {label}
                </label>
              ))}
            </div>
          </fieldset>
          <label className="flex min-h-11 items-center gap-3 border-t border-line pt-3 text-sm">
            <input
              type="checkbox"
              className="size-4 shrink-0 accent-accent"
              checked={preferences.showGregorianDate}
              onChange={(event) =>
                onPreferencesChange({
                  ...preferences,
                  showGregorianDate: event.currentTarget.checked,
                })
              }
            />
            {fa.showGregorianDate}
          </label>
        </section>
      </div>
    </>
  );
}
