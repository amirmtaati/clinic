import { fa } from "@clinic/ui/i18n/fa";

const storageKey = "clinic.calendar.preferences.v1";

export const weekdays = [
  { day: 6, label: fa.saturday },
  { day: 0, label: fa.sunday },
  { day: 1, label: fa.monday },
  { day: 2, label: fa.tuesday },
  { day: 3, label: fa.wednesday },
  { day: 4, label: fa.thursday },
  { day: 5, label: fa.friday },
] as const;

export type CalendarPreferences = {
  workingDays: readonly number[];
  showGregorianDate: boolean;
};

export const defaultCalendarPreferences: CalendarPreferences = {
  workingDays: [6, 0, 1, 2, 3],
  showGregorianDate: false,
};

export function readCalendarPreferences(): CalendarPreferences {
  try {
    const saved: unknown = JSON.parse(
      window.localStorage.getItem(storageKey) ?? "null",
    );
    if (
      saved &&
      typeof saved === "object" &&
      "workingDays" in saved &&
      Array.isArray(saved.workingDays) &&
      saved.workingDays.every((value) =>
        weekdays.some(({ day }) => day === value),
      ) &&
      "showGregorianDate" in saved &&
      typeof saved.showGregorianDate === "boolean"
    ) {
      return {
        workingDays: [...new Set(saved.workingDays)],
        showGregorianDate: saved.showGregorianDate,
      };
    }
  } catch {
    // Unavailable storage and invalid preferences both fall back to defaults.
  }
  return defaultCalendarPreferences;
}

export function storeCalendarPreferences(preferences: CalendarPreferences) {
  try {
    window.localStorage.setItem(storageKey, JSON.stringify(preferences));
  } catch {
    // The settings remain usable for the current session.
  }
}
