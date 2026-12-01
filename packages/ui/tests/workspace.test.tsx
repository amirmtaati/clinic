import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it } from "vitest";
import { ClinicDashboard } from "../../../apps/clinic-app/web/app/clinic-dashboard";
import InstallerWelcome from "../../../apps/clinic-installer/web/app/page";
import { fa } from "../src/i18n/fa";

afterEach(() => window.localStorage.clear());

it("saves the dashboard widget selection and order across a reopen", async () => {
  const user = userEvent.setup();
  const view = render(<ClinicDashboard />);
  await user.click(screen.getByRole("button", { name: fa.dashboardLayout }));
  await user.click(screen.getByRole("checkbox", { name: fa.stockAlerts }));
  await user.click(
    screen.getByRole("button", {
      name: `${fa.moveEarlier} ${fa.recentPatients}`,
    }),
  );
  view.unmount();

  render(<ClinicDashboard />);
  expect(
    screen.queryByRole("heading", { name: fa.stockAlerts }),
  ).not.toBeInTheDocument();
  expect(
    screen
      .getAllByRole("heading", { level: 3 })
      .map((heading) => heading.textContent),
  ).toEqual([fa.todayVisits, fa.recentPatients, fa.outstandingBalances]);
});

it("toggles the installation guide from the welcome screen", async () => {
  const user = userEvent.setup();
  render(<InstallerWelcome />);
  const guide = screen.getByText(fa.installGuide);
  expect(guide.closest("details")).toHaveAttribute("open");
  await user.click(guide);
  expect(guide.closest("details")).not.toHaveAttribute("open");
  await user.click(guide);
  expect(guide.closest("details")).toHaveAttribute("open");
});

it("keeps keyboard focus in the dashboard when reopening an empty layout", async () => {
  const user = userEvent.setup();
  render(<ClinicDashboard />);
  const layout = screen.getByRole("button", { name: fa.dashboardLayout });
  await user.click(layout);
  for (const checkbox of screen.getAllByRole("checkbox")) {
    await user.click(checkbox);
  }
  await user.click(screen.getByRole("button", { name: fa.dashboard }));
  await user.click(screen.getByRole("button", { name: fa.chooseWidgets }));
  expect(layout).toHaveFocus();
});

it("jumps to a section from the keyboard and restores focus on Escape", async () => {
  const user = userEvent.setup();
  render(<ClinicDashboard />);
  const jump = screen.getByRole("button", { name: fa.jumpToSection });

  fireEvent.keyDown(window, { ctrlKey: true, code: "KeyK", key: "ن" });
  expect(screen.getByRole("searchbox")).toHaveFocus();
  await user.keyboard("{Escape}");
  expect(jump).toHaveFocus();

  await user.click(jump);
  await user.type(screen.getByRole("searchbox"), "بيمار");
  await user.click(
    within(screen.getByRole("dialog")).getByRole("button", {
      name: fa.patients,
    }),
  );
  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  expect(screen.getByRole("heading", { name: fa.patients })).toHaveFocus();
});

it("shares saved calendar preferences across Visits and the dashboard", async () => {
  const user = userEvent.setup();
  const view = render(<ClinicDashboard />);
  const workspace = screen.getByRole("main");
  await user.click(screen.getByRole("button", { name: fa.settings }));
  const gregorian = within(workspace).getByRole("checkbox", {
    name: fa.showGregorianDate,
  });
  const friday = within(workspace).getByRole("checkbox", { name: fa.friday });
  expect(gregorian).not.toBeChecked();
  expect(friday).not.toBeChecked();
  await user.click(gregorian);
  await user.click(friday);
  await user.click(screen.getByRole("button", { name: fa.visits }));
  const calendar = within(workspace).getByRole("region", {
    name: fa.appointmentCalendar,
  });
  expect(within(calendar).getByText(fa.gregorian)).toBeInTheDocument();
  const fridayCell = within(calendar).getByText(fa.friday).closest("li");
  const thursdayCell = within(calendar)
    .getByText(fa.thursday, { exact: false })
    .closest("li");
  expect(fridayCell).not.toHaveTextContent(fa.nonWorkingDay);
  expect(thursdayCell).toHaveTextContent(fa.nonWorkingDay);

  view.unmount();
  render(<ClinicDashboard />);
  expect(screen.getByText(fa.gregorian)).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: fa.settings }));
  expect(screen.getByRole("checkbox", { name: fa.friday })).toBeChecked();
});

it("opens the dashboard layout editor from Settings and moves focus to it", async () => {
  const user = userEvent.setup();
  render(<ClinicDashboard />);
  await user.click(screen.getByRole("button", { name: fa.settings }));
  await user.click(
    within(screen.getByRole("main")).getByRole("button", {
      name: fa.dashboardLayout,
    }),
  );
  await waitFor(() =>
    expect(
      screen.getByRole("heading", { name: fa.dashboardLayout }),
    ).toHaveFocus(),
  );
});

it("opens a selected calendar day and retains it when returning to Visits", async () => {
  const user = userEvent.setup();
  render(<ClinicDashboard />);
  const visits = screen.getByRole("button", { name: fa.visits });
  const getCalendar = () =>
    within(screen.getByRole("main")).getByRole("region", {
      name: fa.appointmentCalendar,
    });

  await user.click(visits);
  const calendar = within(getCalendar());
  await user.click(calendar.getByRole("button", { name: fa.month }));
  const date = calendar.getAllByRole("button", {
    name: new RegExp(fa.openCalendarDay),
  })[0]!;
  const selectedDate = date.querySelector("time")?.dateTime;
  expect(selectedDate).toBeTruthy();
  await user.click(date);
  expect(calendar.getByRole("button", { name: fa.day })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  expect(calendar.getByRole("heading")).toHaveFocus();

  await user.click(screen.getByRole("button", { name: fa.calendarSettings }));
  await user.click(visits);
  expect(getCalendar().querySelector("time")).toHaveAttribute(
    "datetime",
    selectedDate,
  );
});
