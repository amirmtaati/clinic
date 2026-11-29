import { render, screen } from "@testing-library/react";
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
