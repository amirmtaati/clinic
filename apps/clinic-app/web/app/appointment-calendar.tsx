"use client";

import { Button, CalendarDays, ChevronLeft, ChevronRight } from "@clinic/ui";
import { fa } from "@clinic/ui/i18n/fa";
import { useState } from "react";
import {
  calendarDays,
  calendarFormat,
  moveCalendar,
  type CalendarView,
} from "./calendar-dates";

const views = [
  { id: "day", title: fa.day },
  { id: "week", title: fa.week },
  { id: "month", title: fa.month },
] as const;

export function AppointmentCalendar({ today }: { today: Date | null }) {
  const [view, setView] = useState<CalendarView>("week");
  const [anchor, setAnchor] = useState<Date | null>(null);
  const date = anchor ?? today;
  const days = date ? calendarDays(date, view) : [];
  const first = days[0];
  const last = days.at(-1);
  const month = date ? calendarFormat.month.format(date) : undefined;
  const period =
    date && first && last
      ? view === "month"
        ? month
        : calendarFormat.date.formatRange(first, last)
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
                  onClick={() => setView(id)}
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
                onClick={() => date && setAnchor(moveCalendar(date, view, -1))}
              >
                <ChevronRight className="size-4" aria-hidden="true" />
              </Button>
              <Button
                variant="ghost"
                size="sm"
                aria-label={fa.returnToToday}
                onClick={() => setAnchor(null)}
              >
                {fa.today}
              </Button>
              <Button
                variant="ghost"
                size="sm"
                className="w-8 px-0"
                aria-label={fa.nextPeriod}
                disabled={!date}
                onClick={() => date && setAnchor(moveCalendar(date, view, 1))}
              >
                <ChevronLeft className="size-4" aria-hidden="true" />
              </Button>
            </div>
          </div>
        </div>
        {period && (
          <p
            className="mt-4 border-t border-line pt-3 text-sm font-bold text-accent"
            aria-live="polite"
          >
            {period}
          </p>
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
            const outsideMonth =
              view === "month" && calendarFormat.month.format(day) !== month;
            return (
              <li
                key={day.getTime()}
                aria-current={current ? "date" : undefined}
                className={`rounded-md border p-1 text-center sm:p-2 ${view === "month" ? "min-h-12" : "min-h-28 sm:min-h-40"} ${outsideMonth ? "border-dashed border-line bg-canvas text-fg-muted" : current ? "border-current-day-line bg-current-day" : past ? "border-line bg-canvas text-fg-muted" : "border-line bg-surface"}`}
              >
                {(view !== "month" || index < 7) && (
                  <p className="text-xs font-medium">
                    {calendarFormat.weekday.format(day)}
                  </p>
                )}
                <time
                  dateTime={day.toISOString().slice(0, 10)}
                  className="font-bold"
                >
                  <span aria-hidden="true">
                    {calendarFormat.day.format(day)}
                  </span>
                  <span className="sr-only">
                    {calendarFormat.date.format(day)}
                  </span>
                </time>
                {current && view !== "month" && (
                  <p className="mt-2 text-xs font-medium">{fa.today}</p>
                )}
              </li>
            );
          })}
        </ul>
        <p className="mt-3 text-sm text-fg-muted">
          {fa.appointmentDataUnavailable}
        </p>
      </div>
    </section>
  );
}
