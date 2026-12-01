export type CalendarView = "day" | "week" | "month";

const tehranFormat = new Intl.DateTimeFormat("en-US", {
  year: "numeric",
  month: "numeric",
  day: "numeric",
  timeZone: "Asia/Tehran",
});
const jalaliDay = new Intl.DateTimeFormat("en-US-u-ca-persian", {
  day: "numeric",
  timeZone: "UTC",
});

export function tehranToday(now: Date) {
  const parts = tehranFormat.formatToParts(now);
  const read = (key: "year" | "month" | "day") =>
    Number(parts.find(({ type }) => type === key)?.value);
  return new Date(Date.UTC(read("year"), read("month") - 1, read("day")));
}

function addDays(date: Date, count: number) {
  const next = new Date(date);
  next.setUTCDate(next.getUTCDate() + count);
  return next;
}

function firstOfWeek(date: Date) {
  return addDays(date, -((date.getUTCDay() + 1) % 7));
}

function firstOfMonth(date: Date) {
  return addDays(date, 1 - Number(jalaliDay.format(date)));
}

export function moveCalendar(
  date: Date,
  view: CalendarView,
  direction: 1 | -1,
) {
  if (view === "month") {
    return firstOfMonth(addDays(firstOfMonth(date), direction === 1 ? 32 : -1));
  }
  return addDays(date, (view === "week" ? 7 : 1) * direction);
}

export function calendarDays(date: Date, view: CalendarView) {
  if (view === "day") return [date];
  const start = firstOfWeek(view === "month" ? firstOfMonth(date) : date);
  const end =
    view === "month"
      ? firstOfWeek(addDays(moveCalendar(date, "month", 1), -1))
      : start;
  const grid: Date[] = [];
  for (let week = start; week <= end; week = addDays(week, 7)) {
    for (let day = 0; day < 7; day += 1) grid.push(addDays(week, day));
  }
  return grid;
}

function formatter(options: Intl.DateTimeFormatOptions) {
  return new Intl.DateTimeFormat("fa-IR-u-ca-persian-nu-arabext", {
    ...options,
    timeZone: "UTC",
  });
}

export const calendarFormat = {
  date: formatter({ year: "numeric", month: "long", day: "numeric" }),
  month: formatter({ year: "numeric", month: "long" }),
  day: formatter({ day: "numeric" }),
  gregorianDate: formatter({
    calendar: "gregory",
    year: "numeric",
    month: "long",
    day: "numeric",
  }),
};
