"use client";

import { Button, CalendarDays, ChevronLeft, ChevronRight } from "@clinic/ui";
import { fa } from "@clinic/ui/i18n/fa";
import {
  calendarDays,
  calendarFormat,
  moveCalendar,
  type CalendarView,
} from "./calendar-dates";
import { weekdays, type CalendarPreferences } from "./calendar-preferences";

const views = [
  { id: "day", title: fa.day },
  { id: "week", title: fa.week },
  { id: "month", title: fa.month },
] as const;

export type CalendarNavigation = {
  view: CalendarView;
  anchor: Date | null;
};

export const initialCalendarNavigation: CalendarNavigation = {
  view: "week",
  anchor: null,
};

export function AppointmentCalendar({
  today,
  preferences,
  navigation: { view, anchor },
  onNavigate,
}: {
  today: Date | null;
  preferences: CalendarPreferences;
  navigation: CalendarNavigation;
  onNavigate: (navigation: CalendarNavigation) => void;
}) {
  const date = anchor ?? today;
  const days = date ? calendarDays(date, view) : [];
  const month = date ? calendarFormat.month.format(date) : undefined;
  const periodDays =
    view === "month"
      ? days.filter((day) => calendarFormat.month.format(day) === month)
      : days;
  const first = periodDays[0];
  const last = periodDays.at(-1);
  const period =
    first && last
      ? view === "month"
        ? month
        : calendarFormat.date.formatRange(first, last)
      : undefined;
  const gregorianPeriod =
    preferences.showGregorianDate && first && last
      ? calendarFormat.gregorianDate.formatRange(first, last)
      : undefined;

  return (
    <section
      className="min-w-0 overflow-hidden rounded-xl border border-line bg-surface shadow-xs"
      aria-labelledby="appointment-calendar"
    >
      <header className="border-b border-line bg-canvas/65 p-4 sm:p-5">
        <div className="flex flex-wrap items-center justify-between gap-4">
          <div className="flex items-center gap-3">
            <span className="grid size-10 shrink-0 place-items-center rounded-md bg-accent-soft text-accent">
              <CalendarDays className="size-5" aria-hidden="true" />
            </span>
            <div>
              <h2
                className="text-lg font-bold focus-visible:outline-2 focus-visible:outline-focus"
                id="appointment-calendar"
                tabIndex={-1}
              >
                {fa.appointmentCalendar}
              </h2>
              <p className="text-sm text-fg-muted">{fa.calendarDescription}</p>
            </div>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <div className="flex items-center rounded-md border border-line bg-accent-soft p-0.5">
              {views.map(({ id, title }) => (
                <Button
                  key={id}
                  variant={view === id ? "primary" : "ghost"}
                  size="sm"
                  aria-pressed={view === id}
                  onClick={() => onNavigate({ view: id, anchor })}
                >
                  {title}
                </Button>
              ))}
            </div>
            <div className="flex items-center rounded-md border border-line bg-surface p-0.5">
              <Button
                variant="ghost"
                size="sm"
                className="w-8 px-0"
                aria-label={fa.previousPeriod}
                disabled={!date}
                onClick={() =>
                  date &&
                  onNavigate({ view, anchor: moveCalendar(date, view, -1) })
                }
              >
                <ChevronRight className="size-4" aria-hidden="true" />
              </Button>
              <Button
                variant="ghost"
                size="sm"
                aria-label={fa.returnToToday}
                onClick={() => onNavigate({ view, anchor: null })}
              >
                {fa.today}
              </Button>
              <Button
                variant="ghost"
                size="sm"
                className="w-8 px-0"
                aria-label={fa.nextPeriod}
                disabled={!date}
                onClick={() =>
                  date &&
                  onNavigate({ view, anchor: moveCalendar(date, view, 1) })
                }
              >
                <ChevronLeft className="size-4" aria-hidden="true" />
              </Button>
            </div>
          </div>
        </div>
        {period && (
          <div
            className="mt-4 flex flex-wrap items-baseline gap-x-3 gap-y-1 border-t border-line pt-3 text-sm"
            aria-live="polite"
          >
            <p className="font-bold text-accent">{period}</p>
            {gregorianPeriod && (
              <p className="flex flex-wrap gap-2 text-fg-muted">
                <span>{fa.gregorian}</span>
                <span>{gregorianPeriod}</span>
              </p>
            )}
          </div>
        )}
      </header>
      <div className="p-4 sm:p-5">
        <ul
          className={
            view === "day"
              ? "grid grid-cols-1 gap-2"
              : "grid grid-cols-7 gap-1 sm:gap-2"
          }
        >
          {days.map((day, index) => {
            const current = day.getTime() === today?.getTime();
            const past = today && day < today;
            const weekday = day.getUTCDay();
            const weekdayLabel = weekdays.find(
              ({ day }) => day === weekday,
            )?.label;
            const nonWorking = !preferences.workingDays.includes(weekday);
            const outsideMonth =
              view === "month" && calendarFormat.month.format(day) !== month;
            const dateLabel = calendarFormat.date.format(day);
            const time = (
              <time
                dateTime={day.toISOString().slice(0, 10)}
                className="font-bold"
              >
                <span aria-hidden="true">{calendarFormat.day.format(day)}</span>
                <span className="sr-only">{dateLabel}</span>
              </time>
            );
            return (
              <li
                key={day.getTime()}
                aria-current={current ? "date" : undefined}
                className={`rounded-md border p-1 text-center sm:p-2 ${view === "month" ? "min-h-12" : "min-h-28 sm:min-h-40"} ${outsideMonth ? "border-dashed border-line bg-canvas text-fg-muted" : current ? "border-current-day-line bg-current-day" : past || nonWorking ? "border-line bg-canvas text-fg-muted" : "border-line bg-surface"}`}
              >
                {(view !== "month" || index < 7) && (
                  <p className="text-xs font-medium">{weekdayLabel}</p>
                )}
                {view === "day" ? (
                  time
                ) : (
                  <Button
                    variant="ghost"
                    size="sm"
                    className="w-full px-0"
                    aria-label={`${fa.openCalendarDay} ${dateLabel}`}
                    onClick={() => {
                      onNavigate({ view: "day", anchor: day });
                      document.getElementById("appointment-calendar")?.focus();
                    }}
                  >
                    {time}
                  </Button>
                )}
                {current && view !== "month" && (
                  <p className="mt-2 text-xs font-medium">{fa.today}</p>
                )}
                {nonWorking &&
                  (view === "month" ? (
                    <span className="flex items-center justify-center">
                      <span
                        className="size-1.5 rounded-full bg-control"
                        aria-hidden="true"
                      />
                      <span className="sr-only">{fa.nonWorkingDay}</span>
                    </span>
                  ) : (
                    <p className="mt-2 text-xs">{fa.nonWorkingDay}</p>
                  ))}
              </li>
            );
          })}
        </ul>
        <div className="mt-3 flex flex-wrap justify-between gap-2 text-sm text-fg-muted">
          <p>{fa.appointmentDataUnavailable}</p>
          {view === "month" && (
            <p className="flex items-center gap-2">
              <span
                className="size-1.5 rounded-full bg-control"
                aria-hidden="true"
              />
              {fa.nonWorkingDay}
            </p>
          )}
        </div>
      </div>
    </section>
  );
}
