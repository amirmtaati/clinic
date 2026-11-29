"use client";

import { Button, DesktopHeader, ThemeProvider } from "@clinic/ui";
import { fa } from "@clinic/ui/i18n/fa";
import { useEffect, useState } from "react";

const widgets = [
  { id: "visits", title: fa.todayVisits },
  { id: "stock", title: fa.stockAlerts },
  { id: "balances", title: fa.outstandingBalances },
  { id: "patients", title: fa.recentPatients },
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

function widgetTitle(id: WidgetId) {
  return widgets.find((widget) => widget.id === id)?.title;
}

export function ClinicDashboard() {
  const [layout, setLayout] = useState(defaultLayout);
  const [editing, setEditing] = useState(false);
  const visibleWidgets = layout.filter(({ visible }) => visible);

  useEffect(() => {
    setLayout(readLayout());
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

  return (
    <ThemeProvider>
      <DesktopHeader title={fa.clinicApp} />
      <main className="mx-auto grid max-w-7xl gap-6 px-6 py-8 md:grid-cols-[13rem_minmax(0,1fr)]">
        <nav
          aria-label={fa.workspaceNavigation}
          className="flex flex-wrap content-start gap-2 md:flex-col"
        >
          <Button
            variant={editing ? "ghost" : "primary"}
            className="justify-start"
            aria-current={editing ? undefined : "page"}
            onClick={() => setEditing(false)}
          >
            {fa.dashboard}
          </Button>
          <Button
            id="dashboard-layout-navigation"
            variant={editing ? "primary" : "ghost"}
            className="justify-start"
            aria-current={editing ? "page" : undefined}
            onClick={() => setEditing(true)}
          >
            {fa.dashboardLayout}
          </Button>
        </nav>

        <section
          aria-labelledby="workspace-heading"
          className="min-w-0 space-y-6"
        >
          {editing ? (
            <>
              <div className="flex flex-wrap items-center justify-between gap-3">
                <h2 id="workspace-heading" className="text-2xl font-bold">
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
                  const title = widgetTitle(id);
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
          ) : (
            <>
              <div className="rounded-md border border-line bg-accent-soft px-6 py-7">
                <h2 id="workspace-heading" className="text-3xl font-bold">
                  {fa.dashboard}
                </h2>
                <p className="mt-2 max-w-xl text-fg-muted">
                  {fa.dashboardDataUnavailable}
                </p>
              </div>
              {visibleWidgets.length > 0 ? (
                <div className="grid gap-4 sm:grid-cols-2">
                  {visibleWidgets.map(({ id }) => (
                    <section
                      key={id}
                      className="min-h-36 rounded-md border border-line bg-surface p-5"
                    >
                      <h3 className="text-lg font-medium">{widgetTitle(id)}</h3>
                      <span
                        aria-hidden="true"
                        className="mt-7 block h-1 w-7 rounded-full bg-line"
                      />
                      <p className="sr-only">{fa.noWidgetData}</p>
                    </section>
                  ))}
                </div>
              ) : (
                <div className="rounded-md border border-line bg-surface p-6">
                  <p className="text-fg-muted">{fa.noVisibleWidgets}</p>
                  <Button
                    className="mt-4"
                    variant="secondary"
                    onClick={() => {
                      document
                        .getElementById("dashboard-layout-navigation")
                        ?.focus();
                      setEditing(true);
                    }}
                  >
                    {fa.chooseWidgets}
                  </Button>
                </div>
              )}
            </>
          )}
        </section>
      </main>
    </ThemeProvider>
  );
}
