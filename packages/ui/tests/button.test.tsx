import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { axe } from "vitest-axe";
import { Button } from "../src/components/button";
import { PHYSICAL_DIRECTION_PATTERN } from "../scripts/physical-direction.mjs";

describe("Button", () => {
  it("renders its children", () => {
    render(<Button>ذخیره</Button>);
    expect(screen.getByRole("button", { name: "ذخیره" })).toBeInTheDocument();
  });

  it("applies token-driven variant and size classes", () => {
    render(
      <Button variant="primary" size="md">
        ذخیره
      </Button>,
    );
    const button = screen.getByRole("button");
    expect(button.className).toContain("bg-accent");
    expect(button.className).toContain("text-fg-on-accent");
    expect(button.className).toContain("rounded-md");
    expect(button.className).toContain("h-9");
  });

  it("merges consumer className last", () => {
    render(<Button className="w-full">ذخیره</Button>);
    expect(screen.getByRole("button").className).toContain("w-full");
  });

  it("forwards clicks", async () => {
    const onClick = vi.fn();
    render(<Button onClick={onClick}>ذخیره</Button>);
    await userEvent.click(screen.getByRole("button"));
    expect(onClick).toHaveBeenCalledTimes(1);
  });

  it("does not fire when disabled", async () => {
    const onClick = vi.fn();
    render(
      <Button disabled onClick={onClick}>
        ذخیره
      </Button>,
    );
    await userEvent.click(screen.getByRole("button"));
    expect(onClick).not.toHaveBeenCalled();
  });

  it("renders the child element when asChild is set", () => {
    render(
      <Button asChild>
        <a href="/dashboard">پیشخوان</a>
      </Button>,
    );
    const link = screen.getByRole("link", { name: "پیشخوان" });
    expect(link).toHaveAttribute("href", "/dashboard");
    expect(link.className).toContain("inline-flex");
  });

  it("uses no physical direction utilities", () => {
    render(<Button>ذخیره</Button>);
    expect(screen.getByRole("button").className).not.toMatch(
      PHYSICAL_DIRECTION_PATTERN,
    );
  });

  it("has no axe violations", async () => {
    const { container } = render(<Button>ذخیره</Button>);
    expect(await axe(container)).toHaveNoViolations();
  });
});
