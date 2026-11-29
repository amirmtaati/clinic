'use client';

import { useState } from 'react';
import { DayPicker } from 'react-day-picker';
import type { DateLib, Locale } from 'react-day-picker';
import { faIR as faIRUiLabels } from 'react-day-picker/locale';
import {
  addDays,
  addMonths,
  addWeeks,
  addYears,
  differenceInCalendarDays,
  differenceInCalendarMonths,
  eachMonthOfInterval,
  eachYearOfInterval,
  endOfISOWeek,
  endOfMonth,
  endOfWeek,
  endOfYear,
  format,
  getISOWeek,
  getMonth,
  getYear,
  isSameDay,
  isSameMonth,
  isSameYear,
  max,
  min,
  setMonth,
  setYear,
  startOfDay,
  startOfISOWeek,
  startOfMonth,
  startOfWeek,
  startOfYear,
} from 'date-fns-jalali';
import { faIR } from 'date-fns-jalali/locale';

/** A fixed Saturday, used only to derive stable week-group ids. */
const WEEK_EPOCH = new Date(2020, 0, 4);

/**
 * react-day-picker v10 has no Persian/Jalali entry point, so the calendar grid
 * is driven by date-fns-jalali: every date-math hook the library exposes is
 * swapped for its Jalali counterpart.
 */
const jalaliDateLib: Partial<typeof DateLib.prototype> = {
  today: () => startOfDay(new Date()),
  addDays: (date, amount) => addDays(date, amount),
  addMonths: (date, amount) => addMonths(date, amount),
  addWeeks: (date, amount) => addWeeks(date, amount),
  addYears: (date, amount) => addYears(date, amount),
  differenceInCalendarDays: (dateLeft, dateRight) =>
    differenceInCalendarDays(dateLeft, dateRight),
  differenceInCalendarMonths: (dateLeft, dateRight) =>
    differenceInCalendarMonths(dateLeft, dateRight),
  eachMonthOfInterval: (interval) => eachMonthOfInterval(interval),
  eachYearOfInterval: (interval) => eachYearOfInterval(interval),
  endOfISOWeek: (date) => endOfISOWeek(date),
  endOfMonth: (date) => endOfMonth(date),
  endOfWeek: (date, options) => endOfWeek(date, options),
  endOfYear: (date) => endOfYear(date),
  format: (date, formatStr, options) =>
    format(date, formatStr, { ...options, locale: faIR }),
  getISOWeek: (date) => getISOWeek(date),
  getMonth: (date, options) => getMonth(date, options),
  getYear: (date, options) => getYear(date, options),
  // Week grouping only needs an id that is stable within a Saturday-based week,
  // so it is derived from day distance instead of Jalali week-of-year rules.
  getWeek: (date, options) => {
    const start = startOfWeek(date, options);
    return Math.round(differenceInCalendarDays(start, WEEK_EPOCH) / 7);
  },
  isSameDay: (dateLeft, dateRight) => isSameDay(dateLeft, dateRight),
  isSameMonth: (dateLeft, dateRight) => isSameMonth(dateLeft, dateRight),
  isSameYear: (dateLeft, dateRight) => isSameYear(dateLeft, dateRight),
  max: (dates) => max(dates),
  min: (dates) => min(dates),
  setMonth: (date, month) => setMonth(date, month),
  setYear: (date, year) => setYear(date, year),
  startOfDay: (date) => startOfDay(date),
  startOfISOWeek: (date) => startOfISOWeek(date),
  startOfMonth: (date) => startOfMonth(date),
  startOfWeek: (date, options) => startOfWeek(date, options),
  startOfYear: (date) => startOfYear(date),
};

/** Jalali locale plus the Persian UI labels shipped by react-day-picker. */
const calendarLocale: Partial<Locale> = {
  ...faIR,
  labels: faIRUiLabels.labels,
};

/** 1 Farvardin 1403 = 20 March 2024. */
const INITIAL_MONTH = new Date(2024, 2, 20);
const INITIAL_SELECTED = new Date(2024, 2, 20);

const PERSIAN_DIGITS = ['۰', '۱', '۲', '۳', '۴', '۵', '۶', '۷', '۸', '۹'] as const;

function toPersianDigits(input: string): string {
  return input.replace(/\d/g, (digit) => PERSIAN_DIGITS[Number(digit)] ?? digit);
}

export default function Page() {
  const [selected, setSelected] = useState<Date | undefined>(INITIAL_SELECTED);

  const selectedLabel = selected
    ? toPersianDigits(format(selected, 'EEEE d MMMM y', { locale: faIR }))
    : 'بدون تاریخ';

  return (
    <main>
      <div className="card">
        <h1 className="cal-header">تقویم جلالی</h1>
        <DayPicker
          mode="single"
          dir="rtl"
          locale={calendarLocale}
          dateLib={jalaliDateLib}
          weekStartsOn={6}
          numerals="arabext"
          fixedWeeks
          showOutsideDays
          defaultMonth={INITIAL_MONTH}
          selected={selected}
          onSelect={setSelected}
        />
        <p className="selected-line" id="selected-date" data-testid="selected-date">
          تاریخ انتخاب‌شده: {selectedLabel}
        </p>
      </div>
    </main>
  );
}
