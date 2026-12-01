"use client";

import {
  BarChart3,
  Button,
  CalendarDays,
  ChevronLeft,
  CreditCard,
  LayoutDashboard,
  Package,
  PanelRight,
  ReceiptText,
  SectionPicker,
  Settings,
  SlidersHorizontal,
  Stethoscope,
  ThemeProvider,
  ThemeSelect,
  Users,
} from "@clinic/ui";
import { fa } from "@clinic/ui/i18n/fa";
import { useEffect, useState } from "react";
import {
  AppointmentCalendar,
  initialCalendarNavigation,
} from "./appointment-calendar";
import { calendarFormat, tehranToday } from "./calendar-dates";
import {
  defaultCalendarPreferences,
  readCalendarPreferences,
  storeCalendarPreferences,
} from "./calendar-preferences";
import { ClinicSettings } from "./clinic-settings";

const navigation = [
  {
    label: fa.clinicalGroup,
    sections: [
      { id: "dashboard", label: fa.dashboard, Icon: LayoutDashboard },
      { id: "patients", label: fa.patients, Icon: Users },
      { id: "visits", label: fa.visits, Icon: CalendarDays },
    ],
  },
  {
    label: fa.operationsGroup,
    sections: [
      { id: "stock", label: fa.stock, Icon: Package },
      { id: "services", label: fa.services, Icon: Stethoscope },
    ],
  },
  {
    label: fa.financeGroup,
    sections: [
      { id: "payments", label: fa.payments, Icon: CreditCard },
      { id: "expenses", label: fa.expenses, Icon: ReceiptText },
      { id: "reports", label: fa.reports, Icon: BarChart3 },
    ],
  },
  {
    label: fa.settingsGroup,
    sections: [
      { id: "settings", label: fa.settings, Icon: Settings },
      { id: "layout", label: fa.dashboardLayout, Icon: SlidersHorizontal },
    ],
  },
] as const;
const sections = navigation.flatMap(({ sections }) => [...sections]);
type SectionId = (typeof sections)[number]["id"];

const widgets = [
  { id: "visits", title: fa.todayVisits, Icon: CalendarDays },
  { id: "stock", title: fa.stockAlerts, Icon: Package },
  { id: "balances", title: fa.outstandingBalances, Icon: CreditCard },
  { id: "patients", title: fa.recentPatients, Icon: Users },
] as const;

const storageKey = "clinic.dashboard.layout.v1";
type WidgetId = (typeof widgets)[number]["id"];
type WidgetPreference = { id: WidgetId; visible: boolean };

const defaultLayout: WidgetPreference[] = widgets.map(({ id }) => ({
  id,
  visible: true,
}));

function readLayout() {
  try {
    const stored: unknown = JSON.parse(
      window.localStorage.getItem(storageKey) ?? "null",
    );
    if (!Array.isArray(stored)) return defaultLayout;

    const layout: WidgetPreference[] = [];
    for (const entry of stored) {
      const widget = widgets.find(({ id }) => id === entry?.id);
      if (
        widget &&
        typeof entry.visible === "boolean" &&
        !layout.some(({ id }) => id === widget.id)
      ) {
        layout.push({ id: widget.id, visible: entry.visible });
      }
    }
    return [
      ...layout,
      ...defaultLayout.filter(
        ({ id }) => !layout.some((item) => item.id === id),
      ),
    ];
  } catch {
    return defaultLayout;
  }
}

export function ClinicDashboard() {
  const [layout, setLayout] = useState(defaultLayout);
  const [section, setSection] = useState<SectionId>("dashboard");
  const [navigationOpen, setNavigationOpen] = useState(true);
  const [today, setToday] = useState<Date | null>(null);
  const [dashboardCalendar, setDashboardCalendar] = useState(
    initialCalendarNavigation,
  );
  const [visitsCalendar, setVisitsCalendar] = useState(
    initialCalendarNavigation,
  );
  const [calendarPreferences, setCalendarPreferences] = useState(
    defaultCalendarPreferences,
  );
  const visibleWidgets = layout.filter(({ visible }) => visible);
  const currentSection =
    sections.find(({ id }) => id === section) ?? navigation[0].sections[0];
  const SectionIcon = currentSection.Icon;

  useEffect(() => {
    setLayout(readLayout());
    setCalendarPreferences(readCalendarPreferences());
    function updateToday() {
      const current = tehranToday(new Date());
      setToday((previous) =>
        previous?.getTime() === current.getTime() ? previous : current,
      );
    }
    updateToday();
    const timer = window.setInterval(updateToday, 60_000);
    return () => window.clearInterval(timer);
  }, []);

  function saveLayout(next: WidgetPreference[]) {
    setLayout(next);
    try {
      window.localStorage.setItem(storageKey, JSON.stringify(next));
    } catch {
      // Keep the current layout usable for this session.
    }
  }

  function moveWidget(index: number, offset: number) {
    const item = layout[index];
    const target = index + offset;
    if (!item || target < 0 || target >= layout.length) return;
    const next = layout.filter((_, itemIndex) => itemIndex !== index);
    next.splice(target, 0, item);
    saveLayout(next);
  }

  function focusSection() {
    document.getElementById("workspace-heading")?.focus();
  }

  function openSection(next: SectionId) {
    setSection(next);
    requestAnimationFrame(focusSection);
  }

  return (
    <ThemeProvider>
      <div className="min-h-dvh md:flex">
        <h1 className="sr-only">{fa.clinicApp}</h1>
        <aside
          id="clinic-navigation"
          hidden={!navigationOpen}
          className="shrink-0 bg-sidebar text-sidebar-text md:sticky md:inset-bs-0 md:h-dvh md:w-56 md:overflow-y-auto xl:w-64"
        >
          <div className="flex min-h-16 items-center gap-3 border-b border-sidebar-line px-4 py-3">
            <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-sidebar-active text-on-sidebar-active">
              <Stethoscope className="size-5" aria-hidden="true" />
            </span>
            <p className="text-sm font-bold">{fa.clinicApp}</p>
          </div>
          <nav
            aria-label={fa.workspaceNavigation}
            className="grid grid-cols-2 gap-4 p-2 md:grid-cols-1 md:gap-5"
          >
            {navigation.map(({ label, sections }) => (
              <div key={label}>
                <p className="px-3 py-1 text-xs text-sidebar-muted">{label}</p>
                <ul className="space-y-1">
                  {sections.map(({ id, label, Icon }) => (
                    <li key={id}>
                      <button
                        type="button"
                        id={
                          id === "layout"
                            ? "dashboard-layout-navigation"
                            : undefined
                        }
                        aria-current={section === id ? "page" : undefined}
                        className={`flex min-h-10 w-full items-center gap-3 rounded-xl px-3 text-start text-sm font-medium focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-on-sidebar-active ${section === id ? "bg-sidebar-active text-on-sidebar-active" : "hover:bg-sidebar-hover"}`}
                        onClick={() => setSection(id)}
                      >
                        <Icon className="size-4 shrink-0" aria-hidden="true" />
                        {label}
                      </button>
                    </li>
                  ))}
                </ul>
              </div>
            ))}
          </nav>
        </aside>
        <div className="min-w-0 flex-1">
          <header className="sticky inset-bs-0 z-10 flex min-h-16 flex-wrap items-center justify-between gap-2 border-b border-line bg-canvas px-4 py-2 sm:px-7">
            <div className="flex items-center gap-2 font-bold">
              <Button
                variant="ghost"
                aria-label={fa.toggleNavigation}
                aria-expanded={navigationOpen}
                aria-controls="clinic-navigation"
                className="w-9 px-0"
                onClick={() => setNavigationOpen((visible) => !visible)}
              >
                <PanelRight className="size-4" aria-hidden="true" />
              </Button>
              <span className="text-sm">{currentSection.label}</span>
            </div>
            <div className="flex flex-wrap items-center gap-3 text-sm">
              <SectionPicker
                sections={sections}
                onSelect={setSection}
                focusSelection={focusSection}
              />
              <ThemeSelect />
            </div>
          </header>

          <main className="mx-auto max-w-[100rem] space-y-6 p-4 sm:px-7 sm:py-6 xl:px-9">
            {section === "layout" ? (
              <>
                <div className="flex flex-wrap items-center justify-between gap-3">
                  <h2
                    id="workspace-heading"
                    tabIndex={-1}
                    className="text-2xl font-bold"
                  >
                    {fa.dashboardLayout}
                  </h2>
                  <Button
                    variant="secondary"
                    onClick={() => saveLayout(defaultLayout)}
                  >
                    {fa.resetLayout}
                  </Button>
                </div>
                <p className="text-fg-muted">{fa.layoutInstructions}</p>
                <ul className="divide-y divide-line rounded-md border border-line bg-surface">
                  {layout.map(({ id, visible }, index) => {
                    const title = widgets.find(
                      (widget) => widget.id === id,
                    )?.title;
                    return (
                      <li
                        key={id}
                        className="flex flex-wrap items-center justify-between gap-3 px-4 py-3"
                      >
                        <label className="inline-flex min-h-9 items-center gap-3 font-medium">
                          <input
                            type="checkbox"
                            checked={visible}
                            className="size-4 accent-accent"
                            onChange={(event) => {
                              const checked = event.currentTarget.checked;
                              saveLayout(
                                layout.map((item) =>
                                  item.id === id
                                    ? { ...item, visible: checked }
                                    : item,
                                ),
                              );
                            }}
                          />
                          {title}
                        </label>
                        <div className="flex gap-2">
                          <Button
                            size="sm"
                            variant="secondary"
                            aria-label={`${fa.moveEarlier} ${title}`}
                            disabled={index === 0}
                            onClick={() => moveWidget(index, -1)}
                          >
                            {fa.moveEarlier}
                          </Button>
                          <Button
                            size="sm"
                            variant="secondary"
                            aria-label={`${fa.moveLater} ${title}`}
                            disabled={index === layout.length - 1}
                            onClick={() => moveWidget(index, 1)}
                          >
                            {fa.moveLater}
                          </Button>
                        </div>
                      </li>
                    );
                  })}
                </ul>
              </>
            ) : section === "dashboard" ? (
              <>
                <div className="flex flex-wrap items-end justify-between gap-5 rounded-xl bg-linear-to-bl from-hero-start to-hero-end px-6 py-7 text-hero-text sm:px-8">
                  <div>
                    <p className="mb-2 flex items-center gap-2 text-sm text-hero-muted">
                      <CalendarDays className="size-4" aria-hidden="true" />
                      {today && calendarFormat.date.format(today)}
                    </p>
                    <h2
                      id="workspace-heading"
                      tabIndex={-1}
                      className="text-3xl font-bold"
                    >
                      {fa.clinicSchedule}
                    </h2>
                    <p className="mt-2 text-sm text-hero-muted">
                      {fa.dashboardDataUnavailable}
                    </p>
                  </div>
                  <Button
                    asChild
                    size="lg"
                    variant="secondary"
                    className="border-line"
                  >
                    <a href="#appointment-calendar">
                      <CalendarDays className="size-4" aria-hidden="true" />
                      {fa.appointmentCalendar}
                    </a>
                  </Button>
                </div>
                {visibleWidgets.length > 0 ? (
                  <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                    {visibleWidgets.map(({ id }) => {
                      const widget = widgets.find((widget) => widget.id === id);
                      if (!widget) return null;
                      const { title, Icon } = widget;
                      return (
                        <section
                          key={id}
                          className="flex items-center gap-3 rounded-xl border border-line bg-surface p-4 shadow-xs"
                        >
                          <span className="grid size-10 shrink-0 place-items-center rounded-md bg-accent-soft text-accent">
                            <Icon className="size-5" aria-hidden="true" />
                          </span>
                          <div>
                            <h3 className="text-sm font-bold">{title}</h3>
                            <p className="text-xs text-fg-muted">
                              {fa.noWidgetData}
                            </p>
                          </div>
                        </section>
                      );
                    })}
                  </div>
                ) : (
                  <div className="rounded-md border border-line bg-surface p-6">
                    <p className="text-fg-muted">{fa.noVisibleWidgets}</p>
                    <Button
                      className="mt-4"
                      variant="secondary"
                      onClick={() => {
                        setSection("layout");
                        if (navigationOpen) {
                          document
                            .getElementById("dashboard-layout-navigation")
                            ?.focus();
                        } else {
                          requestAnimationFrame(focusSection);
                        }
                      }}
                    >
                      {fa.chooseWidgets}
                    </Button>
                  </div>
                )}
                <div className="grid items-start gap-5 xl:grid-cols-[minmax(0,3fr)_minmax(12rem,1fr)]">
                  <AppointmentCalendar
                    today={today}
                    preferences={calendarPreferences}
                    navigation={dashboardCalendar}
                    onNavigate={setDashboardCalendar}
                  />
                  {visibleWidgets.some(({ id }) => id === "stock") && (
                    <section className="rounded-xl border border-line bg-surface p-5 shadow-xs">
                      <h2 className="font-bold">{fa.stock}</h2>
                      <p className="mt-3 text-sm text-fg-muted">
                        {fa.noWidgetData}
                      </p>
                      <Button
                        variant="secondary"
                        className="mt-3 w-full justify-between border-line"
                        onClick={() => openSection("stock")}
                      >
                        {fa.inspectStock}
                        <ChevronLeft className="size-4" aria-hidden="true" />
                      </Button>
                    </section>
                  )}
                </div>
              </>
            ) : section === "visits" ? (
              <>
                <div className="flex flex-wrap items-center justify-between gap-3">
                  <h2
                    id="workspace-heading"
                    tabIndex={-1}
                    className="text-2xl font-bold"
                  >
                    {fa.visits}
                  </h2>
                  <Button
                    variant="secondary"
                    onClick={() => openSection("settings")}
                  >
                    <Settings className="size-4" aria-hidden="true" />
                    {fa.calendarSettings}
                  </Button>
                </div>
                <AppointmentCalendar
                  today={today}
                  preferences={calendarPreferences}
                  navigation={visitsCalendar}
                  onNavigate={setVisitsCalendar}
                />
              </>
            ) : section === "settings" ? (
              <ClinicSettings
                preferences={calendarPreferences}
                onPreferencesChange={(next) => {
                  setCalendarPreferences(next);
                  storeCalendarPreferences(next);
                }}
                onEditLayout={() => openSection("layout")}
              />
            ) : (
              <section className="flex items-start gap-4 rounded-xl border border-line bg-surface p-6 shadow-xs">
                <span className="grid size-12 shrink-0 place-items-center rounded-md bg-accent-soft text-accent">
                  <SectionIcon className="size-5" aria-hidden="true" />
                </span>
                <div>
                  <h2
                    id="workspace-heading"
                    tabIndex={-1}
                    className="text-xl font-bold"
                  >
                    {currentSection.label}
                  </h2>
                  <p className="mt-2 text-fg-muted">{fa.sectionUnavailable}</p>
                </div>
              </section>
            )}
          </main>
        </div>
      </div>
    </ThemeProvider>
  );
}
