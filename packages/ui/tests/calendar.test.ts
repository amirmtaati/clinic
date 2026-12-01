import { describe, expect, it } from "vitest";
import {
  calendarDays,
  moveCalendar,
  tehranToday,
} from "../../../apps/clinic-app/web/app/calendar-dates";

describe("Jalali calendar navigation", () => {
  it("uses the current civil day in Tehran", () => {
    expect(tehranToday(new Date("2026-03-20T21:00:00Z"))).toEqual(
      new Date("2026-03-21"),
    );
  });

  it("starts the week on Saturday and includes Friday", () => {
    const days = calendarDays(new Date("2026-12-01"), "week");
    expect(days).toHaveLength(7);
    expect(days[0]).toEqual(new Date("2026-11-28"));
    expect(days[6]).toEqual(new Date("2026-12-04"));
  });

  it("crosses Nowruz without skipping Farvardin", () => {
    const esfand = new Date("2026-03-20");
    const farvardin = moveCalendar(esfand, "month", 1);
    expect(farvardin).toEqual(new Date("2026-03-21"));
    expect(moveCalendar(farvardin, "month", -1)).toEqual(
      new Date("2026-02-20"),
    );
    expect(calendarDays(farvardin, "month")).toHaveLength(35);
  });
});
